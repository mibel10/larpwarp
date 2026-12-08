# Optional Windows WARP probe

WARP is CPU rendering, not acceleration on an Intel GPU. This experimental
option does not change the default hardware path. It is not a gameplay or FPS
claim. Nothing changes System32 or the installed GPU driver.

1. Build the patched LARP the same way as the original Windows x64 MSVC build
   (including the original shader compiler and C++ requirements).
2. From PowerShell in the source checkout, put that executable and the official
   pinned redistributables in a **new** test folder:
   `.\tools\prepare-warp.ps1 -LarpExe "C:\path\to\your\built\larp.exe"`
3. In that folder: `$env:LARP_WARP='1'; .\larp.exe warp-info`

The probe uses the same device selection and capability checks as the game path,
but does not start the game, create a window or submit a frame. It verifies the
software adapter and the DLL paths actually loaded, queries the shader model,
and verifies D3D12 enhanced barriers, Device10, CommandList7, barycentrics,
mesh shaders and the DXR tier. A failed capability query is not a pass. Normal
WARP startup preloads the selected DLL before mods and reports failure before
title code runs. NVIDIA Streamline frame generation is not supported in WARP mode.
Success prints `warp_probe=passed title_executed=false`.
For system WARP, use `$env:LARP_WARP='system'`; add `$env:LARP_AGILITY='0'` to also
use the system D3D12 runtime. Don't expect an old runtime to pass the checks.
Clear `LARP_WARP` to go back to automatic hardware selection.

Packages: [WARP 1.0.23](https://www.nuget.org/packages/Microsoft.Direct3D.WARP/1.0.23)
and [Agility 1.621.0](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.621.0).
