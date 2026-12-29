#!/usr/bin/env bash
# Made with Open Code (AI) for the world
# ============================================================================
# Key Remapper Ultra for macOS - the ONE build command for a Mac.
# ============================================================================
# Builds the release binary and the .app bundle + ZIP. Run this on any
# Mac with Xcode Command Line Tools and Rust installed:
#
#   curl -sSf https://sh.rustup.rs | sh   # (once, if Rust is missing)
#   bash packaging/mac-build.sh
#
# The signed .dmg is the optional second step (packages/make-dmg.sh).
# Building on Linux is not possible (Apple SDK needed for linking) -
# the source was type checked with: cargo check --target
# aarch64-apple-darwin (part of the project's test suite).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT="$(cd "$HERE/.." && pwd)"

cd "$PROJECT"
cargo build --release --target aarch64-apple-darwin

BUILDER="/home/admin/Dokumente/OpenCode/OpenCodeDaten/Tools/macos-package-builder"
if [ ! -f "$BUILDER/buildall.py" ]; then
    # On the Mac the tool lives next to the project (copy it once).
    if [ -f "./macos-package-builder/buildall.py" ]; then
        BUILDER="./macos-package-builder"
    else
        echo "macos-package-builder not found - copy OpenCodeDaten/Tools/"
        echo "macos-package-builder next to this project first."
        exit 1
    fi
fi
python3 "$BUILDER/buildall.py" build "$PROJECT"

echo
echo "Done. Packages in: $PROJECT/packages/"
echo "First start: System Settings > Privacy & Security > Accessibility"
echo "-> allow \"Key Remapper Ultra\", then double click the .app."
