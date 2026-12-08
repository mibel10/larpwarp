# An opt-in Windows WARP profile, with child-process settings only.
# Use the complete patched LARP package; the probe-only folder cannot run a title.
param(
    [Parameter(Mandatory=$true)][string]$LarpExe,
    [Parameter(Mandatory=$true)][string]$JogoExe
)
$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path -LiteralPath $LarpExe).Path
$game = (Resolve-Path -LiteralPath $JogoExe).Path
if (-not (Test-Path -LiteralPath $exe -PathType Leaf) -or -not (Test-Path -LiteralPath $game -PathType Leaf)) {
    throw 'Informe os caminhos do larp.exe e do executavel do jogo.'
}
# Explicitly choose compatible lightweight settings for this launch, including
# clearing the two higher-priority custom-output variables.
$profile = @{
    LARP_WARP = '1'
    LARP_RESOLUTION = '720p'
    LARP_NATIVE_OUTPUT = $null
    LARP_NATIVE_SIZE = $null
    LARP_TEXTURE_DETAIL = '2'
    LARP_FRAME_GENERATION = 'off'
    LARP_FG_BACKEND = $null
    LARP_MFG_UNLOCKER = '0'
    LARP_UPSCALER = 'off'
    LARP_SKIP_INTRO = '1'
    LARP_D3D12_DEBUG = '0'
    LARP_D3D12_GBV = '0'
}
$old = @{}
try {
    foreach ($key in $profile.Keys) {
        $old[$key] = [Environment]::GetEnvironmentVariable($key, 'Process')
        [Environment]::SetEnvironmentVariable($key, $profile[$key], 'Process')
    }
    Write-Host 'WARP Leve: Series S, saida 720p, texturas mais leves e sem geracao de quadros.'
    # The supported game path, asset tree, and capabilities are still checked by larp itself.
    & $exe run $game --console series-s --execute
    $code = $LASTEXITCODE
} finally {
    foreach ($key in $old.Keys) {
        [Environment]::SetEnvironmentVariable($key, $old[$key], 'Process')
    }
}
exit $code
