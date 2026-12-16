# Models

Pick a model by how much memory you have. The model, its vision file and the speech model all share one pool of memory on a Mac, so a model that is too big makes the whole machine lag.

## Answer model

| Memory | Model | Size | Notes |
| --- | --- | --- | --- |
| 8 GB | [SmolVLM2 500M](https://huggingface.co/ggml-org/SmolVLM2-500M-Video-Instruct-GGUF), `Q8_0` and its `mmproj` | about 0.55 GB | **Tested.** One model for text and screen reading. About 1.2 GB with speech running. Answers are short and can be shallow. |
| 16 GB | [Qwen3.5 4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF), `Q4_K_M` and `mmproj-F16` | about 3.4 GB | **Tested.** Better answers. On an 8 GB Mac it filled memory and made the machine lag. |
| 16 GB or more | [Qwen3.5 9B](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF), or one built on it such as Ornith 1.5 9B | about 6 GB | Not tested here. The Windows default in `models.ini`. Needs a GPU or plenty of memory. |

Measured on an 8 GB Apple M1.

## Speech model

| Model | Size | Notes |
| --- | --- | --- |
| [`ggml-small-q5_1.bin`](https://huggingface.co/ggerganov/whisper.cpp) | about 190 MB | **Tested.** Transcribed a spoken test sentence correctly. |

Set *Language* in Settings to your language (for example `en`) instead of `auto`. Auto-detect can guess wrong on short or quiet audio.

## Choosing your own

- Any model that `llama-server` can load and that follows chat instructions should work.
- Screen reading needs a vision model with a matching `mmproj` file.
- Other families such as Gemma or Llama have not been tested here.
- If the laptop lags, move down a row. Larger models need more memory and answer more slowly.
