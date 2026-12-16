#!/bin/bash
# Builds the web page of Chefs into docs/, which GitHub Pages serves.
#
# Needs FerroUI 0.6.0's browser toolchain (its scripts/browser/setup.sh: Emscripten 6.0.10,
# Rust 1.99.0 with wasm32-unknown-emscripten, wasm-bindgen 0.2.129) and a checkout of FerroUI
# at the tag v0.6.0, whose scripts/build-browser.sh assembles the site:
#
#   FERROUI=/path/to/FerroUI-v0.6.0 scripts/build-site.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
: "${FERROUI:?set FERROUI to a checkout of FerroUI at v0.6.0}"
export FERROUI_BROWSER_WORKSPACE="$ROOT" RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-1.99.0}"
bash "$FERROUI/scripts/build-browser.sh" chefs-browser
SITE="$ROOT/target/browser/chefs-browser"
# docs/ also holds the README's screenshots: the site's files are copied over, nothing removed.
mkdir -p "$ROOT/docs"
# The source maps are for debugging the framework's scripts; the page does not load them.
(cd "$SITE" && find . -type f ! -name '*.map' -exec cp --parents {} "$ROOT/docs/" \;)
touch "$ROOT/docs/.nojekyll"
du -sh "$ROOT/docs"
