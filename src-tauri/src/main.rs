#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod ai;
mod audio;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::{fs, thread};
use tauri::{ipc::Channel, AppHandle, Emitter, Manager, State, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    chat_url: String,
    // ponytail: keys sit in settings.json in the user profile; use the OS keychain if this is ever shared.
    chat_key: String,
    fast_model: String,
    deep_model: String,
    vision_model: String,
    speech_url: String,
    speech_key: String,
    speech_model: String,
    language: String,
    context: String,
    /// "off", "questions" or "every"
    auto_answer: String,
    local_only: bool,
    /// Background opacity in percent
    solid: u8,
    hide_from_capture: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            chat_url: "http://127.0.0.1:8091/v1".into(),
            chat_key: String::new(),
            fast_model: String::new(),
            deep_model: String::new(),
            vision_model: String::new(),
            speech_url: "http://127.0.0.1:8092/v1/audio/transcriptions".into(),
            speech_key: String::new(),
            speech_model: "whisper-1".into(),
            language: "auto".into(),
            context: String::new(),
            auto_answer: "questions".into(),
            local_only: true,
            solid: 94,
            hide_from_capture: true,
        }
    }
}

#[derive(Default)]
struct App {
    settings: Mutex<Settings>,
    listening: Mutex<Option<Arc<AtomicBool>>>,
    reply: AtomicU64,
    talking: Mutex<Option<Arc<AtomicBool>>>,
}

type Res<T> = Result<T, String>;
fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn settings_file(app: &AppHandle) -> Res<PathBuf> {
    let dir = app.path().app_config_dir().map_err(text)?;
    fs::create_dir_all(&dir).map_err(text)?;
    Ok(dir.join("settings.json"))
}

#[tauri::command]
fn get_settings(app: State<App>) -> Settings {
    app.settings.lock().unwrap().clone()
}

#[tauri::command]
fn set_settings(handle: AppHandle, window: WebviewWindow, app: State<App>, settings: Settings) -> Res<()> {
    window.set_content_protected(settings.hide_from_capture).map_err(text)?;
    fs::write(settings_file(&handle)?, serde_json::to_vec_pretty(&settings).map_err(text)?).map_err(text)?;
    *app.settings.lock().unwrap() = settings;
    Ok(())
}

#[tauri::command]
async fn list_models(settings: Settings) -> Res<Vec<String>> {
    ai::models(&settings).await
}

/// A newer call, or `stop_reply`, cancels the one in progress.
#[tauri::command]
async fn ask(app: State<'_, App>, model: String, messages: Value, think: bool, on_text: Channel<String>) -> Res<()> {
    let s = app.settings.lock().unwrap().clone();
    let id = app.reply.fetch_add(1, Ordering::SeqCst) + 1;
    ai::chat(&s, &model, messages, think, |t| {
        app.reply.load(Ordering::SeqCst) == id && (t.is_empty() || on_text.send(t).is_ok())
    })
    .await
}

#[tauri::command]
fn stop_reply(app: State<App>) {
    app.reply.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
fn set_listening(handle: AppHandle, app: State<App>, on: bool) {
    let mut slot = app.listening.lock().unwrap();
    if let Some(old) = slot.take() {
        old.store(false, Ordering::Relaxed);
    }
    if !on {
        return;
    }
    let running = Arc::new(AtomicBool::new(true));
    *slot = Some(running.clone());
    for (who, system) in [("me", false), ("them", true)] {
        let (handle, running) = (handle.clone(), running.clone());
        thread::spawn(move || {
            // One worker per source keeps its utterances in order without blocking capture.
            let (tx, rx) = std::sync::mpsc::channel::<Vec<f32>>();
            let h = handle.clone();
            let worker = thread::spawn(move || {
                for speech in rx {
                    let s = h.state::<App>().settings.lock().unwrap().clone();
                    match tauri::async_runtime::block_on(ai::transcribe(&s, audio::wav(&speech))) {
                        Ok(t) if t.is_empty() => {}
                        Ok(t) => drop(h.emit("heard", json!({ "who": who, "text": t }))),
                        Err(e) => drop(h.emit("problem", e)),
                    }
                }
            });
            let h = handle.clone();
            let result = audio::capture(system, running, || drop(h.emit("capturing", who)), |s| drop(tx.send(s)));
            drop(tx);
            let _ = worker.join();
            if let Err(e) = result {
                let name = if system { "System audio" } else { "Microphone" };
                let _ = handle.emit("problem", format!("{name} stopped: {e}"));
            }
            let _ = handle.emit("finished", who);
        });
    }
}

/// Hold-to-talk: records the microphone until released, then sends the words to the page.
fn talk(handle: &AppHandle, pressed: bool) {
    let app = handle.state::<App>();
    let mut slot = app.talking.lock().unwrap();
    if !pressed {
        if let Some(r) = slot.take() {
            r.store(false, Ordering::Relaxed);
        }
        let _ = handle.emit("talking", false);
        return;
    }
    if slot.is_some() {
        return; // key repeat
    }
    let running = Arc::new(AtomicBool::new(true));
    *slot = Some(running.clone());
    let handle = handle.clone();
    thread::spawn(move || {
        let mut speech = vec![];
        let result = audio::capture(false, running, || drop(handle.emit("talking", true)), |s| speech.extend(s));
        let s = handle.state::<App>().settings.lock().unwrap().clone();
        let result = result.and_then(|()| match speech.is_empty() {
            true => Err("No speech heard. Hold the keys while you talk.".into()),
            false => tauri::async_runtime::block_on(ai::transcribe(&s, audio::wav(&speech))),
        });
        let _ = match result {
            Ok(t) => handle.emit("spoken", t),
            Err(e) => handle.emit("problem", e),
        };
    });
}

/// Screenshot of the monitor Sidenote is on, as a JPEG data URL.
#[tauri::command]
async fn read_screen(window: WebviewWindow) -> Res<String> {
    let pos = window.outer_position().map_err(text)?;
    tauri::async_runtime::spawn_blocking(move || {
        let monitor = xcap::Monitor::from_point(pos.x + 40, pos.y + 40)
            .or_else(|e| xcap::Monitor::all()?.into_iter().next().ok_or(e))
            .map_err(text)?;
        let shot = xcap::image::DynamicImage::ImageRgba8(monitor.capture_image().map_err(text)?);
        let shot = if shot.width().max(shot.height()) > 1600 {
            shot.resize(1600, 1600, xcap::image::imageops::FilterType::Triangle)
        } else {
            shot
        };
        let mut jpeg = std::io::Cursor::new(vec![]);
        shot.to_rgb8().write_to(&mut jpeg, xcap::image::ImageFormat::Jpeg).map_err(text)?;
        Ok(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(jpeg.into_inner())))
    })
    .await
    .map_err(text)?
}

fn notes_dir(app: &AppHandle) -> Res<PathBuf> {
    let dir = app.path().app_data_dir().map_err(text)?.join("notes");
    fs::create_dir_all(&dir).map_err(text)?;
    Ok(dir)
}

/// Note ids come from the page, so keep them to one plain file name.
fn note_file(app: &AppHandle, id: &str) -> Res<PathBuf> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("Invalid note name".into());
    }
    Ok(notes_dir(app)?.join(format!("{id}.md")))
}

#[derive(Serialize)]
struct Note {
    id: String,
    text: String,
}

#[tauri::command]
fn list_notes(app: AppHandle) -> Res<Vec<Note>> {
    let mut notes = vec![];
    for f in fs::read_dir(notes_dir(&app)?).map_err(text)?.flatten() {
        let p = f.path();
        if p.extension().is_some_and(|e| e == "md") {
            let id = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            notes.push(Note { id, text: fs::read_to_string(&p).unwrap_or_default() });
        }
    }
    notes.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(notes)
}

#[tauri::command]
fn save_note(app: AppHandle, id: String, text: String) -> Res<()> {
    fs::write(note_file(&app, &id)?, text).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_note(app: AppHandle, id: String) -> Res<()> {
    fs::remove_file(note_file(&app, &id)?).map_err(text)
}

#[tauri::command]
fn open_notes_folder(app: AppHandle) -> Res<()> {
    let opener = if cfg!(target_os = "macos") { "open" } else { "explorer" };
    std::process::Command::new(opener).arg(notes_dir(&app)?).spawn().map(drop).map_err(text)
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(App::default())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let handle = app.handle();
            let window = app.get_webview_window("main").ok_or("no window")?;
            if let Ok(bytes) = fs::read(settings_file(handle)?) {
                let s: Settings = serde_json::from_slice(&bytes).unwrap_or_default();
                window.set_content_protected(s.hide_from_capture)?;
                *app.state::<App>().settings.lock().unwrap() = s;
            }
            for (key, action) in [("H", "hide"), ("L", "listen"), ("S", "screen"), ("A", "suggest"), ("Space", "talk")] {
                let combo = format!("CommandOrControl+Alt+{key}");
                let registered = app.global_shortcut().on_shortcut(combo.as_str(), move |app, _, e| {
                    if action == "talk" {
                        return talk(app, e.state() == ShortcutState::Pressed);
                    }
                    if e.state() != ShortcutState::Pressed {
                        return;
                    }
                    if action != "hide" {
                        let _ = app.emit("shortcut", action);
                    } else if let Some(w) = app.get_webview_window("main") {
                        let _ = if w.is_visible().unwrap_or(true) { w.hide() } else { w.show() };
                    }
                });
                if let Err(e) = registered {
                    eprintln!("{combo}: {e}");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings, set_settings, list_models, ask, stop_reply, set_listening, read_screen,
            list_notes, save_note, delete_note, open_notes_folder, quit
        ])
        .run(tauri::generate_context!())
        .expect("Sidenote could not start");
}
