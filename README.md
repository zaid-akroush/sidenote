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
  <a href="https://github.com/zaid-akroush/sidenote/releases/latest"><b>Download</b></a> ·
  <a href="docs/SETUP.md">Setup</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="docs/MODELS.md">Models</a>
</p>

<p align="center">
  <a href="https://github.com/zaid-akroush/sidenote/releases/latest"><img alt="Version 1.0.2" src="https://img.shields.io/badge/version-1.0.2-f4a26b"></a>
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

The download holds only the app. Install the model server and the speech server with the [setup steps](docs/SETUP.md).

## Get started

1. Install the model server, the speech server and a model once, as [Setup](docs/SETUP.md) describes for your system.
2. Start Sidenote with the launcher from this repository: `Sidenote.cmd` on Windows, `Sidenote.command` on a Mac. The launcher starts the servers and stops them when you quit.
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

## License

Sidenote is released under the [MIT License](LICENSE).
