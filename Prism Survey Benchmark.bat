@echo off
rem Runs detection over the benchmark folders, compares the results with the answer keys made in benchmark mode, and
rem writes a plain report to Documents\Prism Survey Benchmark (one line per article, then the totals against the
rem version 1 targets). The articles never leave this computer.
rem
rem The folders are dropped on this file (or given after its name), or listed one to a line in
rem local-check\benchmark-folders.txt, which is never committed. No quotation marks are needed in that list.
setlocal DisableDelayedExpansion
cd /d "%~dp0"

set "LIST=local-check\benchmark-folders.txt"
set "FOLDERS="
:given
if "%~1"=="" goto listed
set FOLDERS=%FOLDERS% "%~1"
shift
goto given

:listed
if defined FOLDERS goto ready
if not exist "%LIST%" goto usage
for /f "usebackq delims=" %%F in ("%LIST%") do call :add "%%F"
if defined FOLDERS goto ready

:usage
echo No benchmark folders were given. Drop the folders of articles on this file, or write them in
echo %LIST%, one folder to a line, for example:
echo.
echo   D:\Some folder
echo   D:\Another folder
echo.
pause
exit /b 1

:add
set FOLDERS=%FOLDERS% "%~1"
exit /b 0

:ready
echo Building Prism Survey's command-line tool (the first time takes a few minutes)...
cargo build --release -q -p prismsurvey-cli
if errorlevel 1 (
  echo The build failed. Rust is needed: https://rustup.rs
  pause
  exit /b 1
)
echo Running the benchmark. Scanned articles are read by text recognition, which takes a while.
target\release\prismsurvey.exe benchmark %FOLDERS%
if errorlevel 1 (
  pause
  exit /b 1
)
start "" "%USERPROFILE%\Documents\Prism Survey Benchmark"
pause
