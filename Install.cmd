@echo off
rem One-click install: double-click this, or drag your game folder onto it.
rem   Install.cmd "F:\Games\YourGameFolder"   (then, optionally, install.ps1's switches: -NoLaunch...)
setlocal
set "GAME=%~1"
if not defined GAME set /p "GAME=Game folder (the one with game_scarlett_master.exe): "
if not defined GAME goto ask
rem A typed folder may come with quotes or a final backslash: one pair of quotes is put back
rem below, and a final backslash would escape it.
set "GAME=%GAME:"=%"
if "%GAME:~-1%"=="\" set "GAME=%GAME:~0,-1%"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\install.ps1" "%GAME%" %2 %3 %4 %5
goto done
:ask
rem No folder: install.ps1 asks for it (or takes the one already imported).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\install.ps1"
:done
echo.
pause
