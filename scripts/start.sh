#!/bin/sh
# macOS. Starts the model and speech servers, then Sidenote, and stops both servers when it quits.
# With no arguments it uses local/ (see README). To override: model.gguf mmproj.gguf speech.bin [Sidenote.app]
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
PATH="$root/local/llama:$root/local/whisper:$PATH"
model=${1:-} mmproj=${2:-}
# Default: the first model in local/models, plus its mmproj (vision) file if there is one.
for f in "$root"/local/models/*.gguf; do case $f in */mmproj*) mmproj=${mmproj:-$f} ;; *) model=${model:-$f} ;; esac; done
speech=${3:-$root/local/models/ggml-small-q5_1.bin}
app=${4:-$root/src-tauri/target/release/bundle/macos/Sidenote.app}
for f in "$model" "$speech" "$app"; do [ -e "$f" ] || { echo "Missing ${f:-a .gguf model in local/models} (see README, macOS)"; exit 1; }; done
pids=
trap 'kill $pids 2>/dev/null || true' EXIT
trap 'exit 1' INT TERM HUP
# Sized for 8 GB of memory: smaller context and prompt cache, and the model unloads when idle.
llama-server --host 127.0.0.1 --port 8091 -m "$model" ${mmproj:+--mmproj "$mmproj"} --alias "$(basename "$model" .gguf)" \
  -c 8192 --cache-ram 512 -ngl 99 -np 1 --jinja --offline --no-ui --sleep-idle-seconds 900 & a=$!; pids=$a
whisper-server --host 127.0.0.1 --port 8092 -m "$speech" -ac 768 -l auto -sns -nt --inference-path /v1/audio/transcriptions & pids="$pids $!"
until curl -sf http://127.0.0.1:8091/health >/dev/null; do kill -0 $a; sleep 1; done
open -W "$app"
