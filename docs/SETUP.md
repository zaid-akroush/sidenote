# Setup

Sidenote is the app plus two local servers: a model server for answers (port 8091) and a speech server for transcription (port 8092). The launcher starts both.

- [Windows](#windows)
- [macOS](#macos)
- [Using other models or a hosted API](#other-models-and-hosted-apis)

## Windows

1. Build the app: `npx @tauri-apps/cli@2 build`. Rust is expected in `D:\rust`; set `RUSTUP_HOME` and `CARGO_HOME` to its subfolders.
2. Edit `models.ini` to choose which models the app offers. Ornith 1.5 9B is the default.
3. Run `Sidenote.cmd`, or `src-tauri\target\release\sidenote.exe`, which starts the servers itself.

The launcher starts both servers, opens the app and stops the servers when the app quits. Pick a model beside Fast or Deep, or in Settings.

## macOS

Requires macOS 14.6 or later on Apple silicon.

### One-time setup

1. Install Rust and Xcode, then build the app: `npx @tauri-apps/cli@2 build --bundles app`. If you have an Apple Development certificate (`security find-identity -v -p codesigning`), build with `APPLE_SIGNING_IDENTITY="Apple Development"` in front: macOS then remembers the microphone, system audio and screen permissions across rebuilds instead of asking again.
2. Download the `macos-arm64` build of [llama.cpp](https://github.com/ggml-org/llama.cpp/releases) (tested: b13171) and unpack it into `local/llama/`.
3. Build `whisper-server` from [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (tested: v1.9.6) with `-DBUILD_SHARED_LIBS=OFF -DGGML_METAL_EMBED_LIBRARY=ON`, and copy it to `local/whisper/`.
4. Download the models into `local/models/`. The [model guide](MODELS.md) says which to pick. For a first run on an 8 GB Mac:
   - `Qwen3.5-2B-Q4_K_M.gguf` and `mmproj-F16.gguf` from [unsloth/Qwen3.5-2B-GGUF](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF), in their own subfolder such as `local/models/Qwen3.5-2B/`, so screen reading works.
   - `ggml-small-q5_1.bin` from [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp)

### Run

Double-click `Sidenote.command`. Allow microphone, system audio and screen recording when macOS asks. The launcher offers every model in `local/models/` (or the *Models folder* in Settings) and loads the one you pick.

A build without a certificate asks for these permissions again after each rebuild.

## Other models and hosted APIs

- **More local models:** in Settings, set *Models folder* to a folder of `.gguf` files, then quit and start Sidenote again. Every model in it appears in the model picker. To read the screen with a model, put it in its own subfolder with its `mmproj` file. On macOS you can also pass the folder once: `sh scripts/start.sh ~/models`.
- **A hosted API:** in Settings, untick *Block connections to anything but this computer*, then set the server address and key.

## Continuous builds

`.github/workflows/build.yml` builds both platforms on GitHub.
