#!/bin/sh
# macOS. Builds whisper-server (static, Metal built in) for the app bundle: src-tauri/binaries/.
# Needs git, cmake and the Xcode command line tools. CI runs it before `tauri build`.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
out="$root/src-tauri/binaries/whisper-server-aarch64-apple-darwin"
[ -x "$out" ] && exit 0
src=$(mktemp -d)
trap 'rm -rf "$src"' EXIT
git clone -q --depth 1 -b v1.9.6 https://github.com/ggml-org/whisper.cpp "$src"
# GGML_NATIVE=OFF: the build machine's CPU flags would crash older Apple silicon.
cmake -S "$src" -B "$src/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_OSX_DEPLOYMENT_TARGET=14.6 -DCMAKE_OSX_ARCHITECTURES=arm64 \
  -DBUILD_SHARED_LIBS=OFF -DGGML_METAL_EMBED_LIBRARY=ON -DGGML_NATIVE=OFF -DWHISPER_BUILD_TESTS=OFF
cmake --build "$src/build" -j 4 --target whisper-server
mkdir -p "$(dirname "$out")"
cp "$src/build/bin/whisper-server" "$out"
