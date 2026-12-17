# Changelog

All notable changes to Sidenote are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [1.0.3] - 2026-12-17

Windows only. The macOS build waits on CI; use [1.0.1](https://github.com/zaid-akroush/sidenote/releases/tag/v1.0.1) on a Mac.

### Added

- One-click setup on Windows. On first start, Sidenote offers to download the model server, the speech server and the models that suit the computer, then starts them on every launch. With an NVIDIA GPU of 7 GB or more it gets the CUDA builds, Ornith 1.5 9B and `large-v3-turbo` (8.8 GB). Otherwise it gets the CPU builds, Qwen3.5 4B and `small` (3.6 GB).
- Results for 12 tested models in [docs/MODELS.md](docs/MODELS.md), measured in the real app.
- This changelog and an MIT license.

### Changed

- The dark theme is black with neutral greys.
- The app icon has a larger, centred S on a square tile, so it reads at small sizes and shows no white corners on Windows.
- Transcription keeps up with people who talk without pausing: long speech is cut at short breaths, and queued clips are transcribed together.
- Answers to a line that is still being spoken wait for it to finish instead of restarting on every new line.

### Fixed

- With "Hide this window from screen shares" on, screen shares and remote desktop apps such as RustDesk showed a black box where Sidenote sat after it was focused. It is now invisible to them.

## [1.0.2] - 2026-12-16

Windows only.

### Added

- Picking a model in the model menu loads it straight away.

### Fixed

- Fixes from a review: a note is written once per session, summaries no longer use the answer prompt, requests to a stalled model server time out, and the launcher is found next to an installed copy.

## [1.0.1]

### Added

- Answers can draw on your own notes.
- First macOS build.

## [1.0.0]

First release.

[1.0.3]: https://github.com/zaid-akroush/sidenote/releases/tag/v1.0.3
[1.0.2]: https://github.com/zaid-akroush/sidenote/releases/tag/v1.0.2
[1.0.1]: https://github.com/zaid-akroush/sidenote/releases/tag/v1.0.1
[1.0.0]: https://github.com/zaid-akroush/sidenote/releases/tag/v1.0.0
