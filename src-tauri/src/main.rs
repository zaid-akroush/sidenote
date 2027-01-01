#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod ai;
#[cfg(any(windows, target_os = "macos"))]
mod setup;
#[cfg(not(any(windows, target_os = "macos")))]
mod setup {
    #[tauri::command]
    pub fn setup_plan() -> serde_json::Value {
        serde_json::json!({ "unsupported": true })
    }
    #[tauri::command]
    pub async fn run_setup() -> Result<String, String> {
        Err("Setup runs on Windows and macOS only. See docs/SETUP.md.".into())
    }
}
mod audio;
mod models;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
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
    /// Read by the launcher: every model in this folder is served. Empty means local/models.
    models_dir: String,
    speech_url: String,
    speech_key: String,
    speech_model: String,
    context: String,
    /// "off", "questions" or "every"
    auto_answer: String,
    local_only: bool,
    /// Off: only the other person (system audio) is transcribed.
    hear_me: bool,
    condense: bool,
    look_up: bool,
    /// Text size in percent of the default.
    text_size: u32,
    /// "system", "light" or "dark".
    theme: String,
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
            models_dir: String::new(),
            speech_url: "http://127.0.0.1:8092/v1/audio/transcriptions".into(),
            speech_key: String::new(),
            speech_model: "whisper-1".into(),
            context: String::new(),
            auto_answer: "questions".into(),
            local_only: true,
            hear_me: true,
            condense: true,
            look_up: false,
            text_size: 100,
            theme: "system".into(),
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

/// Summarises older conversation in the background. Unlike `ask`, it never cancels a reply.
#[tauri::command]
async fn condense(app: State<'_, App>, model: String, messages: Value) -> Res<String> {
    let s = app.settings.lock().unwrap().clone();
    let mut out = String::new();
    ai::chat(&s, &model, messages, false, |t| { out.push_str(&t); true }).await?;
    Ok(out)
}

#[tauri::command]
async fn look_up(app: State<'_, App>, question: String) -> Res<String> {
    let s = app.settings.lock().unwrap().clone();
    ai::look_up(&s, &question).await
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
    // Through speakers the microphone also hears the other person, and the two voices mix.
    if let Some(name) = audio::output_name().filter(|n| n.to_lowercase().contains("speaker")) {
        let _ = handle.emit("problem", format!("Sound is playing through {name}. Wear headphones so the microphone hears only you."));
    }
    let running = Arc::new(AtomicBool::new(true));
    *slot = Some(running.clone());
    let hear_me = app.settings.lock().unwrap().hear_me;
    for (who, system) in [("me", false), ("them", true)].into_iter().filter(|(who, _)| hear_me || *who == "them") {
        let (handle, running) = (handle.clone(), running.clone());
        thread::spawn(move || {
            // One worker per source keeps its utterances in order without blocking capture.
            let (tx, rx) = std::sync::mpsc::channel::<Vec<f32>>();
            let h = handle.clone();
            let worker = thread::spawn(move || {
                while let Ok(mut speech) = rx.recv() {
                    // Someone talking nonstop makes clips arrive faster than they are transcribed:
                    // send the waiting ones together, so the transcript catches up instead of falling behind.
                    while speech.len() < audio::MAX_BATCH {
                        let Ok(next) = rx.try_recv() else { break };
                        speech.extend(std::iter::repeat_n(0.0, audio::GAP));
                        speech.extend(next);
                    }
                    let s = h.state::<App>().settings.lock().unwrap().clone();
                    match tauri::async_runtime::block_on(ai::transcribe(&s, audio::wav(&speech))) {
                        Ok(t) if t.is_empty() => {}
                        Ok(t) => drop(h.emit("heard", json!({ "who": who, "text": t }))),
                        Err(e) => drop(h.emit("problem", e)),
                    }
                }
            });
            let name = if system { "System audio" } else { "Microphone" };
            let muted = || !system && handle.state::<App>().talking.lock().unwrap().is_some();
            // Plugging in a headset ends the stream, so reopen on the new default device until told to stop.
            let mut reported = false;
            while running.load(Ordering::Relaxed) {
                let mut opened = false;
                let ready = || {
                    opened = true;
                    let _ = handle.emit("capturing", who);
                };
                let result = audio::capture(system, running.clone(), muted, ready, |s| drop(tx.send(s)));
                if let Err(e) = result {
                    let _ = handle.emit("lost", who);
                    if opened || !reported {
                        let _ = handle.emit("problem", format!("{name} stopped, reconnecting: {e}"));
                    }
                    reported = true;
                    thread::sleep(std::time::Duration::from_secs(1));
                }
            }
            drop(tx);
            let _ = worker.join();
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
        let ready = || drop(handle.emit("talking", true));
        let result = audio::capture(false, running, || false, ready, |s| speech.push(s));
        // A quick tap can release the keys before the microphone opens.
        let _ = handle.emit("talking", false);
        let s = handle.state::<App>().settings.lock().unwrap().clone();
        let result = match (speech.is_empty(), result) {
            (true, Err(e)) => Err(e),
            (true, Ok(())) => Err("No speech heard. Hold the keys while you talk.".into()),
            // Piece by piece: the speech server is set up for at most 15 seconds at a time.
            _ => speech
                .iter()
                .map(|part| tauri::async_runtime::block_on(ai::transcribe(&s, audio::wav(part))))
                .collect::<Res<Vec<_>>>()
                .map(|parts| parts.join(" ").trim().to_string()),
        };
        let _ = match result {
            Ok(t) => handle.emit("spoken", t),
            Err(e) => handle.emit("problem", e),
        };
    });
}

/// Screenshot of the monitor Sidenote is on, as a JPEG data URL.
#[tauri::command]
async fn read_screen(window: WebviewWindow) -> Res<String> {
    // Without permission macOS still returns a picture, of the wallpaper only, and the model answers about nothing.
    #[cfg(target_os = "macos")]
    {
        #[link(name = "CoreGraphics", kind = "framework")]
        extern "C" {
            fn CGPreflightScreenCaptureAccess() -> bool;
            fn CGRequestScreenCaptureAccess() -> bool;
        }
        if !unsafe { CGPreflightScreenCaptureAccess() } {
            unsafe { CGRequestScreenCaptureAccess() };
            return Err("Sidenote may not see your screen yet. Allow it in System Settings, Privacy & Security, Screen & System Audio Recording, then quit and reopen Sidenote. If it is already on there, it belongs to an earlier version: remove it with the minus button and press Read screen again.".into());
        }
    }
    let pos = window.outer_position().map_err(text)?;
    // macOS places monitors in logical points, Windows in physical pixels.
    let scale = if cfg!(target_os = "macos") { window.scale_factor().map_err(text)? } else { 1.0 };
    let (x, y) = ((pos.x as f64 / scale) as i32, (pos.y as f64 / scale) as i32);
    // Sidenote's own window would cover what the user asks about, so it steps aside for the shot.
    let shown = window.is_visible().unwrap_or(false);
    if shown {
        let _ = window.hide();
    }
    let shot = tauri::async_runtime::spawn_blocking(move || {
        if shown {
            std::thread::sleep(std::time::Duration::from_millis(250)); // let the window finish leaving the screen
        }
        let monitor = xcap::Monitor::from_point(x + 40, y + 40)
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
    .map_err(text)?;
    if shown {
        let _ = window.show();
        if window.state::<App>().settings.lock().unwrap().hide_from_capture {
            let _ = window.set_content_protected(false);
            let _ = window.set_content_protected(true);
        }
    }
    shot
}

fn notes_dir(app: &AppHandle) -> Res<PathBuf> {
    let dir = app.path().app_data_dir().map_err(text)?.join("notes");
    fs::create_dir_all(&dir).map_err(text)?;
    Ok(dir)
}

/// Note ids come from the page, so keep them to one plain file name. A note lives in the notes
/// folder or one folder below it; a note not found yet is new and goes at the top.
fn find_note(dir: &Path, id: &str) -> Res<PathBuf> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("Invalid note name".into());
    }
    let name = format!("{id}.md");
    let inside = folders(dir).into_iter().map(|f| dir.join(f).join(&name)).find(|p| p.exists());
    Ok(inside.unwrap_or_else(|| dir.join(name)))
}

fn note_file(app: &AppHandle, id: &str) -> Res<PathBuf> {
    find_note(&notes_dir(app)?, id)
}

/// Folder names come from the page and become directory names, on macOS and Windows alike.
fn folder_name(name: &str) -> Res<&str> {
    let name = name.trim();
    let bad = name.is_empty() || name.chars().count() > 60 || name.starts_with('.') || name.ends_with('.')
        || name.chars().any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c));
    if bad { Err("Folder names cannot be empty, start or end with a dot, or use < > : \" / \\ | ? *".into()) } else { Ok(name) }
}

fn folders(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|f| f.path().is_dir())
        .map(|f| f.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with('.'))
        .collect();
    out.sort_by_key(|n| n.to_lowercase());
    out
}

#[derive(Serialize)]
struct Note {
    id: String,
    text: String,
    /// The folder it is in; empty at the top.
    folder: String,
}

#[tauri::command]
fn list_notes(app: AppHandle) -> Res<Vec<Note>> {
    let dir = notes_dir(&app)?;
    let mut notes = vec![];
    for folder in std::iter::once(String::new()).chain(folders(&dir)) {
        for f in fs::read_dir(dir.join(&folder)).map_err(text)?.flatten() {
            let p = f.path();
            if p.extension().is_some_and(|e| e == "md") {
                let id = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                notes.push(Note { id, text: fs::read_to_string(&p).unwrap_or_default(), folder: folder.clone() });
            }
        }
    }
    notes.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(notes)
}

#[tauri::command]
fn list_folders(app: AppHandle) -> Res<Vec<String>> {
    Ok(folders(&notes_dir(&app)?))
}

#[tauri::command]
fn create_folder(app: AppHandle, name: String) -> Res<()> {
    let path = notes_dir(&app)?.join(folder_name(&name)?);
    if path.exists() {
        return Err(format!("A folder called {} already exists.", name.trim()));
    }
    fs::create_dir(path).map_err(text)
}

#[tauri::command]
fn rename_folder(app: AppHandle, from: String, to: String) -> Res<()> {
    let dir = notes_dir(&app)?;
    let (from, to) = (dir.join(folder_name(&from)?), dir.join(folder_name(&to)?));
    // Allow changing only the case of a name; otherwise never merge into an existing folder.
    if to.exists() && from.to_string_lossy().to_lowercase() != to.to_string_lossy().to_lowercase() {
        return Err("A folder with that name already exists.".into());
    }
    fs::rename(from, to).map_err(text)
}

/// Deleting a folder never deletes notes: they move back to the top first.
#[tauri::command]
fn delete_folder(app: AppHandle, name: String) -> Res<()> {
    let dir = notes_dir(&app)?;
    let folder = dir.join(folder_name(&name)?);
    for f in fs::read_dir(&folder).map_err(text)?.flatten() {
        if f.path().extension().is_some_and(|e| e == "md") {
            let to = dir.join(f.file_name());
            if to.exists() {
                return Err(format!("{} is also at the top level, so the folder was left as it is.", f.file_name().to_string_lossy()));
            }
            fs::rename(f.path(), to).map_err(text)?;
        }
    }
    // Fails, keeping the folder, if it still holds files that are not notes.
    fs::remove_dir(&folder).map_err(|_| "The folder still holds other files, so it was kept. Its notes moved out.".to_string())
}

/// Moves a note into a folder, or to the top when the folder is empty.
#[tauri::command]
fn move_note(app: AppHandle, id: String, folder: String) -> Res<()> {
    let dir = notes_dir(&app)?;
    let from = find_note(&dir, &id)?;
    let target = if folder.is_empty() { dir.clone() } else { dir.join(folder_name(&folder)?) };
    if !target.is_dir() {
        return Err("That folder no longer exists.".into());
    }
    fs::rename(&from, target.join(format!("{id}.md"))).map_err(text)
}

#[tauri::command]
fn save_note(app: AppHandle, id: String, text: String) -> Res<()> {
    let file = note_file(&app, &id)?;
    // Write beside the note and swap it in, so a crash cannot leave half a note.
    let part = file.with_extension("part");
    fs::write(&part, text).and_then(|()| fs::rename(&part, &file)).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_note(app: AppHandle, id: String) -> Res<()> {
    fs::remove_file(note_file(&app, &id)?).map_err(text)
}

#[tauri::command]
fn open_notes_folder(app: AppHandle) -> Res<()> {
    open(&notes_dir(&app)?.to_string_lossy())
}

/// Where new versions are published. Fixed here, so the page cannot open arbitrary addresses.
const UPDATES: &str = "https://github.com/zaid-akroush/sidenote/releases";

#[tauri::command]
fn open_updates() -> Res<()> {
    open(UPDATES)
}

/// Opens a folder or web address with the system's default app.
fn open(target: &str) -> Res<()> {
    let opener = if cfg!(target_os = "macos") { "open" } else { "explorer" };
    std::process::Command::new(opener).arg(target).spawn().map(drop).map_err(text)
}

/// The on-screen Hold to talk button: the page sends press and release like the keys do.
#[tauri::command]
fn hold_to_talk(app: AppHandle, pressed: bool) {
    talk(&app, pressed)
}

fn show_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize().and_then(|()| w.show()).and_then(|()| w.set_focus());
    }
}

fn toggle_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        // A minimised window counts as visible, so bring it back instead of hiding it.
        if w.is_visible().unwrap_or(true) && !w.is_minimized().unwrap_or(false) {
            let _ = w.hide();
        } else {
            show_window(app);
        }
    }
}

/// The logo in the menu bar (Windows: notification area), so the window can be found while hidden.
fn tray(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
    let item = |id: &str, text: &str, key: Option<&str>| MenuItem::with_id(app, id, text, true, key);
    let menu = Menu::with_items(app, &[
        &item("listen", "Listen or stop listening", Some("CmdOrCtrl+Alt+L"))?,
        &item("screen", "Read screen", Some("CmdOrCtrl+Alt+S"))?,
        &item("suggest", "Answer now", Some("CmdOrCtrl+Alt+A"))?,
        &PredefinedMenuItem::separator(app)?,
        &item("live", "Live", None)?,
        &item("notes", "Notes", None)?,
        &item("settings", "Settings", None)?,
        &PredefinedMenuItem::separator(app)?,
        &item("toggle", "Show or hide window", Some("CmdOrCtrl+Alt+H"))?,
        &item("quit", "Quit Sidenote", None)?,
    ])?;
    let mut tray = tauri::tray::TrayIconBuilder::new()
        .tooltip("Sidenote")
        .menu(&menu)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "toggle" => toggle_window(app),
            // The page saves the note first, then calls `quit`.
            "quit" => drop(app.emit("closing", ())),
            action => {
                show_window(app);
                let _ = app.emit("shortcut", action);
            }
        });
    // macOS tints a black template icon to fit the menu bar. Windows gets the same glyph in white:
    // the colour app icon is a dark tile that turns to mush at tray size on a dark taskbar.
    // ponytail: white only, so it fades on the light taskbar theme; pick by theme if anyone uses it.
    if cfg!(target_os = "macos") {
        tray = tray.icon_templated(tauri::include_image!("icons/tray.png"));
    } else {
        tray = tray.icon(tauri::include_image!("icons/tray-light.png"));
    }
    tray.build(app)?;
    Ok(())
}

#[tauri::command]
fn hide_window(window: WebviewWindow) {
    let _ = window.hide();
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .manage(App::default())
        .on_window_event(|window, event| {
            // The close button and Alt+F4 only hide the window, so shortcuts keep working. Quit is in the menu bar.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
            // Windows can lose the capture exclusion when the window is shown or focused again, and then
            // screen shares draw a black box where it sits. Setting it afresh keeps the window out of them.
            if let tauri::WindowEvent::Focused(_) = event {
                if window.state::<App>().settings.lock().unwrap().hide_from_capture {
                    let _ = window.set_content_protected(false);
                    let _ = window.set_content_protected(true);
                }
            }
        })
        .setup(|app| {
            #[cfg(any(windows, target_os = "macos"))]
            start_servers(app.handle().clone());
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            tray(app)?;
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
                    } else {
                        toggle_window(app);
                    }
                });
                if let Err(e) = registered {
                    eprintln!("{combo}: {e}");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings, set_settings, list_models, ask, condense, look_up, stop_reply, set_listening, read_screen,
            list_notes, save_note, delete_note, open_notes_folder, open_updates, list_folders, create_folder, rename_folder, delete_folder, move_note, hold_to_talk, hide_window, quit,
            setup::setup_plan, setup::run_setup, models::load_model
        ])
        .build(tauri::generate_context!())
        .expect("Sidenote could not start")
        .run(|app, event| {
            // Opening Sidenote again (Finder, Spotlight, Dock) brings back a hidden window,
            // in case the menu bar icon is out of reach behind the notch.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = event {
                show_window(app);
            }
            #[cfg(any(windows, target_os = "macos"))]
            if let tauri::RunEvent::Exit = event {
                for pid in app.state::<Servers>().0.lock().unwrap().iter() {
                    #[cfg(windows)]
                    let _ = hidden("taskkill").args(["/F", "/PID", pid]).status();
                    #[cfg(target_os = "macos")]
                    let _ = hidden("kill").arg(pid).status();
                }
            }
            #[cfg(not(any(target_os = "macos", windows)))]
            let _ = (app, event);
        });
}

/// Process ids of the model and speech servers this app started, stopped when it quits.
#[cfg(any(windows, target_os = "macos"))]
#[derive(Default)]
struct Servers(Mutex<Vec<String>>);

/// Whether a server listens on this port. Windows retries a closed local port for 2 seconds unless told not to.
#[cfg(any(windows, target_os = "macos"))]
fn up(port: u16) -> bool {
    std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), std::time::Duration::from_millis(200)).is_ok()
}

#[cfg(target_os = "macos")]
fn hidden(program: &str) -> std::process::Command {
    std::process::Command::new(program)
}

/// The Mac launcher (scripts/start.sh) starts the servers before the app, so the app never needs it.
#[cfg(not(windows))]
fn launcher() -> Option<PathBuf> {
    None
}

/// No launcher on a Mac: start what one-click setup downloaded, or let the page offer it.
#[cfg(target_os = "macos")]
fn start_servers(app: AppHandle) {
    app.manage(Servers::default());
    if setup::ready(&app) {
        if let Err(e) = setup::start(&app) {
            let _ = app.emit("problem", format!("Could not start the model servers: {e}"));
        }
    }
}

#[cfg(windows)]
fn hidden(program: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut c = std::process::Command::new(program);
    c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    c
}

/// Starts the servers with the launcher script, so the exe runs on its own without Sidenote.cmd.
/// The script is looked for in the folders above the exe (a checkout's target\release, or an install
/// beside a copy of the repo). Servers already listening are left alone. The script prints each id
/// as soon as it starts that server, so quitting during startup still stops it.
/// The launcher script in a checkout: the folders above the exe (target\release, or an install beside the repo).
#[cfg(windows)]
fn launcher() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().skip(1).take(4).map(|d| d.join("scripts").join("start.ps1")).find(|p| p.is_file())
}

#[cfg(windows)]
fn start_servers(app: AppHandle) {
    use std::io::BufRead;
    app.manage(Servers::default());
    // In the background: the window stays empty until setup returns.
    thread::spawn(move || {
        if up(8091) && up(8092) {
            return;
        }
        // No launcher (an installed copy): use what one-click setup downloaded, or let the page offer it.
        let Some(script) = launcher() else {
            if setup::ready(&app) {
                if let Err(e) = setup::start(&app) {
                    let _ = app.emit("problem", format!("Could not start the model servers: {e}"));
                }
            }
            return;
        };
        let child = hidden("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&script)
            .arg("-ServersOnly")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn();
        let mut child = match child {
            Ok(c) => c,
            Err(e) => {
                let _ = app.emit("problem", format!("Could not start the model servers: {e}"));
                return;
            }
        };
        if let Some(out) = child.stdout.take() {
            for id in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                let id = id.trim().to_string();
                if !id.is_empty() {
                    app.state::<Servers>().0.lock().unwrap().push(id);
                }
            }
        }
        let mut err = String::new();
        if let Some(mut e) = child.stderr.take() {
            let _ = std::io::Read::read_to_string(&mut e, &mut err);
        }
        let _ = child.wait();
        if !err.trim().is_empty() {
            let _ = app.emit("problem", format!("Could not start the model servers: {}", err.trim()));
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn folder_names_are_safe_directory_names() {
        for ok in ["Work", "1:1s with Sam".replace(':', "-").as_str(), "Clients 2026", "  Spaced  "] {
            assert!(super::folder_name(ok).is_ok(), "{ok}");
        }
        for bad in ["", "   ", "..", ".hidden", "a/b", "a\\b", "what?", "x".repeat(61).as_str(), "end."] {
            assert!(super::folder_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn notes_are_found_in_folders_and_new_ones_go_on_top() {
        let dir = std::env::temp_dir().join(format!("sidenote-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Work")).unwrap();
        std::fs::write(dir.join("Work").join("2026-01-01-120000.md"), "# A").unwrap();
        assert_eq!(super::find_note(&dir, "2026-01-01-120000").unwrap(), dir.join("Work").join("2026-01-01-120000.md"));
        assert_eq!(super::find_note(&dir, "2026-02-02-120000").unwrap(), dir.join("2026-02-02-120000.md"));
        assert!(super::find_note(&dir, "../Work/x").is_err());
        assert_eq!(super::folders(&dir), vec!["Work"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
