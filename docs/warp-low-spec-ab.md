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
