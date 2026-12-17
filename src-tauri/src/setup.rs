//! One-click setup: downloads the model server, the speech server (Windows; the Mac app carries its
//! own) and the models the computer can run into the app's data folder, then starts the servers from there.
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::{ipc::Channel, AppHandle, Manager};

const LLAMA: &str = "https://github.com/ggml-org/llama.cpp/releases/download/b13171";
#[cfg(windows)]
const WHISPER: &str = "https://github.com/ggml-org/whisper.cpp/releases/download/b5907";
const HF: &str = "https://huggingface.co";

/// A file to fetch: where it comes from, where it goes under the runtime folder, its rough size.
/// Archives are unpacked into the folder named by `to` and then deleted.
struct Item(&'static str, String, &'static str, f64);

pub fn runtime(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("runtime"))
}

#[cfg(windows)]
const EXE: &str = ".exe";
#[cfg(not(windows))]
const EXE: &str = "";

/// An NVIDIA GPU with 7 GB or more runs the 9B model and the large speech model; anything else gets
/// the CPU builds and the 4B model, which answers in 2 to 4 seconds on a recent laptop CPU.
#[cfg(windows)]
fn has_gpu() -> bool {
    super::hidden("nvidia-smi")
        .args(["--query-gpu=memory.total", "--format=csv,noheader,nounits"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).lines().next().and_then(|l| l.trim().parse::<u32>().ok()))
        .is_some_and(|mib| mib >= 7000)
}

/// Macs share memory between the model and everything else, so the model follows its size (docs/MODELS.md):
/// 8 GB lags with the 4B model, 16 GB runs it well. The speech server ships inside the app.
#[cfg(target_os = "macos")]
fn has_gpu() -> bool {
    let mem = super::hidden("sysctl").args(["-n", "hw.memsize"]).output().ok();
    mem.and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u64>().ok()).is_some_and(|b| b > 12 << 30)
}

#[cfg(target_os = "macos")]
fn items(big: bool) -> (&'static str, Vec<Item>) {
    let llama = Item("model server", format!("{LLAMA}/llama-b13171-bin-macos-arm64.tar.gz"), "llama", 0.02);
    let speech = Item("speech model", format!("{HF}/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin"), "speech.bin", 0.19);
    if big {
        ("qwen3.5-4b", vec![
            llama,
            Item("answer model", format!("{HF}/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf"), "models/qwen3.5-4b/Qwen3.5-4B-Q4_K_M.gguf", 2.74),
            Item("screen-reading add-on", format!("{HF}/unsloth/Qwen3.5-4B-GGUF/resolve/main/mmproj-F16.gguf"), "models/qwen3.5-4b/mmproj-F16.gguf", 0.67),
            speech,
        ])
    } else {
        ("qwen3.5-2b", vec![
            llama,
            Item("answer model", format!("{HF}/unsloth/Qwen3.5-2B-GGUF/resolve/main/Qwen3.5-2B-Q4_K_M.gguf"), "models/qwen3.5-2b/Qwen3.5-2B-Q4_K_M.gguf", 1.28),
            Item("screen-reading add-on", format!("{HF}/unsloth/Qwen3.5-2B-GGUF/resolve/main/mmproj-F16.gguf"), "models/qwen3.5-2b/mmproj-F16.gguf", 0.67),
            speech,
        ])
    }
}

#[cfg(windows)]
fn items(gpu: bool) -> (&'static str, Vec<Item>) {
    if gpu {
        ("ornith-1.5-9b", vec![
            Item("model server", format!("{LLAMA}/llama-b13171-bin-win-cuda-12.4-x64.zip"), "llama", 0.38),
            Item("GPU libraries", format!("{LLAMA}/cudart-llama-bin-win-cuda-12.4-x64.zip"), "llama", 0.39),
            Item("speech server", format!("{WHISPER}/whisper-bin-win-cuda-12.4.0-x64.zip"), "whisper", 0.74),
            Item("answer model", format!("{HF}/ornith-ai/Ornith-1.5-9B-GGUF/resolve/main/Ornith-1.5-9B-Q4_K_M.gguf"), "models/ornith-1.5-9b/Ornith-1.5-9B-Q4_K_M.gguf", 5.78),
            Item("screen-reading add-on", format!("{HF}/ornith-ai/Ornith-1.5-9B-GGUF/resolve/main/mmproj-Ornith-1.5-9B-BF16.gguf"), "models/ornith-1.5-9b/mmproj-Ornith-1.5-9B-BF16.gguf", 0.92),
            Item("speech model", format!("{HF}/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin"), "speech.bin", 0.57),
        ])
    } else {
        ("qwen3.5-4b", vec![
            Item("model server", format!("{LLAMA}/llama-b13171-bin-win-cpu-x64.zip"), "llama", 0.03),
            Item("speech server", format!("{WHISPER}/whisper-bin-x64.zip"), "whisper", 0.01),
            Item("answer model", format!("{HF}/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf"), "models/qwen3.5-4b/Qwen3.5-4B-Q4_K_M.gguf", 2.74),
            Item("screen-reading add-on", format!("{HF}/unsloth/Qwen3.5-4B-GGUF/resolve/main/mmproj-F16.gguf"), "models/qwen3.5-4b/mmproj-F16.gguf", 0.67),
            Item("speech model", format!("{HF}/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin"), "speech.bin", 0.19),
        ])
    }
}

pub fn ready(app: &AppHandle) -> bool {
    runtime(app).is_ok_and(|r| r.join("ready.json").is_file())
}

/// What setup would download, so the page can show it before the user agrees.
#[tauri::command]
pub fn setup_plan(app: AppHandle) -> Value {
    let gpu = has_gpu();
    let (model, list) = items(gpu);
    let total: f64 = list.iter().map(|i| i.3).sum();
    let sized = if cfg!(target_os = "macos") { "sized for this Mac's memory" } else if gpu { "sized for your NVIDIA graphics card" } else { "sized to run on your processor" };
    json!({ "sized": sized, "model": model, "gb": (total * 10.0).round() / 10.0, "ready": ready(&app), "launcher": super::launcher().is_some(),
            "items": list.iter().map(|i| i.0).collect::<Vec<_>>() })
}

/// Downloads every missing file, reporting progress, then starts the servers.
/// Runs only when the user presses the button, so it fetches from GitHub and Hugging Face even with
/// "keep everything on this computer" on; nothing else is sent.
#[tauri::command]
pub async fn run_setup(app: AppHandle, progress: Channel<Value>) -> Result<String, String> {
    let dir = runtime(&app)?;
    let (model, list) = items(has_gpu());
    let client = reqwest::Client::builder().build().map_err(|e| e.to_string())?;
    let total: f64 = list.iter().map(|i| i.3).sum::<f64>() * 1e9;
    let mut done = 0.0;
    for Item(name, url, to, size) in &list {
        let zip = url.ends_with(".zip") || url.ends_with(".tar.gz");
        let dest = dir.join(to);
        let mark = if zip { dest.join(format!(".{}", url.rsplit('/').next().unwrap_or("zip"))) } else { dest.clone() };
        if mark.exists() {
            done += size * 1e9;
            continue;
        }
        let file = if zip { dir.join("download.archive") } else { dest.with_extension("part") };
        std::fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
        let r = client.get(url).send().await.and_then(|r| r.error_for_status()).map_err(|e| format!("{name}: {e}"))?;
        let mut out = std::fs::File::create(&file).map_err(|e| e.to_string())?;
        let mut stream = r.bytes_stream();
        let mut got = 0.0;
        let mut last = std::time::Instant::now();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("{name}: {e}"))?;
            out.write_all(&chunk).map_err(|e| e.to_string())?;
            got += chunk.len() as f64;
            if last.elapsed().as_millis() > 250 {
                last = std::time::Instant::now();
                let _ = progress.send(json!({ "name": name, "share": ((done + got) / total).min(0.99) }));
            }
        }
        drop(out);
        if zip {
            std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
            // Windows 10 and later and macOS ship bsdtar, which unpacks zips and tarballs.
            let ok = super::hidden("tar").arg("-xf").arg(&file).arg("-C").arg(&dest).status().map_err(|e| e.to_string())?.success();
            let _ = std::fs::remove_file(&file);
            if !ok {
                return Err(format!("{name}: could not unpack the download"));
            }
            std::fs::write(&mark, "").map_err(|e| e.to_string())?;
        } else {
            std::fs::rename(&file, &dest).map_err(|e| e.to_string())?;
        }
        done += size * 1e9;
    }
    std::fs::write(dir.join("ready.json"), json!({ "model": model }).to_string()).map_err(|e| e.to_string())?;
    let _ = progress.send(json!({ "name": "last pieces", "share": 1.0 }));
    start(&app)?;
    Ok(model.to_string())
}

fn find(dir: &Path, name: &str) -> Option<PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find(&p, name) {
                return Some(f);
            }
        } else if p.file_name().is_some_and(|n| n == name) {
            return Some(p);
        }
    }
    None
}

/// Starts both servers from the runtime folder and records their ids so quitting stops them.
pub fn start(app: &AppHandle) -> Result<(), String> {
    let dir = runtime(app)?;
    let up = |port| std::net::TcpStream::connect(("127.0.0.1", port)).is_ok();
    let gpu = cfg!(target_os = "macos") || dir.join("llama").read_dir().map(|d| d.flatten().any(|e| e.file_name().to_string_lossy().contains("cuda"))).unwrap_or(false);
    let mut ids = vec![];
    if !up(8091) {
        let exe = find(&dir.join("llama"), &format!("llama-server{EXE}")).ok_or("The model server is missing; delete the runtime folder and run setup again")?;
        let mut c = super::hidden(exe.to_str().unwrap_or_default());
        c.args(["--host", "127.0.0.1", "--port", "8091", "--models-dir"]).arg(dir.join("models"));
        c.args(["--models-max", "1", "--no-ui", "--offline", "--jinja", "-np", "1", "--sleep-idle-seconds", "900"]);
        // Macs share memory with the model: a small context and cache, like scripts/start.sh.
        c.args(["-c", if gpu && cfg!(windows) { "16384" } else { "8192" }]);
        #[cfg(target_os = "macos")]
        c.args(["--cache-ram", "512", "-ngl", "99"]);
        ids.push(c.spawn().map_err(|e| e.to_string())?.id().to_string());
    }
    if !up(8092) {
        // The Mac app carries whisper-server next to its own executable (bundle.externalBin).
        #[cfg(target_os = "macos")]
        let exe = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("whisper-server");
        #[cfg(windows)]
        let exe = find(&dir.join("whisper"), "whisper-server.exe").ok_or("The speech server is missing; delete the runtime folder and run setup again")?;
        let mut c = super::hidden(exe.to_str().unwrap_or_default());
        c.args(["--host", "127.0.0.1", "--port", "8092", "-m"]).arg(dir.join("speech.bin"));
        c.args(["-ac", "768", "-l", "en", "-sns", "-nt", "--inference-path", "/v1/audio/transcriptions"]);
        ids.push(c.spawn().map_err(|e| e.to_string())?.id().to_string());
    }
    app.state::<super::Servers>().0.lock().unwrap().extend(ids);
    Ok(())
}
