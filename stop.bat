@echo off
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0demo.ps1" -Stop %*
if not "%ERRORLEVEL%"=="0" (
    pause
    exit /b %ERRORLEVEL%
)
timeout /t 3 >nul
exit /b 0
