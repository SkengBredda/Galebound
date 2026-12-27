#!/usr/bin/env sh
# Draws every move of every class as film strips into the moves_preview
# folder, and every class's effects into effects_preview.png.
cd "$(dirname "$0")" || exit 1
cargo test --release -p galebound moves_preview -- --ignored || exit 1
cargo test --release -p galebound effects_preview -- --ignored || exit 1
echo "Wrote the moves_preview folder and effects_preview.png"
(xdg-open moves_preview >/dev/null 2>&1 &) || true
(xdg-open effects_preview.png >/dev/null 2>&1 &) || true
