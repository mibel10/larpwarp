# Use the full compiled LARP package. Without arguments, opens an interactive menu.
[CmdletBinding()]
param(
    [string]$LarpExe,
    [string]$JogoExe,
    [ValidateSet('360p','540p','720p')][string]$Resolucao,
    [ValidateSet('Leve','Completo','Personalizado')][string]$Perfil,
    [ValidateSet('Geometria','Texturas','Sombras','Efeitos','Agua')][string[]]$Ajustes = @(),
    [switch]$RtMin,
    [switch]$UltraLeve,
    [switch]$FilasSimples,
    [switch]$MostrarConfiguracao
)
$ErrorActionPreference = 'Stop'
function Read-Menu($Prompt, $Choices, $Default) {
    while ($true) {
        Write-Host ""
        Write-Host $Prompt
        for ($i = 0; $i -lt $Choices.Count; $i++) { Write-Host ("  {0}. {1}" -f ($i + 1), $Choices[$i]) }
        $raw = Read-Host "Escolha [$Default]"
        if ([string]::IsNullOrWhiteSpace($raw)) { $raw = [string]$Default }
        $index = 0
        if ([int]::TryParse($raw, [ref]$index) -and $index -ge 1 -and $index -le $Choices.Count) {
            return $Choices[$index - 1]
        }
        Write-Host 'Opcao invalida.'
    }
}

$interactive = -not $LarpExe -and -not $JogoExe -and -not $MostrarConfiguracao
$names = @('Geometria','Texturas','Sombras','Efeitos','Agua')
$groups = @{ Geometria='geometry'; Texturas='textures'; Sombras='shadows'; Efeitos='effects'; Agua='water' }
if (-not $Resolucao) {
    $Resolucao = if ($interactive) { Read-Menu 'Saida (720p recomendado; 540p e 360p experimentais):' @('360p','540p','720p') 3 } else { '720p' }
}
if (-not $Perfil) {
    $Perfil = if ($interactive) { Read-Menu 'Perfil grafico:' @('Leve','Completo','Personalizado') 2 } else { 'Leve' }
}
if ($PSBoundParameters.ContainsKey('Ajustes') -and $Perfil -ne 'Personalizado') {
    throw '-Ajustes so pode ser usado com -Perfil Personalizado.'
}
if ($interactive -and $Perfil -eq 'Personalizado' -and -not $PSBoundParameters.ContainsKey('Ajustes')) {
    $Ajustes = @(foreach ($name in $names) {
        if ((Read-Menu "Reduzir ${name}?" @('Sim','Nao') 1) -eq 'Sim') { $name }
    })
}
if ($Perfil -eq 'Completo') { $Ajustes = $names }
$selectedGroups = @($Ajustes | ForEach-Object { $groups[$_] })
if ($RtMin) { $selectedGroups += 'rt-min' }
if ($UltraLeve) { $selectedGroups += 'ultra-low-post' }
if ($FilasSimples) { $selectedGroups += 'single-queue' }
$groupValue = ($selectedGroups | Select-Object -Unique) -join ','
# Child-process settings only. The stock WARP and D3D12 capability checks stay active.
$profile = @{
    LARP_WARP = '1'
    LARP_ALLOW_NO_RT = $null
    LARP_RESOLUTION = $Resolucao
    LARP_NATIVE_OUTPUT = $null
    LARP_NATIVE_SIZE = $null
    LARP_EXPERIMENTAL_VIRTUAL_HUD = $null
    LARP_TEXTURE_DETAIL = '2'
    LARP_FRAME_GENERATION = 'off'
    LARP_FG_BACKEND = $null
    LARP_MFG_UNLOCKER = '0'
    LARP_UPSCALER = 'off'
    LARP_SKIP_INTRO = '1'
    LARP_D3D12_DEBUG = '0'
    LARP_D3D12_GBV = '0'
    LARP_LEGACY_GRAPHICS = $groupValue
}
if ($Ajustes -contains 'Texturas') {
    $profile.LARP_KEPT_MIPS_MB = '32'
    $profile.LARP_KEEP_GRAPHICS_PIPELINES = '0'
}
if ($MostrarConfiguracao) {
    # Show the resolved launch config without touching files or running anything.
    [pscustomobject]@{ Console = 'series-s'; Ambiente = $profile } | ConvertTo-Json -Depth 3
    return
}

function Resolve-Exe($Candidate, $Prompt) {
    while ($true) {
        if (-not $Candidate) { $Candidate = Read-Host $Prompt }
        $Candidate = $Candidate.Trim().Trim('"')
        if ($Candidate -and (Test-Path -LiteralPath $Candidate -PathType Leaf) -and
            [IO.Path]::GetExtension($Candidate) -ieq '.exe') {
            return (Resolve-Path -LiteralPath $Candidate).ProviderPath
        }
        if (-not $interactive) { throw "Executavel nao encontrado: $Candidate" }
        if (-not $Candidate) { throw 'Operacao cancelada.' }
        Write-Host 'Arquivo .exe nao encontrado.'
        $Candidate = $null
    }
}
if (-not $LarpExe) {
    foreach ($root in @($PSScriptRoot, (Split-Path -Parent $PSScriptRoot))) {
        $candidate = Join-Path $root 'larp.exe'
        if (Test-Path -LiteralPath $candidate -PathType Leaf) { $LarpExe = $candidate; break }
    }
}
$exe = Resolve-Exe $LarpExe 'Caminho do larp.exe (arraste o arquivo para ca ou cole o caminho)'
$game = Resolve-Exe $JogoExe 'Caminho do executavel do jogo (arraste o arquivo ou cole o caminho)'

$old = @{}
try {
    foreach ($key in $profile.Keys) {
        $old[$key] = [Environment]::GetEnvironmentVariable($key, 'Process')
        # Remove empty values on both Windows PowerShell 5.1 and newer versions.
        $value = if ([string]::IsNullOrEmpty($profile[$key])) { $null } else { [string]$profile[$key] }
        [Environment]::SetEnvironmentVariable($key, $value, 'Process')
    }
    Write-Host "WARP / Series S / ${Resolucao} de saida / ${Perfil}"
    if ($Ajustes.Count) { Write-Host ("Ajustes experimentais: " + ($Ajustes -join ', ')) }
    & $exe run $game --console series-s --execute
    $code = $LASTEXITCODE
} finally {
    foreach ($key in $old.Keys) {
        [Environment]::SetEnvironmentVariable($key, $old[$key], 'Process')
    }
}
exit $code
