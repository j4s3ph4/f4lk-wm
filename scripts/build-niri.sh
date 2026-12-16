#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
EXPECTED_NIRI_COMMIT=8ed0da44d974c32c6877d2f4630c314da0717ecb

if ! command -v git >/dev/null 2>&1; then
    echo "error: git is required" >&2
    exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "error: Rust/Cargo is required (see https://rustup.rs)" >&2
    exit 1
fi

git -C "$ROOT" submodule update --init --recursive vendor/niri

ACTUAL_NIRI_COMMIT=$(git -C "$ROOT/vendor/niri" rev-parse HEAD)
if [ "$ACTUAL_NIRI_COMMIT" != "$EXPECTED_NIRI_COMMIT" ]; then
    echo "error: unexpected Niri revision" >&2
    echo "expected: $EXPECTED_NIRI_COMMIT" >&2
    echo "actual:   $ACTUAL_NIRI_COMMIT" >&2
    exit 1
fi

cargo build --release --manifest-path "$ROOT/vendor/niri/Cargo.toml"

echo "Niri v26.04 build completed."
echo "Binary: $ROOT/vendor/niri/target/release/niri"
