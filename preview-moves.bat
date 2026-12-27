@echo off
setlocal
title Galebound moves preview
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Install it from https://rustup.rs and run this again.
  pause
  exit /b 1
)

echo Drawing every move of every class ...
echo (the first run takes a minute or two)
echo.
cargo test --release -p galebound moves_preview -- --ignored
if errorlevel 1 (
  echo.
  echo Couldn't draw the moves. Copy the red "error" lines and send them to Claude.
  pause
  exit /b 1
)
cargo test --release -p galebound effects_preview -- --ignored
if errorlevel 1 (
  echo.
  echo Couldn't draw the effects. Copy the red "error" lines and send them to Claude.
  pause
  exit /b 1
)
start "" "moves_preview"
start "" "effects_preview.png"
