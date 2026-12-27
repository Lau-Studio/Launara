@echo off
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install-launara.ps1" -DesktopShortcut
if errorlevel 1 (
    echo.
    echo Instalasi gagal. Pastikan Launara tidak sedang berjalan.
    pause
    exit /b 1
)
echo.
pause
