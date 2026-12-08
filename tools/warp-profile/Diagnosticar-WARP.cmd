@echo off
setlocal DisableDelayedExpansion
cd /d "%~dp0" || exit /b 1
if not exist "%~dp0larp-diagnostico.exe" (
    echo Coloque este arquivo na pasta da build de diagnostico do LARP WARP.
    exit /b 2
)
set "game=%~1"
if not defined game set /p "game=Cole o caminho do executavel do jogo: "
set "game=%game:"=%"
if not defined game exit /b 2
if not exist "%game%" (
    echo Executavel nao encontrado.
    exit /b 2
)
if exist "%~dp0larp-warp-captura.log" (
    echo Renomeie larp-warp-captura.log antes de gravar outra captura.
    exit /b 2
)
set "LARP_WARP=1"
set "LARP_RESOLUTION=720p"
set "LARP_NATIVE_OUTPUT="
set "LARP_NATIVE_SIZE="
set "LARP_WARP_HUD_720=0"
set "LARP_EXPERIMENTAL_VIRTUAL_HUD="
set "LARP_ALLOW_NO_RT="
set "LARP_PRELOAD="
set "LARP_WARP_ADAPTIVE_RAM=1"
set "LARP_DSTORAGE_WORKERS=1"
set "LARP_PIPELINE_BLOBS=1"
set "LARP_LEGACY_GRAPHICS=geometry,textures,shadows,effects,water,shadow-extra,cheap-volumetrics"
set "LARP_UPSCALER=off"
set "LARP_FRAME_GENERATION=off"
set "LARP_GPU_TIMING=1"
set "LARP_D3D12_DRED=1"
set "LARP_LOG=info,larp_gpu::host=debug"
echo Capturando para larp-warp-captura.log. Esse modo altera o tempo dos frames.
"%~dp0larp-diagnostico.exe" run "%game%" --console series-s --execute > "%~dp0larp-warp-captura.log" 2>&1
set "result=%ERRORLEVEL%"
echo Captura encerrada. Codigo: %result%.
exit /b %result%
