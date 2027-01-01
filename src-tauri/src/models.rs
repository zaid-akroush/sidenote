//! "Load model…" in the model lists: pick a .gguf file and add it to the folder the model server serves.
use crate::{ai, launcher, App};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

/// The file a listed model is served from. Only llama-server reports one.
fn file_of(model: &Value) -> Option<PathBuf> {
    model["status"]["preset"].as_str()?.lines().find_map(|l| l.strip_prefix("model = ")).map(PathBuf::from)
}

/// The served folder: a model sits directly in it, or in a subfolder that gives the model its id.
/// A model from models.ini can be anywhere, so it does not show the folder.
fn root_of(model: &Value) -> Option<PathBuf> {
    if model["source"] != "models_dir" {
        return None;
    }
    let file = file_of(model)?;
    let dir = file.parent()?;
    let own = dir.file_name().is_some_and(|n| Some(n.to_string_lossy().as_ref()) == model["id"].as_str());
    Some(if own { dir.parent()? } else { dir }.to_path_buf())
}

/// The served folder when no listed model shows it: still empty, or beside a models.ini.
/// Must match what scripts/start.ps1 and setup::start pass to the server.
fn default_root(app: &AppHandle, models_dir: &str) -> Result<PathBuf, String> {
    Ok(match launcher().as_deref().and_then(|script| script.ancestors().nth(2)) {
        Some(_) if !models_dir.is_empty() => models_dir.into(),
        Some(checkout) => checkout.join("local").join("models"),
        None => app.path().app_data_dir().map_err(|e| e.to_string())?.join("runtime").join("models"),
    })
}

fn is_add_on(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase().contains("mmproj"))
}

/// The models in a folder and their screen-reading add-ons.
fn ggufs(dir: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let all = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
    all.filter(|p| p.exists() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("gguf"))).partition(|p| !is_add_on(p))
}

/// A hard link takes no space and keeps working if the original is moved. Another disk needs a
/// symlink, or on Windows, where those need admin rights, a copy.
fn link(from: &Path, to: &Path) -> std::io::Result<()> {
    if fs::hard_link(from, to).is_ok() {
        return Ok(());
    }
    #[cfg(unix)]
    return std::os::unix::fs::symlink(from, to);
    #[cfg(not(unix))]
    {
        let part = to.with_extension("part");
        fs::copy(from, &part).and_then(|_| fs::rename(&part, to)).inspect_err(|_| drop(fs::remove_file(&part)))
    }
}

/// Makes `file` available in `root` and returns the id the server gives it.
/// shortcut: one file per model, add the other parts when someone loads a split (-00001-of-) model.
fn add(root: &Path, file: &Path) -> Result<String, String> {
    if !file.extension().is_some_and(|e| e.eq_ignore_ascii_case("gguf")) {
        return Err("Choose a .gguf model file.".into());
    }
    if is_add_on(file) {
        return Err("That is a screen-reading add-on (mmproj). Choose the model file next to it.".into());
    }
    let id = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    if id.contains("-of-0") {
        return Err("This model is split into several files. Choose one that is a single .gguf file.".into());
    }
    if let Ok(inside) = file.strip_prefix(root) {
        let first = inside.components().next().map(|c| c.as_os_str().to_string_lossy().into_owned());
        return Ok(if inside.components().count() > 1 { first.unwrap_or(id) } else { id });
    }
    let name = file.file_name().unwrap_or_default();
    let dir = root.join(&id);
    let size = |p: &Path| fs::metadata(p).map(|m| m.len()).ok();
    if let Some(old) = ggufs(&dir).0.first() {
        // Same name and size: this file was loaded before.
        let same = old.file_name() == Some(name) && size(old) == size(file);
        return if same { Ok(id) } else { Err(format!("A different model called {id} is already loaded. Rename the file and try again.")) };
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // An add-on belongs to this model only if no other model shares the folder.
    let (models, add_ons) = ggufs(file.parent().unwrap_or(root));
    let add_on = add_ons.first().filter(|_| models.len() == 1);
    for from in add_on.map(PathBuf::as_path).into_iter().chain([file]) {
        let to = dir.join(from.file_name().unwrap_or_default());
        let _ = fs::remove_file(&to); // a link whose original is gone, or an add-on from a failed try
        link(from, &to).map_err(|e| format!("Could not add {id}: {e}"))?;
    }
    Ok(id)
}

/// Opens the file picker in the folder of the `current` model. Returns the new model's id, or nothing if cancelled.
#[tauri::command]
pub async fn load_model(app: AppHandle, window: WebviewWindow, state: State<'_, App>, current: String) -> Result<Option<String>, String> {
    let s = state.settings.lock().unwrap().clone();
    let list = ai::model_list(&s, false).await?;
    let root = match list.iter().find_map(root_of) {
        Some(r) => r,
        None if list.iter().all(|m| m["source"] == "preset") => default_root(&app, &s.models_dir)?,
        None => return Err("Your AI server manages its own models. Add the model there, then press Refresh list in Settings.".into()),
    };
    let start = list.iter().find(|m| m["id"] == current.as_str()).and_then(file_of).and_then(|f| f.parent().map(Path::to_path_buf));
    let picked = app.dialog().file().set_parent(&window).set_title("Load model").add_filter("Models (.gguf)", &["gguf"])
        .set_directory(start.unwrap_or_else(|| root.clone())).blocking_pick_file();
    let Some(picked) = picked else { return Ok(None) };
    let file = picked.into_path().map_err(|e| e.to_string())?;
    let id = add(&root, &file)?;
    let now = ai::model_list(&s, true).await?;
    if now.iter().any(|m| m["id"] == id.as_str()) { Ok(Some(id)) } else { Err(format!("The model server did not accept {id}.")) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn finds_the_served_folder() {
        let m = |id: &str, path: &str| json!({ "id": id, "source": "models_dir", "status": { "preset": format!("[{id}]\nmodel = {path}\n") } });
        assert_eq!(root_of(&m("own", "/m/own/a.gguf")), Some("/m".into()));
        assert_eq!(root_of(&m("a", "/m/a.gguf")), Some("/m".into()));
        assert_eq!(root_of(&json!({ "id": "gpt" })), None);
        let listed = json!({ "id": "ini", "source": "preset", "status": { "preset": "[ini]\nmodel = /x/i.gguf\n" } });
        assert_eq!((root_of(&listed), file_of(&listed)), (None, Some("/x/i.gguf".into())), "models.ini");
    }

    #[test]
    fn adds_a_picked_model_once_with_its_add_on() {
        let t = std::env::temp_dir().join(format!("sidenote-models-{}", std::process::id()));
        let (root, solo, mixed) = (t.join("root"), t.join("solo"), t.join("mixed"));
        for d in [&root, &solo, &mixed] {
            fs::create_dir_all(d).unwrap();
        }
        for f in [solo.join("A.gguf"), solo.join("mmproj-A.gguf"), mixed.join("B.gguf"), mixed.join("C.gguf"), mixed.join("mmproj.gguf")] {
            fs::write(f, "x").unwrap();
        }
        assert_eq!(add(&root, &solo.join("A.gguf")).unwrap(), "A");
        assert!(root.join("A/A.gguf").exists() && root.join("A/mmproj-A.gguf").exists());
        assert_eq!(add(&root, &solo.join("A.gguf")).unwrap(), "A", "again");
        assert_eq!(add(&root, &root.join("A/A.gguf")).unwrap(), "A", "already served");
        assert_eq!(add(&root, &mixed.join("B.gguf")).unwrap(), "B");
        assert!(!root.join("B/mmproj.gguf").exists(), "whose add-on is unknown");
        fs::write(mixed.join("A.gguf"), "other").unwrap();
        assert!(add(&root, &mixed.join("A.gguf")).is_err(), "never replaces a different model");
        assert!(add(&root, &solo.join("mmproj-A.gguf")).is_err());
        assert!(add(&root, &solo.join("notes.txt")).is_err());
        assert_eq!(fs::read(solo.join("A.gguf")).unwrap(), b"x");
        fs::remove_dir_all(t).unwrap();
    }
}
