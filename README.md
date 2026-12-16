<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/logo-dark.svg">
  <img src=".github/logo-light.svg" alt="Sidenote" height="72">
</picture>

A private meeting assistant that runs on your own computer. It listens to a conversation, answers questions, reads your screen and keeps notes, using local models. Built with Rust and Tauri.

<picture><source media="(prefers-color-scheme: light)" srcset=".github/screenshots/live-light.png"><img src=".github/screenshots/live-dark.png" alt="Sidenote's Live view during a meeting: what the other person says on the left, a suggested answer beside each question on the right" width="720"></picture>

## What it does

- **Listens** to your microphone and the other person's audio, and writes a live transcript.
- **Answers** questions and suggests what to say next, beside the line they belong to.
- **Reads your screen** and answers about what is on it.
- **Keeps notes** as plain Markdown files, with a summary added when you stop. Sort them into folders by dragging.
- **Remembers long meetings** by summarising older parts, so the model never runs out of room.
- **Can check facts on Wikipedia** for questions about people, events and anything current. Off by default.
- **Stays local.** By default it only connects to your own machine, and it can hide its window from screen shares.
- **Fits your setup:** light or dark theme, adjustable text size and opacity, and any local models you point it at.

| Notes | Settings |
| --- | --- |
| <picture><source media="(prefers-color-scheme: light)" srcset=".github/screenshots/notes-light.png"><img src=".github/screenshots/notes-dark.png" alt="Notes view: notes sorted into a folder, and an open note with a summary at the top and the transcript below" width="360"></picture> | <picture><source media="(prefers-color-scheme: light)" srcset=".github/screenshots/settings-light.png"><img src=".github/screenshots/settings-dark.png" alt="Settings view: a list of sections on the left (Listening, Answers, Appearance, Privacy, Models, Advanced) and the Listening options" width="360"></picture> |

### Light and dark

Sidenote follows your system theme, or set it in Settings.

| Dark | Light |
| --- | --- |
| <img src=".github/screenshots/live-dark.png" alt="Live view in dark mode" width="360"> | <img src=".github/screenshots/live-light.png" alt="Live view in light mode" width="360"> |

## Quick start

| | Windows | macOS 14.6+ (Apple silicon) |
| --- | --- | --- |
| Download | [Latest release](https://github.com/zaid-akroush/sidenote/releases/latest): the `x64-setup.exe` installer or `sidenote.exe` | [Latest release](https://github.com/zaid-akroush/sidenote/releases/latest): `.dmg` |
| Run | `sidenote.exe` (or `Sidenote.cmd`) | `Sidenote.command` |
| First-time setup | [Windows setup](docs/SETUP.md#windows) | [macOS setup](docs/SETUP.md#macos) |

The launcher starts the model and speech servers, opens the app, and stops the servers when you quit. On Windows, `sidenote.exe` built from this folder does the same on its own. The releases hold only the app: the models and servers come from the setup steps.

Shortcuts work from any app (Ctrl+Alt on Windows, Cmd+Option on a Mac): `L` listen, `S` read screen, `A` answer now, `H` hide or show, hold `Space` to ask by voice.

## Documentation

| Page | What is in it |
| --- | --- |
| [Setup](docs/SETUP.md) | Installing, building and starting Sidenote on Windows and macOS |
| [User guide](docs/GUIDE.md) | The window, the actions, using it in a conversation, troubleshooting |
| [Models](docs/MODELS.md) | Which local models to run for your amount of memory |

## Limits

- Hiding from capture is complete on Windows 10 2004 or later. Recent macOS versions let apps using ScreenCaptureKit capture protected windows, so test it in your meeting app first.
- It cannot hide from a camera pointed at the screen.
- Recording a conversation may need everyone's consent where you live.

## Credits

The logo lettering is based on [Gochi Hand](https://fonts.google.com/specimen/Gochi+Hand) by Huerta Tipográfica, used under the SIL Open Font License 1.1.
