# Using Sidenote

Sidenote sits on top of your other windows. It listens to a conversation, answers questions, reads your screen and keeps notes. By default everything runs on your own computer.

## The window

The header has three views and a Listen button.

- **Live** is the conversation. What you say appears on the left and answers appear beside the line they belong to.
- **Notes** lists every saved session. Open one to edit it, ask the model to rewrite it ("list only the action items"), or delete it. *Open folder* shows the files, which are plain Markdown.
- **Settings** holds the model and speech servers, the answer style, the window opacity and privacy options.

Drag the header to move the window. The cross quits and saves the note first.

## Actions

The empty Live page has one button for each action. The same keys work from any app (Cmd+Option on a Mac, Ctrl+Alt on Windows).

| Action | Key | What it does |
| --- | --- | --- |
| Listen | L | Starts or stops listening to the microphone and system audio, and writes a note when you stop. |
| Read screen | S | Sends a picture of your screen to the vision model and answers about it. |
| Answer now | A | Suggests what you could say next, based on the latest lines. |
| Hold to talk | Space | Records while you hold it, then asks your question out loud. |
| Hide window | H | Hides or shows the window. |

You can also type a question in the box at the bottom. Choose **Fast** or **Deep** to pick the model for that answer. Press Escape to stop an answer that is still being written.

## Using it in a conversation

1. Wear headphones. The microphone is you and system audio is the other person. Without headphones the microphone also hears the speakers and the two voices mix.
2. Press Listen. The status line shows which sources are working.
3. In Settings, choose *While listening*: only take notes, answer questions you are asked, or answer everything the other person says. Put who you are and what the meeting is about in *Background for answers*.
4. Press Listen again to stop. The transcript is saved first, then a short summary is added on top.

If you share your screen, keep *Keep this window out of screen shares and recordings* ticked. Lower the opacity in Settings to see through the window. It updates as you drag, and Save keeps it.

## Running it locally

Sidenote talks to two local servers:

- a model server (llama.cpp's `llama-server`, port 8091) for answers, summaries and screen reading
- a speech server (whisper.cpp's `whisper-server`, port 8092) for transcription

The launcher starts both and stops them when the app quits. Setup for each platform is in the [README](../README.md). On a Mac it uses the first model in `local/models/`, and its `mmproj` file if it has one. *Block connections to anything but this computer* in Settings stops the app from reaching any other host.

## Which models to use

Pick by how much memory you have. The numbers below were measured on an 8 GB Apple M1, where the model, the vision file and speech all share one pool of memory.

| Memory | Model | Size on disk | Notes |
| --- | --- | --- | --- |
| 8 GB | [SmolVLM2 500M](https://huggingface.co/ggml-org/SmolVLM2-500M-Video-Instruct-GGUF) (`Q8_0` plus its `mmproj`) | about 0.55 GB | Tested. One model for text and screen reading. The servers use about 1.2 GB together, so the laptop stays usable. Answers are short and sometimes shallow, which is fine for trying the app. |
| 16 GB | [Qwen3.5 4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF) (`Q4_K_M` plus `mmproj-F16`) | about 3.4 GB | Tested. Noticeably better answers. On an 8 GB Mac it filled memory and made the whole machine lag, so only use it with 16 GB or more. |
| 16 GB or more | [Qwen3.5 9B](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF), or a model built on it such as Ornith 1.5 9B | about 6 GB | The Windows default (`models.ini`). Best answers of these, and it needs a GPU or plenty of memory. |

Speech: `ggml-small-q5_1.bin` from [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp), about 190 MB. It handled a spoken test sentence correctly. For other languages, set *Language* in Settings.

Any model that `llama-server` can load and that follows chat instructions should work. For screen reading it must be a vision model with a matching `mmproj` file. Other families such as Gemma or Llama are untested here. Larger models need more memory and answer more slowly, so if the laptop lags, move down a row.

## When something goes wrong

- **Nothing loads or the page is blank:** rebuild the app after pulling changes.
- **"is not running at the address in Settings":** the model server is not up. Start it with the launcher, or check the address in Settings.
- **The laptop lags:** use a smaller model, or close other apps. The model unloads after 15 idle minutes.
- **Lines come out in the wrong language or as nonsense (for example Georgian):** Whisper guessed the language from a short or quiet clip. Set *Language* in Settings to your language, such as `en`, instead of `auto`.
- **The mic or screen does not work:** allow Sidenote under System Settings, Privacy & Security. An unsigned build can ask again after each rebuild.
- **Answers are cut off or fail late in a long meeting:** the model's context is full. The Mac launcher sets 8192 tokens, so summaries use the last 12,000 characters of the transcript.
