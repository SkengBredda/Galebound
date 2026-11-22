@echo off
REM Writes the game's art out as Spine 2D files and sprite sheets.
REM Everything lands in the "spine" folder next to this file.
REM To change the colours, set GB_SKIN / GB_HAIR_COLOR / GB_TOP_DYE /
REM GB_BOTTOM_DYE first, and GB_SPINE_OUT to write somewhere else.
cargo test -p galebound --release export_spine -- --ignored --nocapture
cargo test -p galebound --release export_sheets -- --ignored --nocapture
echo.
echo Done. Open the "spine" folder and read README.txt.
pause
