# Stages a new diagnostic directory; never overwrites an installed release.
param(
    [Parameter(Mandatory=$true)][string]$LarpExe,
    [string]$Destination = 'larp-warp-probe'
)
$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path -LiteralPath $LarpExe).Path
if (Test-Path -LiteralPath $Destination) { throw "Choose a new destination directory: $Destination" }
$dest = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Destination)
$packages = @(
    @{ Name='microsoft.direct3d.warp'; Version='1.0.23'; Folder='WARP'; Files=@('d3d10warp.dll');
       SHA='700769c2beeea43561f0a0e4337532fbd712be37db8a005ab72f17823f34f3f5' },
    @{ Name='microsoft.direct3d.d3d12'; Version='1.621.0'; Folder='D3D12'; Files=@('D3D12Core.dll','d3d12SDKLayers.dll');
       SHA='560fb6b1904812529fb505a71840674ec1f34bbe48fba47729170370cdaf0141' }
)
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("larp-warp-" + [Guid]::NewGuid())
$stage = Join-Path $tmp 'stage'
New-Item -ItemType Directory -Path $stage | Out-Null
try {
    foreach ($p in $packages) {
        $zip = Join-Path $tmp "$($p.Name).zip"
        $out = Join-Path $tmp $p.Name
        $uri = "https://api.nuget.org/v3-flatcontainer/$($p.Name)/$($p.Version)/$($p.Name).$($p.Version).nupkg"
        Invoke-WebRequest -UseBasicParsing -Uri $uri -OutFile $zip
        if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $p.SHA) {
            throw "Unexpected SHA-256 for $($p.Name) $($p.Version)"
        }
        Expand-Archive -LiteralPath $zip -DestinationPath $out
        $bin = Join-Path $stage $p.Folder
        $legal = Join-Path $stage "licenses/$($p.Folder)"
        New-Item -ItemType Directory -Path $bin,$legal | Out-Null
        foreach ($dll in $p.Files) {
            Copy-Item -LiteralPath (Join-Path $out "build/native/bin/x64/$dll") -Destination $bin
        }
        Copy-Item -LiteralPath (Join-Path $out 'LICENSE.txt'),(Join-Path $out 'distributable files.txt') -Destination $legal
    }
    Copy-Item -LiteralPath $exe -Destination (Join-Path $stage 'larp.exe')
    if (Test-Path -LiteralPath $dest) { throw "Destination was created while staging: $dest" }
    Copy-Item -LiteralPath $stage -Destination $dest -Recurse
    Write-Host "Ready: $dest. In PowerShell set `$env:LARP_WARP='1' and run .\larp.exe warp-info from that directory."
} finally {
    Remove-Item -LiteralPath $tmp -Recurse -Force
}
