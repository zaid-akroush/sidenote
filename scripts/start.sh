#!/bin/sh
# macOS. Starts the model and speech servers, then Sidenote, and stops both servers when it quits.
# With no arguments it uses local/ (see README). To override: model.gguf mmproj.gguf speech.bin [Sidenote.app]
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
PATH="$root/local/llama:$root/local/whisper:$PATH"
model=${1:-$root/local/models/Qwen3.5-4B-Q4_K_M.gguf}
mmproj=${2:-$root/local/models/mmproj-F16.gguf}
speech=${3:-$root/local/models/ggml-small-q5_1.bin}
app=${4:-$root/src-tauri/target/release/bundle/macos/Sidenote.app}
for f in "$model" "$mmproj" "$speech" "$app"; do [ -e "$f" ] || { echo "Missing $f (see README, macOS)"; exit 1; }; done
pids=
trap 'kill $pids 2>/dev/null || true' EXIT
trap 'exit 1' INT TERM HUP
# Sized for 8 GB of memory: smaller context and prompt cache, and the model unloads when idle.
llama-server --host 127.0.0.1 --port 8091 -m "$model" --mmproj "$mmproj" --alias "$(basename "$model" .gguf)" \
  -c 8192 --cache-ram 512 -ngl 99 -np 1 --jinja --offline --no-ui --sleep-idle-seconds 900 & a=$!; pids=$a
whisper-server --host 127.0.0.1 --port 8092 -m "$speech" -ac 768 -l auto -sns -nt --inference-path /v1/audio/transcriptions & pids="$pids $!"
until curl -sf http://127.0.0.1:8091/health >/dev/null; do kill -0 $a; sleep 1; done
open -W "$app"
