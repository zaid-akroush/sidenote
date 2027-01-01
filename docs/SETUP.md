# Setup

Sidenote is the app plus two local servers: a model server for answers (port 8091) and a speech server for transcription (port 8092). On first run the app offers to download what it needs and then starts both servers itself. The launcher in this repository is for choosing your own models.

- [Windows](#windows)
- [macOS](#macos)
- [Using other models or a hosted API](#other-models-and-hosted-apis)

## Windows

Requires Windows 10 or later. A GPU with 8 GB of memory runs a 9B model; without one, pick a smaller model.

### One-click setup

Install Sidenote from the [latest release](https://github.com/zaid-akroush/sidenote/releases/latest) and open it. With no servers installed, it shows **Set up Sidenote** and lists what it will download:

- With an NVIDIA GPU of 7 GB or more: the CUDA builds of llama.cpp (b13171) and whisper.cpp, [Ornith 1.5 9B](https://huggingface.co/ornith-ai/Ornith-1.5-9B-GGUF) and `ggml-large-v3-turbo-q5_0.bin`, 8.8 GB in all.
- Otherwise: the CPU builds, [Qwen3.5 4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF) and `ggml-small-q5_1.bin`, 3.6 GB in all.

The files go to `%APPDATA%\local.sidenote.desktop\runtime`. Sidenote starts the servers from there each time it opens and stops them when it quits. Delete that folder to set up again.

The steps below are for choosing your own models or building from source.

### One-time setup

1. Get the app: install `x64-setup.exe` from the [latest release](https://github.com/zaid-akroush/sidenote/releases/latest), or build it with `npx @tauri-apps/cli@2 build` (needs Rust, Node.js and the Visual Studio C++ build tools).
2. Get this repository (clone it, or download it as a ZIP and unpack it). The launcher and the `local\` folder live here. Create `local\llama`, `local\whisper` and `local\models` inside it.
3. Download a Windows build of [llama.cpp](https://github.com/ggml-org/llama.cpp/releases) (tested: b13171; `win-cuda` for NVIDIA GPUs, `win-vulkan` for others, `win-cpu-x64` without a GPU) and unpack it into `local\llama\`.
4. Download [whisper.cpp](https://github.com/ggml-org/whisper.cpp/releases) and unpack it into `local\whisper\`: `whisper-bin-win-cuda-12.4.0-x64.zip` for NVIDIA GPUs (20 to 100 times faster), `whisper-bin-x64.zip` otherwise.
5. Download the models into `local\models\`. The [model guide](MODELS.md) says which to pick. For a first run:
   - `Qwen3.5-9B-Q4_K_M.gguf` and `mmproj-F16.gguf` from [unsloth/Qwen3.5-9B-GGUF](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF), in their own subfolder such as `local\models\Qwen3.5-9B\`, so screen reading works.
   - `ggml-large-v3-turbo-q5_0.bin` (NVIDIA GPU) or `ggml-small-q5_1.bin` (no GPU) from [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp)
6. Optional: to name the models or set their options, copy `models.example.ini` to `models.ini` and edit the paths in it. Every model in `local\models\` is offered too, with or without `models.ini`.

### Run

Run `Sidenote.cmd`. It starts both servers, opens the app, and stops the servers when the app quits.

`sidenote.exe` started from a checkout's `src-tauri\target\release\`, or moved to `release\` in the checkout, also starts the servers, because it finds `scripts\start.ps1` above it. An installed copy cannot find the script: run `Sidenote.cmd`, or start the servers yourself with `powershell -File scripts\start.ps1 -ServersOnly` before opening the app.

## macOS

Requires macOS 14.6 or later on Apple silicon.

### One-click setup

1. Install Sidenote from the [latest release](https://github.com/zaid-akroush/sidenote/releases/latest) `.dmg` by dragging it to Applications.
2. Open it. The app is not notarized by Apple, so the first time macOS says *"Sidenote.app" Not Opened*. Click **Done**, open System Settings › Privacy & Security, scroll down, click **Open Anyway** next to the Sidenote message and confirm with your password. (Or run `xattr -dr com.apple.quarantine /Applications/Sidenote.app` once in Terminal.)
3. Sidenote shows **Set up Sidenote** and lists what it will download:
   - With 8 GB of memory: llama.cpp (b13171), [Qwen3.5 2B](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF) and `ggml-small-q5_1.bin`, 2.2 GB in all.
   - With 16 GB or more: llama.cpp, [Qwen3.5 4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF) and `ggml-small-q5_1.bin`, 3.6 GB in all.

   The speech server (whisper.cpp v1.9.6, built with Metal) ships inside the app. The files go to `~/Library/Application Support/local.sidenote.desktop/runtime`. Sidenote starts the servers from there each time it opens and stops them when it quits. Delete that folder to set up again.
4. Allow the microphone, and system audio and screen recording when you first use Listen and Read screen. macOS may also ask whether Sidenote may *bypass the system private window picker*: click **Allow**, or Read screen sees only the wallpaper.

After an update, macOS can still show Sidenote as allowed under Screen & System Audio Recording while blocking the new version. Remove it there with the minus button and press Read screen again.

The steps below are for choosing your own models or building from source.

### One-time setup

1. Install the app from the [latest release](https://github.com/zaid-akroush/sidenote/releases/latest) `.dmg` and get this repository for its launcher. Or install Rust, Xcode and `cmake` and build the app: `sh scripts/build-whisper.sh && npx @tauri-apps/cli@2 build --bundles app`. If you have an Apple Development certificate (`security find-identity -v -p codesigning`), build with `APPLE_SIGNING_IDENTITY="Apple Development"` in front: macOS then remembers the microphone, system audio and screen permissions across rebuilds instead of asking again.
2. Download the `macos-arm64` build of [llama.cpp](https://github.com/ggml-org/llama.cpp/releases) (tested: b13171) and unpack it into `local/llama/`.
3. Build `whisper-server`: `sh scripts/build-whisper.sh` (needs `cmake` and the Xcode command line tools) puts it in `src-tauri/binaries/`, where an app build picks it up. Copy it to `local/whisper/whisper-server` for the launcher.
4. Download the models into `local/models/`. The [model guide](MODELS.md) says which to pick. For a first run on an 8 GB Mac:
   - `Qwen3.5-2B-Q4_K_M.gguf` and `mmproj-F16.gguf` from [unsloth/Qwen3.5-2B-GGUF](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF), in their own subfolder such as `local/models/Qwen3.5-2B/`, so screen reading works.
   - `ggml-small-q5_1.bin` from [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp)

### Run

Double-click `Sidenote.command`. If you installed the app from the release `.dmg`, run `sh scripts/start.sh` instead: it uses `/Applications/Sidenote.app` when there is no build. Allow microphone, system audio and screen recording when macOS asks. The launcher offers every model in `local/models/` (or the *Models folder* in Settings) and loads the one you pick.

A build without a certificate asks for these permissions again after each rebuild.

## Other models and hosted APIs

- **More local models:** choose *Load model…* at the end of any model list and pick a `.gguf` file. To offer a whole folder instead, in Settings, set *Models folder* to a folder of `.gguf` files, then quit and start Sidenote again. Every model in it appears in the model picker. To read the screen with a model, put it in its own subfolder with its `mmproj` file. On macOS you can also pass the folder once: `sh scripts/start.sh ~/models`.
- **A hosted API:** in Settings, untick *Block connections to anything but this computer*, then set the server address and key.

## Continuous builds

`.github/workflows/build.yml` builds both platforms on GitHub.
