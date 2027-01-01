# User guide

Sidenote sits on top of your other windows. It listens, answers, reads your screen and keeps notes. By default everything runs on your own computer.

- [The window](#the-window)
- [Actions](#actions)
- [Using it in a conversation](#using-it-in-a-conversation)
- [Settings worth knowing](#settings-worth-knowing)
- [Troubleshooting](#troubleshooting)

Install and models: [Setup](SETUP.md), [Models](MODELS.md).

## The window

| View | What it is |
| --- | --- |
| **Live** | The conversation. What you say is on the left and answers appear beside the line they belong to. |
| **Notes** | Every saved session. Edit one, ask the model to rewrite it ("list only the action items"), or delete it. *New folder* makes a folder; drag notes onto a folder to file them, or onto empty space to take them out. Right-click a folder to rename or delete it (its notes move out, never deleted). *Show files* opens the plain Markdown files. |
| **Settings** | Servers, answer style, window opacity and privacy options. |

Drag the header to move the window. The close button hides it; Sidenote keeps running in the menu bar (Windows: notification area), where you can also start actions, open a view, or quit.

## Actions

The empty Live page has one button for each action. The same keys work from any app (Ctrl+Alt on Windows, Cmd+Option on a Mac).

| Action | Key | What it does |
| --- | --- | --- |
| Listen | `L` | Starts or stops listening to the microphone and system audio. Writes a note when you stop. |
| Read screen | `S` | Sends a picture of your screen to the vision model and answers about it. |
| Answer now | `A` | Suggests what you could say next, based on the latest lines. |
| Hold to talk | `Space` | Records while you hold it, then asks your question. |
| Hide window | `H` | Hides or shows the window. |

You can also type a question in the box at the bottom. Choose **Fast** or **Deep** to pick the model for that answer. Press Escape to stop an answer that is still being written.

## Using it in a conversation

1. **Wear headphones.** The microphone is you and system audio is the other person. Without headphones the microphone also hears the speakers and the two voices mix.
2. **Press Listen.** The status line shows which sources are working.
3. **Choose how it helps** under *While listening* in Settings: only take notes, answer questions you are asked, or answer everything the other person says.
4. **Press Listen again to stop.** The transcript is saved first, then a short summary is added on top.

## Settings worth knowing

Settings has six sections; the list on the left jumps to each one. Changes wait until you press **Save changes** in the bar that appears at the bottom, or **Discard** to put everything back. The bar stays on every page until you choose.

| Section | Setting | What it does |
| --- | --- | --- |
| Listening | While listening, Sidenote should | Only take notes, answer questions you are asked, or answer everything the other person says. |
| Listening | Write down what I say | Off: only the other person is written down. Hold to talk still works. |
| Listening | Keep long meetings in memory | Past 40 lines, older lines become a short summary the AI keeps, plus the latest 20 word for word. A divider marks where the summary ends. The transcript and note stay whole. |
| Answers | About you | Who you are and what the meeting is about, given to the AI with every question. |
| Answers | Look up facts online | Questions about people, places, events and anything current are checked on Wikipedia. Only the question is sent. Off by default, and unavailable while *Keep everything on this computer* is on. |
| Appearance | Theme, Text size, Window opacity | Light, dark or match the system; larger or smaller text; see through the window. They preview as you change them. |
| Privacy | Hide this window from screen shares and recordings | Keeps Sidenote out of screen sharing. |
| Privacy | Keep everything on this computer | Blocks every connection off this computer, including the Wikipedia lookup. |
| Models | Quick answers, Deep answers, Read screen | Which model does each job. *Load model…* at the end of each list adds a `.gguf` file from your computer. *Models folder* offers every model in a folder; put a model and its `mmproj` file in their own subfolder to read the screen with it. |
| Advanced | Server addresses and keys | Only for your own AI or transcription servers. |

The bottom of the section list shows the version, who made Sidenote and a *Check for updates* link.

## Troubleshooting

| Problem | Fix |
| --- | --- |
| Notes and settings do not load, or the page is blank | Rebuild the app after pulling changes. |
| "is not running at the address in Settings" | The model server is not up. Start it with the launcher, or check the address in Settings. |
| Lines are nonsense | Sidenote understands English only for now. Speak closer to the microphone, or use a larger speech model. |
| The laptop lags | Use a smaller model and close other apps. The model unloads after 15 idle minutes. |
| The microphone or screen does not work | Allow Sidenote in System Settings, Privacy & Security. |
| Answers fail late in a long meeting | The model's context is full. The Mac launcher sets 8192 tokens, so summaries use the last 12,000 characters of the transcript. |
