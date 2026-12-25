@echo off
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0demo.ps1" -Start %*
if not "%ERRORLEVEL%"=="0" (
    pause
    exit /b %ERRORLEVEL%
)
timeout /t 4 >nul
exit /b 0
