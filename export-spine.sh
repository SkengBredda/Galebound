#!/bin/sh
# Writes the game's art out as Spine 2D files and sprite sheets.
# Everything lands in the "spine" folder next to this file.
set -e
cargo test -p galebound --release export_spine -- --ignored --nocapture
cargo test -p galebound --release export_sheets -- --ignored --nocapture
echo
echo 'Done. Open the "spine" folder and read README.txt.'
