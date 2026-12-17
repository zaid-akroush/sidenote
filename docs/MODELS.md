# Models

Pick a model by how much memory you have. The model, its vision file and the speech model all share one pool of memory on a Mac, so a model that is too big makes the whole machine lag.

## Answer model

| Memory | Model | Size | Notes |
| --- | --- | --- | --- |
| 8 GB | [Qwen3.5 2B](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF), `Q4_K_M` and `mmproj-F16` | about 1.9 GB | **Tested.** One model for text and screen reading. Short, correct answers in about a second. Like any small offline model it can invent recent facts such as sports results. |
| 8 GB, tight | [SmolVLM2 500M](https://huggingface.co/ggml-org/SmolVLM2-500M-Video-Instruct-GGUF), `Q8_0` and its `mmproj` | about 0.55 GB | **Tested.** Uses the least memory, but follows instructions poorly and invents facts. |
| 16 GB | [Qwen3.5 4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF), `Q4_K_M` and `mmproj-F16` | about 3.4 GB | **Tested.** Better answers. On an 8 GB Mac it filled memory and made the machine lag. |
| 16 GB or more | [Ornith 1.5 9B](https://huggingface.co/ornith-ai/Ornith-1.5-9B-GGUF), built on Qwen3.5 9B | about 6 GB | Not tested on a Mac. Tested on Windows (below). |

The table above was measured on an 8 GB Apple M1.

## Tested on Windows

Intel Core i7-12650H, 16 GB RAM, NVIDIA RTX 3070 Laptop GPU (8 GB), llama.cpp b13171. Each model answered the same 8 prompts Sidenote sends during a call: two technical questions, two misheard ones ("Kaptheeram" for CAP theorem, "TCP and UTC" for TCP and UDP), a behavioural question, small talk, a coding task and a meeting summary. Speed is the writing speed in tokens per second.

| Model | GPU memory | Speed | Result |
| --- | --- | --- | --- |
| [Ornith 1.5 9B](https://huggingface.co/ornith-ai/Ornith-1.5-9B-GGUF) `Q4_K_M` | 6.6 GB | 31 tok/s | **Recommended with a GPU.** Correct code in a fence, read "TCP and UTC" as UDP, natural first-person answers. Missed CAP theorem. |
| [Qwen3.5 4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF) `Q4_K_M` | 4.3 GB | 84 tok/s | **Recommended without a GPU, or for speed.** Nearly as good as the 9B: correct code, read UDP correctly. Answers in under a second. |
| [Qwen3.5 9B](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF) `Q4_K_M` | 6.6 GB | 30 tok/s | Broken code without a fence, summary without a title, took "UTC" literally. Ornith, built on it, does better. |
| [Gemma 4 12B](https://huggingface.co/unsloth/gemma-4-12b-it-GGUF) `IQ4_XS` | 6.2 GB | 21 tok/s | Best-formatted summary, but slow and took "UTC" literally. |
| [Ministral 3 8B](https://huggingface.co/unsloth/Ministral-3-8B-Instruct-2512-GGUF) `Q4_K_M` | 6.2 GB | 35 tok/s | Markdown in the summary, took "UTC" literally, chatty small talk. |
| [Gemma 4 26B-A4B](https://huggingface.co/unsloth/gemma-4-26B-A4B-it-GGUF) `UD-IQ3_XXS` | 6.2 GB + RAM | 25 to 30 tok/s | The best answers of all: said "I think you mean UDP", titled summary, careful code. Too big for 8 GB of GPU memory alone; part of it runs from RAM, so it needs 32 GB of RAM to leave room for everything else. |
| [Qwen3.6 35B-A3B](https://huggingface.co/unsloth/Qwen3.6-35B-A3B-GGUF) `UD-IQ2_M` | 6.2 GB + RAM | 26 to 37 tok/s | Good and fast, but invented an answer for "Kaptheeram". Not recommended. |
| [Gemma 4 E4B](https://huggingface.co/unsloth/gemma-4-E4B-it-GGUF) `Q4_K_M` | 4.6 GB | 67 tok/s | Good small model: titled summary, said it did not know "Kaptheeram". Put one spoken answer in a code fence. |
| [Qwen3.5 2B](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF) `Q4_K_M` | 2.5 GB | 163 tok/s | Very fast and fine for short answers, but invented a meaning for "Kaptheeram" and took "UTC" literally. |
| [Granite 4.1 8B](https://huggingface.co/unsloth/granite-4.1-8b-GGUF) `Q4_K_M` | 6.1 GB | 27 tok/s | Careful, correct, but long and formal answers; got TCP and UDP backwards. |
| [Ministral 3 14B](https://huggingface.co/unsloth/Ministral-3-14B-Instruct-2512-GGUF) `Q3_K_M` | 6.1 GB | 15 tok/s | Not recommended: slow, invented a "Kapturam" tool, and added unrelated text after the code. |
| [gpt-oss 20B](https://huggingface.co/unsloth/gpt-oss-20b-GGUF) `Q4_K_M` | 6.2 GB + RAM | 16 to 39 tok/s | Not recommended: invented a quote for "Kaptheeram" and put small talk in a code fence. |

In the real app (spoken questions through the speakers, `large-v3-turbo` on the GPU, auto-answer on), the time from the end of a question to a finished answer was:

| Model | Median | Notes |
| --- | --- | --- |
| Qwen3.5 2B | 1.4 s | Fastest. |
| Qwen3.5 4B | 1.5 s | Once answered as "you" instead of "I". |
| Gemma 4 E4B | 1.7 s | |
| Qwen3.5 9B | 1.8 s | Short, correct answers. |
| Ministral 3 8B | 2.2 s | Longer, chattier answers. |
| Gemma 4 12B | 2.2 s | Short answers; gave CAP theorem as only a consistency or availability trade-off. |
| Ornith 1.5 9B | 2.3 s | The fullest answers. |
| Qwen3.6 35B-A3B | 3.3 s | |
| Gemma 4 26B-A4B | 4.1 s | Best answers; once answered as "you". |
| Granite 4.1 8B | 4.4 s | Long answers. |
| Ministral 3 14B | 6.5 s | Too slow for a call. |
| gpt-oss 20B | over 20 s | 5 of 6 answers timed out. It does not fit in 8 GB of GPU memory next to the speech model. |

The first answer after picking a model takes 2 to 4 seconds longer while the model loads.

No model recognised "Kaptheeram" as CAP theorem. A better speech model fixes that at the source (below).

Without the GPU (CPU only, same laptop): Qwen3.5 4B writes about 14 tok/s, so an answer takes 1.5 to 3.5 seconds. Ornith 9B writes about 8 tok/s, 4 to 7 seconds per answer, which is too slow to keep up with a call.

## Speech model

| Model | Size | Notes |
| --- | --- | --- |
| [`ggml-large-v3-turbo-q5_0.bin`](https://huggingface.co/ggerganov/whisper.cpp) | about 570 MB | **Recommended with an NVIDIA GPU.** The only one to get every test sentence right, including "CAP theorem", "p99" and "gRPC". About 0.1 s per sentence on the RTX 3070, about 11 s on the CPU. |
| [`ggml-medium.en-q5_0.bin`](https://huggingface.co/ggerganov/whisper.cpp) | about 540 MB | Almost as accurate as turbo, but slower on both GPU and CPU. |
| [`ggml-small-q5_1.bin`](https://huggingface.co/ggerganov/whisper.cpp) | about 190 MB | **Recommended without a GPU and on Macs.** About 1.6 s per sentence on the CPU. Heard "p99" as "RP99" and lower-cased names, but kept the meaning. |

Tested with six spoken technical sentences. On Windows, the CUDA build of whisper.cpp (`whisper-bin-win-cuda-12.4.0-x64.zip`) makes transcription 20 to 100 times faster than the CPU build (`whisper-bin-x64.zip`). The launcher uses `ggml-large-v3-turbo-q5_0.bin` when it is in `local/models/`, and the small model otherwise.

Sidenote transcribes English only for now.

## Choosing your own

- Any model that `llama-server` can load and that follows chat instructions should work.
- Screen reading needs a vision model with a matching `mmproj` file.
- If the laptop lags, move down a row. Larger models need more memory and answer more slowly.
