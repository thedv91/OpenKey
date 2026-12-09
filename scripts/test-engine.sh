#!/bin/bash
# Runs the typing engine's tests, then replays the same key streams through the C interface the
# app links against and checks that the app is given the same answers as the tests.
set -euo pipefail

cd "$(dirname "$0")/../Sources/OpenKey/engine"
# rustup puts cargo here; a shell started without the profile does not have it on the PATH.
export PATH="$HOME/.cargo/bin:$PATH"
word_lists=../macOS/ModernKey/WordLists
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

# The debug build traps arithmetic overflow; the release build is the code the app ships.
cargo test --locked
cargo test --locked --release

cargo build --locked --release --lib --example trace
trace=target/release/examples/trace
clang -std=c11 -O2 -Wall -Wextra -Werror -o "$scratch/replay" tests/c/replay.c target/release/libopenkey_engine.a

for stream in english vietnamese sentences fuzz switch api; do
    "$trace" gen "$stream" "$word_lists" "$scratch/$stream.stream"
    "$trace" run "$word_lists" "$scratch/$stream.stream" "$scratch/$stream"
    from_engine="$(cat "$scratch/$stream.app-view")"
    # Every fault the C interface catches prints a panic message, and the fuzz stream has faults
    # on purpose, so the messages are shown only when the replay itself fails.
    if ! through_c="$("$scratch/replay" "$word_lists" "$scratch/$stream.stream" "$scratch/$stream.faults" \
        "$scratch/$stream.scratch" 2> "$scratch/$stream.messages")"; then
        cat "$scratch/$stream.messages" >&2
        exit 1
    fi
    if [ "$through_c" != "$from_engine" ]; then
        echo "error: the $stream stream ends with $through_c through the C interface, $from_engine in the engine" >&2
        exit 1
    fi
    echo "$stream stream: the C interface matches the engine ($through_c)"
done
