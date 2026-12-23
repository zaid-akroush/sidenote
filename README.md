<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/logo-dark.svg">
    <img src=".github/logo-light.svg" alt="Sidenote" height="72">
  </picture>
</p>

<p align="center">
  <b>A private meeting assistant that runs on your own computer.</b><br>
  It listens to a conversation, suggests what to say, reads your screen and keeps notes. Every model runs on your computer.
</p>

<p align="center">
  <b>Download for <a href="https://github.com/zaid-akroush/sidenote/releases/latest">Windows</a> or <a href="https://github.com/zaid-akroush/sidenote/releases/latest">macOS</a></b> (Apple silicon). It sets itself up on first run.
</p>

<p align="center">
  <a href="https://github.com/zaid-akroush/sidenote/releases/latest"><b>Releases</b></a> ·
  <a href="docs/SETUP.md">Setup</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="docs/MODELS.md">Models</a>
</p>

<p align="center">
  <a href="https://github.com/zaid-akroush/sidenote/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/zaid-akroush/sidenote?color=f4a26b"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-blue"></a>
  <a href="https://github.com/zaid-akroush/sidenote/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/zaid-akroush/sidenote/actions/workflows/build.yml/badge.svg"></a>
  <img alt="Windows and macOS" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS-555">
  <img alt="Built with Rust and Tauri" src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri-b7410e">
  <img alt="Runs offline" src="https://img.shields.io/badge/runs-offline-2e7d32">
</p>

<p align="center">
  <a href=".github/sidenote-launch.mp4"><img src=".github/demo.gif" alt="Sidenote during a call: the other person asks how to design a rate limiter, the question is tagged, a suggested answer streams in beside it, then the meeting appears as a note" width="760"></a>
  <br><sub><a href=".github/sidenote-launch.mp4">Watch the 20-second video with sound</a></sub>
</p>

## Features

- **Live transcript.** Sidenote hears your microphone and the other person's audio, and writes down who said what.
- **Suggested answers.** When the other person asks something, a reply you could say appears beside their line, in your words.
- **Answers from your notes.** Keep prepared answers in your notes, such as interview questions, and Sidenote answers from them.
- **Screen reading.** Sidenote copies the questions and tasks on your screen and answers each one, code included.
- **Hold to talk.** Hold a shortcut and ask a question by voice, without touching the window.
- **Automatic notes.** Sidenote saves each conversation as a Markdown file with a summary on top. Drag notes into folders, or describe a change in one sentence and Sidenote rewrites the note.
- **Long meetings.** Sidenote folds older parts of the conversation into a running summary, so a long meeting still fits in the model's context window.
- **Fact checks.** Sidenote can look up people, events and other current facts on Wikipedia. This is off by default.
- **Local only.** By default Sidenote connects only to servers on your own computer, and screen shares do not show its window.
- **Settings.** Choose a light or dark theme, the text size, the window opacity and any local model.

## Download

| Windows 10 or later | macOS 14.6+ (Apple silicon) |
| --- | --- |
| [The `x64-setup.exe` installer](https://github.com/zaid-akroush/sidenote/releases/latest), or the portable `sidenote.exe` | [The `aarch64.dmg` disk image](https://github.com/zaid-akroush/sidenote/releases/latest) |

Sidenote downloads its model server and models the first time it opens: 3.6 to 8.8 GB on Windows, 2.2 to 3.6 GB on a Mac. On a Mac, the first open needs **Open Anyway** in System Settings › Privacy & Security, because the app is not notarized ([details](docs/SETUP.md#macos)).

## Get started

1. Install Sidenote and open it. It offers to download the model server and the models that suit your computer, in one click.
2. From then on, Sidenote starts the servers when it opens and stops them when you quit.
3. Press **Listen** and join your call. Wear headphones, so the microphone hears only you.

### Shortcuts

The shortcuts work in any app. On a Mac, press Cmd+Option instead of Ctrl+Alt.

| Shortcut | Action |
| --- | --- |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>L</kbd> | Listen, or stop listening |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>A</kbd> | Answer now |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Read the screen |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> (hold) | Ask by voice |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>H</kbd> | Hide or show the window |

## Screenshots

| Notes | Settings |
| --- | --- |
| <picture><source media="(prefers-color-scheme: light)" srcset=".github/screenshots/notes-light.png"><img src=".github/screenshots/notes-dark.png" alt="Notes view: notes sorted into a folder, and an open note with a summary at the top and the transcript below" width="380"></picture> | <picture><source media="(prefers-color-scheme: light)" srcset=".github/screenshots/settings-light.png"><img src=".github/screenshots/settings-dark.png" alt="Settings view: a list of sections on the left (Listening, Answers, Appearance, Privacy, Models, Advanced) and the Listening options" width="380"></picture> |

| Dark | Light |
| --- | --- |
| <img src=".github/screenshots/live-dark.png" alt="Live view in dark mode" width="380"> | <img src=".github/screenshots/live-light.png" alt="Live view in light mode" width="380"> |

## System requirements

Sidenote runs its models on your computer, so your hardware sets how fast answers arrive.

| | Minimum | Recommended |
|---|---|---|
| **Windows** | 64-bit Windows 10, 16 GB RAM, a recent 6-core CPU (no GPU needed) | 16 GB RAM and an NVIDIA GPU with 8 GB of memory (RTX 3060 / 3070 or newer) |
| **macOS** | Apple silicon (M1 or newer), 8 GB memory, macOS 14.6 | 16 GB memory or more |
| **Disk** | 4 GB free | 10 GB free |
| **Answer speed** | About 2 to 4 seconds (4B model on the CPU) | Under 2 seconds (9B model on the GPU) |

Measured on an Intel Core i7-12650H laptop with an RTX 3070 Laptop GPU (8 GB) and on an 8 GB M1 Mac. With 8 GB of GPU memory, a 9B model and the speech model fit together with about 0.5 GB to spare; close other GPU-heavy apps such as games. On a Mac, the models share memory with everything else, so a model that is too big slows the whole machine down.

## Recommended models

Download the files into `local/models/` (see [Setup](docs/SETUP.md)). To read the screen, an answer model also needs its matching `mmproj` file from the same page.

| Your computer | Answer model | Speech model |
|---|---|---|
| NVIDIA GPU, 8 GB or more | [Ornith 1.5 9B](https://huggingface.co/ornith-ai/Ornith-1.5-9B-GGUF) `Q4_K_M` (5.8 GB) and `mmproj-Ornith-1.5-9B-BF16.gguf` | [`ggml-large-v3-turbo-q5_0.bin`](https://huggingface.co/ggerganov/whisper.cpp) (0.6 GB) |
| No GPU, 16 GB RAM, or a Mac with 16 GB | [Qwen3.5 4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF) `Q4_K_M` (2.7 GB) and `mmproj-F16.gguf` | [`ggml-small-q5_1.bin`](https://huggingface.co/ggerganov/whisper.cpp) (0.2 GB) |
| Mac with 8 GB | [Qwen3.5 2B](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF) `Q4_K_M` (1.3 GB) and `mmproj-F16.gguf` | [`ggml-small-q5_1.bin`](https://huggingface.co/ggerganov/whisper.cpp) (0.2 GB) |

On Windows with an NVIDIA GPU, use the CUDA build of whisper.cpp (`whisper-bin-win-cuda-12.4.0-x64.zip`): it transcribed each test sentence in about 0.1 s, against 1.6 to 11 s for the CPU build. The [model guide](docs/MODELS.md) has every model tested and how each did.

## Documentation

| Page | What is in it |
| --- | --- |
| [Setup](docs/SETUP.md) | Installing, building and starting Sidenote on Windows and macOS |
| [User guide](docs/GUIDE.md) | The window, the actions, using it in a conversation, troubleshooting |
| [Models](docs/MODELS.md) | Which local models to run for your amount of memory |
| [Changelog](CHANGELOG.md) | What changed in each release |

## Limits

- Hiding from screen shares works on Windows 10 2004 or later. Recent macOS versions let apps using ScreenCaptureKit capture protected windows, so test it in your meeting app first.
- It cannot hide from a camera pointed at the screen.
- Recording a conversation may need everyone's consent where you live.

## Credits

The logo lettering is based on [Gochi Hand](https://fonts.google.com/specimen/Gochi+Hand) by Huerta Tipográfica, used under the SIL Open Font License 1.1.

## License

Sidenote is released under the [MIT License](LICENSE).
