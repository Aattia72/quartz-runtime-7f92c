@echo off
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0demo.ps1" -Start -Public %*
if not "%ERRORLEVEL%"=="0" (
    pause
    exit /b %ERRORLEVEL%
)
pause
exit /b 0
