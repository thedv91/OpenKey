#!/bin/bash
# Builds the typing engine (the Rust crate in Sources/OpenKey/engine) as a static library for the
# Xcode build that runs this script: one slice for each architecture in ARCHS, joined into
# $BUILT_PRODUCTS_DIR/libopenkey_engine.a. Always optimised, because a debug build of the engine
# slows every key down.
set -euo pipefail

# Xcode runs scripts without the shell profile where rustup puts cargo on the PATH.
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v cargo > /dev/null; then
    echo "error: cargo not found. Install Rust (https://rustup.rs), then run:" \
        "rustup target add aarch64-apple-darwin x86_64-apple-darwin" >&2
    exit 1
fi

cd "$(dirname "$0")/../Sources/OpenKey/engine"

# Next to Xcode's other intermediate files, so the source tree stays clean.
target_dir="$DERIVED_FILE_DIR/engine"
slices=()
for arch in $ARCHS; do
    case "$arch" in
        arm64) triple=aarch64-apple-darwin ;;
        x86_64) triple=x86_64-apple-darwin ;;
        *)
            echo "error: no Rust target for the architecture $arch" >&2
            exit 1
            ;;
    esac
    cargo build --release --locked --lib --target "$triple" --target-dir "$target_dir"
    slices+=("$target_dir/$triple/release/libopenkey_engine.a")
done

# Xcode links the app again whenever the library file changes, so an engine that did not change
# keeps the file it has.
library="$BUILT_PRODUCTS_DIR/libopenkey_engine.a"
lipo -create "${slices[@]}" -output "$target_dir/libopenkey_engine.a"
if ! cmp -s "$target_dir/libopenkey_engine.a" "$library"; then
    cp "$target_dir/libopenkey_engine.a" "$library"
fi
