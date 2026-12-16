<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/logo-dark.svg">
  <img src=".github/logo-light.svg" alt="Sidenote" height="72">
</picture>

Private meeting assistant in Rust (Tauri). It transcribes the microphone and system audio, answers questions, reads the screen and writes notes, using local models.

## Windows

Run `Sidenote.cmd`. It starts the model server (port 8091) and speech server (port 8092), opens the app, and stops both servers when the app quits. Edit `models.ini` to change which models it offers. Ornith 1.5 9B is the default; pick another beside Fast/Deep or in Settings.

Build: `npx @tauri-apps/cli@2 build` (Rust is in `D:\rust`; set `RUSTUP_HOME` and `CARGO_HOME` to its subfolders).

Shortcuts (Ctrl+Alt, or Cmd+Option on a Mac): `L` listen, `S` read screen, `A` answer now, `H` hide or show, hold `Space` to ask by voice.

How to use it, and which local models to run: [docs/GUIDE.md](docs/GUIDE.md).

By default the app only connects to this computer. Untick "Block connections" in Settings to use a hosted API.

## macOS 14.6 or later (Apple silicon)

Double-click `Sidenote.command`. It starts both servers from `local/`, opens the app, and stops the servers when the app quits. Allow microphone, system audio and screen recording when asked.

One-time setup:

1. Install Rust and Xcode, then `npx @tauri-apps/cli@2 build --bundles app`.
2. Unpack the `macos-arm64` build of [llama.cpp](https://github.com/ggml-org/llama.cpp/releases) (tested: b13171) into `local/llama/`.
3. Build `whisper-server` from [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (tested: v1.9.6) with `-DBUILD_SHARED_LIBS=OFF -DGGML_METAL_EMBED_LIBRARY=ON` and copy it to `local/whisper/`.
4. Put the two SmolVLM2 500M files (`SmolVLM2-500M-Video-Instruct-Q8_0.gguf` and `mmproj-SmolVLM2-500M-Video-Instruct-Q8_0.gguf`, about 550 MB) from [ggml-org/SmolVLM2-500M-Video-Instruct-GGUF](https://huggingface.co/ggml-org/SmolVLM2-500M-Video-Instruct-GGUF), and `ggml-small-q5_1.bin` from [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp), into `local/models/`. It is small enough for an 8 GB Mac but gives weaker answers than a 4B model. The launcher uses the first model in that folder, and its `mmproj` file if it has one.

Other models: `sh scripts/start.sh model.gguf mmproj.gguf speech.bin`.

`.github/workflows/build.yml` builds both platforms on GitHub.

## Limits

- Hiding from capture is complete on Windows 10 2004 or later. Recent macOS versions let apps using ScreenCaptureKit capture protected windows, so test it in your meeting app first.
- It cannot hide from a camera pointed at the screen.
- Recording a conversation may need everyone's consent where you live.
