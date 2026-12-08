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

## Perfil leve para WARP e pouca RAM

Com WARP ativo, a até 4 GiB o LARP usa por padrão um worker de compilação,
um de descompressão e até 16 MiB de staging concorrente. De 5 a 8 GiB os
dois grupos têm até dois workers e até 32 MiB de staging. Sem WARP ou acima
de 8 GiB, mantêm-se os padrões originais. Ajustes explícitos
`LARP_PRELOAD_THREADS`, `LARP_DSTORAGE_WORKERS` e `LARP_DSTORAGE_STAGING_MB`
continuam valendo. Uma leitura individual maior que o limite pode rodar
sozinha, como antes; o limite de staging não é um limite de RAM do jogo.
A primeira compilação pode demorar mais em troca de menor pressão na memória.

Depois de o probe passar, use o pacote completo do LARP com o executável
compilado e os recursos do jogo que você já tem localmente:

```powershell
.\tools\Iniciar-WARP-Leve.ps1 -LarpExe "C:\Larp\bin\larp.exe" -JogoExe "C:\Jogo\game_scarlett_master.exe"
```

O script seleciona Series S, saída 720p, dois níveis a menos nas texturas
transmitidas e desliga a geração de quadros. Não promete resolução interna
de 720p, aumento de FPS nem funcionamento do jogo. O modo normal não muda.

### 360p e ajustes abaixo do mínimo

Com o pacote completo do LARP WARP recompilado, mantenha
`Iniciar-WARP-Leve.cmd` e `Iniciar-WARP-Leve.ps1` juntos e abra o `.cmd`
no Windows. Escolha **360p (640×360)**, **540p (960×540)** ou **720p
(1280×720)** e informe o caminho dos executáveis quando solicitado.
360p/540p são modos experimentais nativos de saída para **1.0.2.1**:
ajustam a lista de modos do jogo, a saída do renderer e a apresentação,
não só o tamanho da janela. A resolução interna pode ser menor de acordo
com a escala 3D do jogo. A UI continua usando o layout legado para não
alterar sua composição.

- **Leve:** mantém os ajustes de memória do WARP, texturas até dois níveis
  abaixo e sem geração de quadros.
- **Completo:** acrescenta os cinco grupos experimentais.
- **Personalizado:** libera os cinco grupos separadamente: geometria e
  vegetação, texturas e streaming, sombras, efeitos, água e reflexos.

Os grupos usam opções já existentes, como alcance de detalhes de 25%,
sombras de partículas desligadas e reflexos da água em 256×128. Os efeitos sobre o
desempenho e o uso de memória variam. O perfil não altera
`settings.ini`, não diminui o requisito de DXR e não garante gameplay
ou ganho de FPS.

Para testar a configuração sem abrir o jogo:

```powershell
.\tools\Iniciar-WARP-Leve.ps1 -Resolucao 360p -Perfil Personalizado -Ajustes Geometria,Texturas -MostrarConfiguracao
```

### Aplicativo único (Windows x64)

Extraia o pacote completo e abra **LARP-WARP-Launcher.exe**, ao lado de
`larp.exe`, `WARP/`, `D3D12/` e `shader-replace/`. Não é preciso abrir
nenhum `.cmd` ou `.ps1`, nem instalar Rust. Selecione o executável do
jogo e use **Jogar**, **Preparar shaders** ou **Verificar WARP**. O último
só verifica as capacidades do dispositivo. A preparação recompila pipelines
conhecidos de partidas anteriores no mesmo perfil; não cria histórico do nada.

| Ajuste | O que realmente muda |
| --- | --- |
| Cena 3D em ~180p | Com saída em 640×360, pede escala de 50% pelo modo SDR verificado e pelo ajuste interno. A saída e o HUD continuam separados. Só está disponível para 360p, com WARP do pacote e upscaler externo desativado. |
| RAM adaptativa | Verifica memória física e margem de commit no Windows. Entra em contenção a 384 MiB e recupera a 640 MiB. Suspende a retenção de mips descartáveis e baixa o limite de staging concorrente para até 4 MiB; leitores grandes ainda podem rodar sozinhos. |
| Sombras extras no mínimo | Usa as opções existentes de sombras de tela, superfícies translúcidas e mapas de altura. Não altera resolução física ou frequência dos mapas de sombra. |
| Neblina e efeitos leves | Reduz opções existentes de volumetria, lens flare e dispersão de luz na pele. Não remove passes arbitrariamente. |
| Geometria / água | Reduz a distância de detalhe e opções existentes de reflexos. Não há atualização intercalada de reflexos ou LOD por pass separado. |

Não há modo raster sem DXR validado. O launcher não aciona
`LARP_ALLOW_NO_RT`, não burla a verificação de capacidades e não faz
alterações no Windows. A compilação e o teste do launcher não demonstram
gameplay nem medem FPS.

### Atualização: HUD fixo e encerramento

**Interface leve 720p** troca apenas o plano de HUD e menus para 1280×720,
sem obrigar a cena ou a saída a mudar. A opção é experimental e requer a
build 1.0.2.1 verificada. Se o mapa, radar ou menus ficarem estranhos,
desmarque-a e reabra o jogo. Em saída 360p, o tamanho calculado do pool de
UI passa de 66 MiB para 10 MiB; isso não é uma medição da RAM total.

O botão **Parar** tenta fechar a janela normalmente. Se ela não responder,
o launcher pede autorização antes de forçar o fechamento. Salve o jogo
antes de forçar. O pacote Windows verifica na compilação que o motor não
tem dependência dinâmica das DLLs externas do runtime Visual C++.
