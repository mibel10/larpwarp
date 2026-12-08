@echo off
setlocal
powershell.exe -NoLogo -NoProfile -ExecutionPolicy RemoteSigned -File "%~dp0Iniciar-WARP-Leve.ps1" %*
set "result=%errorlevel%"
if not "%result%"=="0" (
    echo.
    echo O launcher saiu com codigo %result%. Confira a mensagem acima.
    pause
)
exit /b %result%
