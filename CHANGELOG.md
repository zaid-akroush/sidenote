# Changelog

All notable changes to Sidenote are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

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

[1.0.0]: https://github.com/zaid-akroush/sidenote/releases/tag/v1.0.0
