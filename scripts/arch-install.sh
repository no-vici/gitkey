#!/usr/bin/env bash
set -euo pipefail

echo "Building gitkey (release)..."
cargo build --release

echo "Installing gitkey to ~/.local/bin/gitkey..."
install -Dm755 target/release/gitkey "${HOME}/.local/bin/gitkey"

echo "Done! Make sure ~/.local/bin is in your PATH."
