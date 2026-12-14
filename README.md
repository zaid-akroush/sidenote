![Sidenote](.github/logo.svg)

Private meeting assistant in Rust (Tauri). It transcribes the microphone and system audio, answers questions, reads the screen and writes notes, using local models.

## Windows

Run `Sidenote.cmd`. It starts the model server (port 8091) and speech server (port 8092), opens the app, and stops both servers when the app quits. Edit `models.ini` to change which models it offers. Ornith 1.5 9B is the default; pick another beside Fast/Deep or in Settings.

Build: `npx @tauri-apps/cli@2 build` (Rust is in `D:\rust`; set `RUSTUP_HOME` and `CARGO_HOME` to its subfolders).

Shortcuts (Ctrl+Alt, or Cmd+Option on a Mac): `L` listen, `S` read screen, `A` answer now, `H` hide or show, hold `Space` to ask by voice.

By default the app only connects to this computer. Untick "Block connections" in Settings to use a hosted API.

## macOS 14.6 or later (not yet tested)

1. Install Rust and the Xcode command line tools, then `brew install llama.cpp whisper-cpp`.
2. `npx @tauri-apps/cli@2 build`, then move `Sidenote.app` to Applications.
3. `sh scripts/start.sh model.gguf mmproj.gguf ggml-small-q5_1.bin`
4. Allow microphone, system audio and screen recording when asked.

`.github/workflows/build.yml` builds both platforms on GitHub.

## Limits

- Hiding from capture is complete on Windows 10 2004 or later. Recent macOS versions let apps using ScreenCaptureKit capture protected windows, so test it in your meeting app first.
- It cannot hide from a camera pointed at the screen.
- Recording a conversation may need everyone's consent where you live.
