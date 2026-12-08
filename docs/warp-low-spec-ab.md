# WARP: comparar os cortes gráficos em um PC de 4 GB

Mantenha **720p de saída**, HUD padrão e a opção experimental de cena a 50%
desligada. Saída 360p/540p é um caminho de vídeo separado. Não misture uma
mudança de resolução com este teste.

1. Faça a primeira inicialização com os três novos controles desligados.
   Se ainda estiver na tela branca ou compilando pipelines, guarde o log e
   meça o tempo até o primeiro quadro interativo separadamente. Isso não
   é uma medição de FPS em gameplay.
2. Se chegar ao mundo 3D, use o mesmo save, posição e câmera, com 60 s
   de captura após estabilizar. Faça dois pares, A/B e B/A, com cache
   em estado equivalente e os mesmos ajustes de RAM, WARP e Windows.
   Anote também quando a compilação continua em segundo plano.
3. Compare um controle por vez: **Sombras RT no mínimo** (`rt-min`),
   **Efeitos ultra-leves** (`ultra-low-post`) ou **Desligar filas extras**
   (`single-queue`). No script PowerShell, os equivalentes são `-RtMin`,
   `-UltraLeve` e `-FilasSimples`. Some os controles somente depois de
   conseguir resultados repetíveis com cada um.
4. Para frames, capture o processo do LARP com PresentMon e conserve o CSV
   original. Compare mediana dos intervalos entre frames
   (FPS equivalente = 1000 / mediana em ms), p95/p99 em ms e maior pausa.
   [analyze.py](../tools/measure/ANALYZE.md) pode ler a captura quando
   acompanhada do JSON de medição no formato documentado. O
   [frame_report.py](../tools/frame-report/README.md) resume eventos do log
   em uma janela, não substitui a captura dos frames exibidos.
5. Registre pico de Working Set e de Private Bytes do LARP e total de
   memória comprometida do sistema. Compare, em separado, tempo ativo do
   disco e leituras/escritas durante os mesmos 60 s. Carga de disco total
   inclui outros processos; Private Bytes não mede bytes gravados no
   pagefile.
6. Marque cada interrupção como **falha** ou **inconclusiva**, e confira
   também sombras, água, HUD e estabilidade. Mantenha as opções
   desmarcadas até que haja ganho repetível sem regressão relevante.

DXR e as verificações reais de capacidades continuam obrigatórios. Sombras
RT no mínimo não elimina BVHs, aceleração de raios ou o pool de posições.
Não há shaders simulados nem escala interna abaixo de 50% neste lote.

## Diagnóstico de shaders (não usar para medir FPS normal)

Use `Diagnosticar-WARP.cmd` ao lado de `larp-diagnostico.exe` para gravar
a saída em `larp-warp-captura.log`. Na build com `--features diagnostics`,
também dá para rodar uma captura curta na cena manualmente com
`LARP_GPU_TIMING=1`, `LARP_D3D12_DRED=1` e
`LARP_LOG=info,larp_gpu::host=debug`. Exporte as linhas do stderr. Esse
modo espera cada lista de comandos separadamente; os tempos só servem
para encontrar candidatos a investigar, não para comparar FPS com a build
normal. O log só emite as seis operações mais lentas de listas que
ultrapassaram 50 ms e o texto pode truncar hashes. A ferramenta não atribui
o tempo de um draw separadamente a cada shader, nem completa hashes ausentes.

```powershell
py -3 tools/warp-profile/warp_profile.py --shaders shaders/replace --log captura.txt --top 20
```

O levantamento estático percorre também os includes, incluindo caminhos
condicionais. Na base deste teste apareceram 64 de 86 fontes de
substituição com dependências textuais de RT. Isso não conta shaders
traduzidos em tempo de execução e não garante que todos os 64 rodem na
cena capturada. Separe, por passe realmente usado, os recursos que ele
escreve e o que consome essas saídas antes de testar qualquer fallback.

## Teste de HD e memória

Com um cache já aquecido, compare **Usar cache de pipelines sem gravar**
ligado e desligado, mantendo os outros ajustes iguais. Esse controle
mantém leituras de PSO e histórico, e apenas corta as gravações do cache
de pipelines/histórico para a execução normal; outros acessos a disco
continuam existindo. Não use para aquecer cache: quando faltar um PSO, o
jogo ainda compila e o resultado desse PSO não fica salvo. **Preparar
shaders** sempre pode escrever. Compare também uma sessão com e outra
sem **RAM adaptativa**. No perfil adaptativo até 4 GiB, a contenção começa
em 512 MiB livres e só recua a partir de 768 MiB.

O tamanho configurado do pool de posições DXR é um teto, não uma medida
de RAM física: onde a reserva esparsa funciona, partes são mapeadas sob
demanda. Onde falha, o buffer é alocado inteiro. Reduzir esse teto sem
contabilizar a carga máxima da cena pode fazer faltar espaço para a BVH.
