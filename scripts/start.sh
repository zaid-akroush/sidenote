#!/bin/sh
# macOS. Needs: brew install llama.cpp whisper-cpp
# Usage: scripts/start.sh model.gguf mmproj.gguf ggml-small-q5_1.bin [/Applications/Sidenote.app]
set -eu
[ $# -ge 3 ] || { sed -n '2,3p' "$0"; exit 1; }
llama-server --host 127.0.0.1 --port 8091 -m "$1" --mmproj "$2" --alias "$(basename "$1" .gguf)" -c 16384 -ngl 99 -np 1 --jinja & a=$!
whisper-server --host 127.0.0.1 --port 8092 -m "$3" -ac 768 -l auto -sns -nt --inference-path /v1/audio/transcriptions & b=$!
trap 'kill $a $b 2>/dev/null' EXIT INT TERM
until curl -sf http://127.0.0.1:8091/health >/dev/null; do kill -0 $a; sleep 1; done
open -W "${4:-/Applications/Sidenote.app}"
