@echo off
rem Checks a table of measures (.xlsx or .csv) against the measure library's rules and writes a report: how many
rem measures each group and filter has, what could not be read, and what to fix. When nothing needs fixing it also writes catalogue.json.
rem Double-click it and choose the file, or drop the file on it. Nothing is changed in your file.
rem Results go to Documents\Prism Survey Measures Check, replacing the last ones.
setlocal
cd /d "%~dp0"

set "FILE=%~1"
if defined FILE goto build
echo Choose the table of measures...
for /f "usebackq delims=" %%F in (`powershell -NoProfile -STA -Command "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Title = 'Choose a table of measures'; $d.Filter = 'Tables of measures (*.xlsx;*.csv)|*.xlsx;*.csv'; if ($d.ShowDialog() -eq 'OK') { $d.FileName }"`) do set "FILE=%%F"
if not defined FILE (
  echo No file was chosen.
  pause
  exit /b 1
)

:build
echo.
echo Building Prism Survey's command-line tool (the first time takes a few minutes)...
cargo build --release -q -p prismsurvey-cli
if errorlevel 1 (
  echo The build failed. Rust is needed: https://rustup.rs
  pause
  exit /b 1
)

set "OUT=%USERPROFILE%\Documents\Prism Survey Measures Check"
if exist "%OUT%\catalogue.json" del "%OUT%\catalogue.json"
echo.
target\release\prismsurvey.exe catalogue "%FILE%" --out "%OUT%"
echo.
if exist "%OUT%\Measures check report.txt" start "" "%OUT%\Measures check report.txt"
pause
