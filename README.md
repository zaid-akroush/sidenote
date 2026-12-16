<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/logo-dark.svg">
    <img src=".github/logo-light.svg" alt="Sidenote" height="72">
  </picture>
</p>

<p align="center">
  <b>A private meeting assistant that runs on your own computer.</b><br>
  It listens to a conversation, suggests what to say, reads your screen and keeps notes, all with local models.
</p>

<p align="center">
  <a href="https://github.com/zaid-akroush/sidenote/releases/latest"><b>Download</b></a> ·
  <a href="docs/SETUP.md">Setup</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="docs/MODELS.md">Models</a>
</p>

<p align="center">
  <a href="https://github.com/zaid-akroush/sidenote/releases/latest"><img alt="Version 1.0.1" src="https://img.shields.io/badge/version-1.0.1-f4a26b"></a>
  <a href="https://github.com/zaid-akroush/sidenote/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/zaid-akroush/sidenote/actions/workflows/build.yml/badge.svg"></a>
  <img alt="Windows and macOS" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS-555">
  <img alt="Built with Rust and Tauri" src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri-b7410e">
  <img alt="Runs offline" src="https://img.shields.io/badge/runs-offline-2e7d32">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset=".github/screenshots/live-light.png">
    <img src=".github/screenshots/live-dark.png" alt="Sidenote's Live view during a meeting: what the other person says on the left, a suggested answer beside each question on the right" width="760">
  </picture>
</p>

## Features

- 🎧 **Live transcript**: hears your microphone and the other person's audio, and writes down who said what.
- 💬 **Suggested answers**: when the other person asks something, a reply you could say appears beside their line, in your voice.
- 📝 **Answers from your notes**: keep prepared answers in your notes, such as interview questions, and Sidenote answers from them.
- 🖥️ **Reads your screen**: copies the questions and tasks on screen and answers each one, code included.
- 🎙️ **Hold to talk**: ask a question by voice without touching the window.
- 🗂️ **Notes that write themselves**: each conversation is saved as plain Markdown with a summary on top. Sort notes into folders by dragging, and rewrite them with a sentence.
- 🧠 **Long meetings**: older parts are folded into a running summary, so the model never runs out of room.
- 🔎 **Fact checks**: optional Wikipedia lookups for people, events and anything current. Off by default.
- 🔒 **Stays on your computer**: by default it only connects to your own machine, and its window is hidden from screen shares.
- 🎨 **Fits your setup**: light and dark themes, text size, opacity, and any local model you point it at.

## Screenshots

| Notes | Settings |
| --- | --- |
| <picture><source media="(prefers-color-scheme: light)" srcset=".github/screenshots/notes-light.png"><img src=".github/screenshots/notes-dark.png" alt="Notes view: notes sorted into a folder, and an open note with a summary at the top and the transcript below" width="380"></picture> | <picture><source media="(prefers-color-scheme: light)" srcset=".github/screenshots/settings-light.png"><img src=".github/screenshots/settings-dark.png" alt="Settings view: a list of sections on the left (Listening, Answers, Appearance, Privacy, Models, Advanced) and the Listening options" width="380"></picture> |

| Dark | Light |
| --- | --- |
| <img src=".github/screenshots/live-dark.png" alt="Live view in dark mode" width="380"> | <img src=".github/screenshots/live-light.png" alt="Live view in light mode" width="380"> |

## Download

| Windows 10 or later | macOS 14.6+ (Apple silicon) |
| --- | --- |
| [The `x64-setup.exe` installer](https://github.com/zaid-akroush/sidenote/releases/latest), or the portable `sidenote.exe` | [The `aarch64.dmg` disk image](https://github.com/zaid-akroush/sidenote/releases/latest) |

The download is the app only. The local model and speech servers come from the [setup steps](docs/SETUP.md).

## Get started

1. Follow [Setup](docs/SETUP.md) for your system once: the model server, the speech server and a model.
2. Start Sidenote: `sidenote.exe` (or `Sidenote.cmd`) on Windows, `Sidenote.command` on a Mac. It starts the servers, and stops them when you quit.
3. Press **Listen** and join your call. Wear headphones, so the microphone hears only you.

### Shortcuts

They work from any app. On a Mac, use Cmd+Option instead of Ctrl+Alt.

| Shortcut | Action |
| --- | --- |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>L</kbd> | Listen, or stop listening |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>A</kbd> | Answer now |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Read the screen |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> (hold) | Ask by voice |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>H</kbd> | Hide or show the window |

## Documentation

| Page | What is in it |
| --- | --- |
| [Setup](docs/SETUP.md) | Installing, building and starting Sidenote on Windows and macOS |
| [User guide](docs/GUIDE.md) | The window, the actions, using it in a conversation, troubleshooting |
| [Models](docs/MODELS.md) | Which local models to run for your amount of memory |

## Limits

- Hiding from screen shares works on Windows 10 2004 or later. Recent macOS versions let apps using ScreenCaptureKit capture protected windows, so test it in your meeting app first.
- It cannot hide from a camera pointed at the screen.
- Recording a conversation may need everyone's consent where you live.

## Credits

The logo lettering is based on [Gochi Hand](https://fonts.google.com/specimen/Gochi+Hand) by Huerta Tipográfica, used under the SIL Open Font License 1.1.
