#!/bin/sh
# Writes the game's art out as Spine 2D files and sprite sheets.
# Everything lands in the "spine" folder next to this file.
# The player sprite sheets also go to assets/player_sheets, which the game
# builds in (rebuild the game afterwards to see changes there).
set -e
cd "$(dirname "$0")"
cargo test -p galebound --release export_spine -- --ignored --nocapture
cargo test -p galebound --release export_sheets -- --ignored --nocapture
cargo test -p galebound --release export_player_sheets -- --ignored --nocapture
# check the sheets, their JSON, and that they match the renderer
cargo test -p galebound --release player_sheets
cargo test -p galebound --release sheets_match_the_renderer -- --ignored
echo
echo 'Done. Open the "spine" folder and read README.txt.'
echo 'Player sheets: assets/player_sheets (previews in assets/player_sheets/previews).'
