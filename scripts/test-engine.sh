#!/bin/bash
# Builds the typing engine with sanitizers and runs its tests.
set -euo pipefail

cd "$(dirname "$0")/.."
engine=Sources/OpenKey/engine
binary="$(mktemp -d)/EngineTest"
trap 'rm -rf "$(dirname "$binary")"' EXIT

clang++ -std=c++14 -g -fsanitize=address,undefined -fno-sanitize-recover=undefined \
    -Wno-deprecated-declarations -o "$binary" "$engine"/*.cpp "$engine"/tests/*.cpp
"$binary" Sources/OpenKey/macOS/ModernKey/WordLists
