# Changelog

All notable changes to Sidenote are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [1.2.0] - 2027-01-01

### Added

- *Load model…* in every model list, in place of *Not set*. It opens a file picker in the folder of the current model and adds the `.gguf` file you choose, with its `mmproj` file when both are alone in a folder. No restart needed.
- Fewer invented answers: before answering a factual question from memory, Sidenote asks the model whether the question is about something real. If not, it says it does not know, unless the conversation or your notes explain it. Questions with *your*, *my*, *our* or *we*, such as interview questions, skip this check.

### Fixed

- On Windows, the window no longer stays empty for 2 seconds or more at launch while Sidenote checks for its servers.

### Changed

- On Windows, dropdown lists follow the light or dark theme instead of the system grey.
- On Windows, the launcher also offers the models in `local\models` when there is a `models.ini`, so *Load model…* works with one. In `models.ini`, set `mmproj` per model instead of under `[*]`, or models of another family fail to load.
- On Windows, `Sidenote.cmd` opens the newest `sidenote.exe` from `release\` or the build folder. A build moved to `release\` can stay open while the next one is built.

## [1.1.0] - 2026-12-17

### Added

- One-click setup on macOS. With 8 GB of memory Sidenote downloads llama.cpp, Qwen3.5 2B and the `small` speech model (2.2 GB); with 16 GB or more, Qwen3.5 4B instead (3.6 GB). The Mac app now carries its own speech server (whisper.cpp v1.9.6 with Metal), so nothing needs building.
- `scripts/build-whisper.sh` builds that speech server for the app bundle.

### Fixed

- The screen permission message now says what to do when macOS still lists an earlier version of Sidenote as allowed.
- Setup notes for the first open of the unnotarized Mac app (Open Anyway) and the "bypass the private window picker" prompt.

## [1.0.0] - 2026-12-17

First public release, for Windows 10 or later and macOS 14.6 or later on Apple silicon.

### Added

- Live transcript of your microphone and the other person's audio, labelled by speaker.
- Suggested answers beside each question the other person asks, in your words.
- Answers drawn from your own notes, such as prepared interview answers.
- Screen reading: Sidenote reads the questions and tasks on your screen and answers each one, code included.
- Hold to talk: hold a shortcut and ask by voice.
- Automatic notes: each conversation is saved as a Markdown file with a summary on top, in folders you can arrange.
- Long meetings fold older parts into a running summary, so they fit in the model's context window.
- Optional fact checks against Wikipedia, off by default.
- The window stays out of screen shares, recordings and remote desktop apps.
- One-click setup on Windows: Sidenote downloads the model server, the speech server and the models that suit the computer. With an NVIDIA GPU of 7 GB or more it gets Ornith 1.5 9B and `large-v3-turbo` (8.8 GB); otherwise Qwen3.5 4B and `small` (3.6 GB).
- Light and dark themes, text size, window opacity and any local model.
- Results for 12 models tested in the real app, in [docs/MODELS.md](docs/MODELS.md).

[1.2.0]: https://github.com/zaid-akroush/sidenote/releases/tag/v1.2.0
[1.1.0]: https://github.com/zaid-akroush/sidenote/releases/tag/v1.1.0
[1.0.0]: https://github.com/zaid-akroush/sidenote/releases/tag/v1.0.0
