#!/usr/bin/env bash
# flash.sh — build and flash a Pico 2W binary
# Usage: ./scripts/flash.sh <bin_name>

set -euo pipefail

BIN="${1:-blinky}"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

# Find project root
PROJECT_DIR="$SCRIPT_DIR"
while [ "$PROJECT_DIR" != "/" ]; do
    if [ -f "$PROJECT_DIR/Cargo.toml" ]; then
        break
    fi
    PROJECT_DIR="$(dirname "$PROJECT_DIR")"
done

if [ ! -f "$PROJECT_DIR/Cargo.toml" ]; then
    echo "ERROR: Could not find Cargo.toml" >&2
    exit 1
fi

echo "==> Building $BIN..."
cd "$PROJECT_DIR"
cargo build --release --bin "$BIN"

ELF="target/thumbv8m.main-none-eabihf/release/$BIN"

echo "==> Flashing to Pico (hold BOOTSEL, reconnect if needed)..."
if picotool load "$ELF" -t elf 2>/dev/null; then
    echo "==> Done!"
else
    echo "==> Need permissions. Trying with sudo..."
    sudo picotool load "$ELF" -t elf
    echo "==> Done!"
fi
