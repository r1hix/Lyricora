#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
CORE_DIR="$SCRIPT_DIR"
BINDINGS_DIR="$ROOT_DIR/bindings"
GENERATED_DIR="$BINDINGS_DIR/generated"
HEADERS_DIR="$BINDINGS_DIR/headers"
SWIFT_DIR="$BINDINGS_DIR/swift"
UNIVERSAL_DIR="$BINDINGS_DIR/universal"
XCFRAMEWORK_DIR="$BINDINGS_DIR/LyricoraCoreFFI.xcframework"

if ! command -v cargo >/dev/null 2>&1; then
    echo "❌ Error: 'cargo' (Rust toolchain) is required to build lyricora-core." >&2
    echo "   Install Rust via rustup: https://rustup.rs" >&2
    exit 1
fi

if ! command -v rustup >/dev/null 2>&1; then
    echo "⚠️ Warning: 'rustup' not found; assuming aarch64-apple-darwin and x86_64-apple-darwin targets are already installed." >&2
else
    for target in aarch64-apple-darwin x86_64-apple-darwin; do
        if ! rustup target list --installed | grep -qx "$target"; then
            echo "❌ Error: Missing Rust target '$target'." >&2
            echo "   Install it with: rustup target add $target" >&2
            exit 1
        fi
    done
fi

echo "🦀 Building lyricora-core (aarch64-apple-darwin + x86_64-apple-darwin, release)..."
MACOSX_DEPLOYMENT_TARGET=14.0 cargo build \
    --manifest-path "$CORE_DIR/Cargo.toml" \
    --lib --release --target aarch64-apple-darwin
MACOSX_DEPLOYMENT_TARGET=14.0 cargo build \
    --manifest-path "$CORE_DIR/Cargo.toml" \
    --lib --release --target x86_64-apple-darwin

echo "🔗 Combining static libraries with lipo..."
rm -rf "$GENERATED_DIR" "$HEADERS_DIR" "$SWIFT_DIR" "$UNIVERSAL_DIR" "$XCFRAMEWORK_DIR" "$BINDINGS_DIR/preview"
mkdir -p "$GENERATED_DIR" "$HEADERS_DIR" "$SWIFT_DIR" "$UNIVERSAL_DIR"

lipo -create \
    "$CORE_DIR/target/aarch64-apple-darwin/release/liblyricora_core.a" \
    "$CORE_DIR/target/x86_64-apple-darwin/release/liblyricora_core.a" \
    -output "$UNIVERSAL_DIR/liblyricora_core.a"

echo "🧬 Generating UniFFI Swift bindings..."
(
    cd "$CORE_DIR"
    cargo run --quiet --features bindgen --bin uniffi-bindgen -- \
        generate \
        --library "target/aarch64-apple-darwin/release/liblyricora_core.a" \
        --language swift \
        --out-dir "$GENERATED_DIR"
)

cp "$GENERATED_DIR/lyricora_coreFFI.h" "$HEADERS_DIR/lyricora_coreFFI.h"
cp "$GENERATED_DIR/lyricora_coreFFI.modulemap" "$HEADERS_DIR/module.modulemap"
cp "$GENERATED_DIR/lyricora_core.swift" "$SWIFT_DIR/lyricora_core.swift"

echo "📦 Packaging LyricoraCoreFFI.xcframework..."
xcodebuild -create-xcframework \
    -library "$UNIVERSAL_DIR/liblyricora_core.a" \
    -headers "$HEADERS_DIR" \
    -output "$XCFRAMEWORK_DIR"

rm -rf "$GENERATED_DIR" "$HEADERS_DIR" "$UNIVERSAL_DIR"
echo "✅ Generated $XCFRAMEWORK_DIR and $SWIFT_DIR/lyricora_core.swift"
