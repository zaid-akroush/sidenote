# Setup

Sidenote is the app plus two local servers: a model server for answers (port 8091) and a speech server for transcription (port 8092). The launcher starts both.

- [Windows](#windows)
- [macOS](#macos)
- [Using other models or a hosted API](#other-models-and-hosted-apis)

## Windows

1. Build the app: `npx @tauri-apps/cli@2 build`. Rust is expected in `D:\rust`; set `RUSTUP_HOME` and `CARGO_HOME` to its subfolders.
2. Edit `models.ini` to choose which models the app offers. Ornith 1.5 9B is the default.
3. Run `Sidenote.cmd`.

The launcher starts both servers, opens the app and stops the servers when the app quits. Pick a model beside Fast or Deep, or in Settings.

## macOS

Requires macOS 14.6 or later on Apple silicon.

### One-time setup

1. Install Rust and Xcode, then build the app: `npx @tauri-apps/cli@2 build --bundles app`.
2. Download the `macos-arm64` build of [llama.cpp](https://github.com/ggml-org/llama.cpp/releases) (tested: b13171) and unpack it into `local/llama/`.
3. Build `whisper-server` from [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (tested: v1.9.6) with `-DBUILD_SHARED_LIBS=OFF -DGGML_METAL_EMBED_LIBRARY=ON`, and copy it to `local/whisper/`.
4. Download the models into `local/models/`. The [model guide](MODELS.md) says which to pick. For a first run on an 8 GB Mac:
   - `SmolVLM2-500M-Video-Instruct-Q8_0.gguf` and `mmproj-SmolVLM2-500M-Video-Instruct-Q8_0.gguf` from [ggml-org/SmolVLM2-500M-Video-Instruct-GGUF](https://huggingface.co/ggml-org/SmolVLM2-500M-Video-Instruct-GGUF)
   - `ggml-small-q5_1.bin` from [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp)

### Run

Double-click `Sidenote.command`. Allow microphone, system audio and screen recording when macOS asks. The launcher uses the first model in `local/models/`, and its `mmproj` file if it has one.

An unsigned build can ask for these permissions again after each rebuild.

## Other models and hosted APIs

- **Another local model (macOS):** `sh scripts/start.sh model.gguf mmproj.gguf speech.bin`
- **A hosted API:** in Settings, untick *Block connections to anything but this computer*, then set the server address and key.

## Continuous builds

`.github/workflows/build.yml` builds both platforms on GitHub.
