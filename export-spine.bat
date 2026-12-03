@echo off
REM Writes the game's art out as Spine 2D files and sprite sheets.
REM Everything lands in the "spine" folder next to this file.
REM The player sprite sheets also go to assets\player_sheets, which the
REM game builds in (rebuild the game afterwards to see changes there).
REM To change the colours, set GB_SKIN / GB_HAIR_COLOR / GB_TOP_DYE /
REM GB_BOTTOM_DYE first, and GB_SPINE_OUT to write somewhere else.
cd /d "%~dp0"
cargo test -p galebound --release export_spine -- --ignored --nocapture
cargo test -p galebound --release export_sheets -- --ignored --nocapture
echo.
echo Drawing the player sprite sheets ...
cargo test -p galebound --release export_player_sheets -- --ignored --nocapture
if errorlevel 1 (
  echo.
  echo The player sheets were written, but a check failed. The lines above say which frame.
)
echo.
echo Checking the sheets and their JSON ...
cargo test -p galebound --release player_sheets
cargo test -p galebound --release sheets_match_the_renderer -- --ignored
echo.
echo Done. Open the "spine" folder and read README.txt.
echo Player sheets: assets\player_sheets (previews in assets\player_sheets\previews).
pause
