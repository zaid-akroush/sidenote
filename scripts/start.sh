#!/bin/sh
# macOS. Starts the model and speech servers, then Sidenote, and stops both servers when it quits.
# Serves every model in the Models folder from Settings (default local/models). To override: [models folder] [speech.bin] [Sidenote.app]
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
PATH="$root/local/llama:$root/local/whisper:$PATH"
settings="$HOME/Library/Application Support/local.sidenote.desktop/settings.json"
models=${1:-$(plutil -extract models_dir raw -o - "$settings" 2>/dev/null || true)}
models=${models:-$root/local/models}
speech=${2:-$root/local/models/ggml-small-q5_1.bin}
app=${3:-$root/src-tauri/target/release/bundle/macos/Sidenote.app}
[ -e "$app" ] || [ -n "${3:-}" ] || app=/Applications/Sidenote.app
for f in "$speech" "$app"; do [ -e "$f" ] || { echo "Missing $f (see docs/SETUP.md)"; exit 1; }; done
find "$models" -name '*.gguf' ! -name 'mmproj*' 2>/dev/null | grep -q . || { echo "No .gguf model in $models (see docs/MODELS.md)"; exit 1; }
pids=
trap 'kill $pids 2>/dev/null || true' EXIT
trap 'exit 1' INT TERM HUP
# Router mode: one model loaded at a time, loaded when picked. Sized for 8 GB: small context and cache, unloads when idle.
llama-server --host 127.0.0.1 --port 8091 --models-dir "$models" --models-max 1 \
  -c 8192 --cache-ram 512 -ngl 99 -np 1 --jinja --offline --no-ui --sleep-idle-seconds 900 & a=$!; pids=$a
whisper-server --host 127.0.0.1 --port 8092 -m "$speech" -ac 768 -l en -sns -nt --inference-path /v1/audio/transcriptions & pids="$pids $!"
until curl -sf http://127.0.0.1:8091/health >/dev/null; do kill -0 $a; sleep 1; done
open -W "$app"
