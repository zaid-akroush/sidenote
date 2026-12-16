![Sidenote](.github/logo.svg)

Private meeting assistant in Rust (Tauri). It transcribes the microphone and system audio, answers questions, reads the screen and writes notes, using local models.

## Windows

Run `Sidenote.cmd`. It starts the model server (port 8091) and speech server (port 8092), opens the app, and stops both servers when the app quits. Edit `models.ini` to change which models it offers. Ornith 1.5 9B is the default; pick another beside Fast/Deep or in Settings.

Build: `npx @tauri-apps/cli@2 build` (Rust is in `D:\rust`; set `RUSTUP_HOME` and `CARGO_HOME` to its subfolders).

Shortcuts (Ctrl+Alt, or Cmd+Option on a Mac): `L` listen, `S` read screen, `A` answer now, `H` hide or show, hold `Space` to ask by voice.

By default the app only connects to this computer. Untick "Block connections" in Settings to use a hosted API.

## macOS 14.6 or later (Apple silicon)

Double-click `Sidenote.command`. It starts both servers from `local/`, opens the app, and stops the servers when the app quits. Allow microphone, system audio and screen recording when asked.

One-time setup:

1. Install Rust and Xcode, then `npx @tauri-apps/cli@2 build --bundles app`.
2. Unpack the `macos-arm64` build of [llama.cpp](https://github.com/ggml-org/llama.cpp/releases) (tested: b13171) into `local/llama/`.
3. Build `whisper-server` from [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (tested: v1.9.6) with `-DBUILD_SHARED_LIBS=OFF -DGGML_METAL_EMBED_LIBRARY=ON` and copy it to `local/whisper/`.
4. Put `Qwen3.5-4B-Q4_K_M.gguf` and `mmproj-F16.gguf` from [unsloth/Qwen3.5-4B-GGUF](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF), and `ggml-small-q5_1.bin` from [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp), into `local/models/`.

Other models: `sh scripts/start.sh model.gguf mmproj.gguf speech.bin`.

`.github/workflows/build.yml` builds both platforms on GitHub.

## Limits

- Hiding from capture is complete on Windows 10 2004 or later. Recent macOS versions let apps using ScreenCaptureKit capture protected windows, so test it in your meeting app first.
- It cannot hide from a camera pointed at the screen.
- Recording a conversation may need everyone's consent where you live.
