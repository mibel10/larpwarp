# Checkpoint raster para WARP no Windows

O modo experimental `LARP_WARP_RASTER=1` usa as variantes em
`shader-replace/warp-shadow-miss` quando o WARP nativo está selecionado.
Para prepará-las em um pacote local da mesma revisão, execute
`python tools/warp-profile/build-shadow-miss.py --dxc <dxc> --output <shader-replace>`.
Abra o launcher no ambiente com essa variável configurada e use a resolução e
o HUD habituais. Se faltar uma variante ou um shader exigir RT, o processo para
com erro. O log do shader recusado inclui hash e estágio.

| Passe | Contrato mantido pelas variantes compiladas |
| --- | --- |
| `07c93bfb77fecebb` | Escritas do buffer empacotado e da textura do piloto original |
| `f607780aa8e502d0` | Sombra do cache de irradiância, com os testes perto/longe seguindo o ramo sem oclusor e a escrita tipada existente |
| `5f13c9550dc4ab39` | Sombra de irradiância próxima, com 0,5 no destino do probe quando não há oclusor |
| `32ed072b9f845048` | Sombra do laser, com o maior float finito (0x7F7FFFFF) escrito como distância sem colisão |

A auditoria usa DXC para conferir as operações de saída e inspeciona o PSV0 e
o SFI0 nas oito variantes. O perfil separa as identidades das traduções e dos
PSOs persistentes do WARP empacotado. Os três sites traduzidos dos passes de
irradiância e laser mantêm o contrato de miss, incluindo o registrador com
o limite de distância que entra no site de laser.

Na árvore de binários de substituição do piloto, 64 de 86 DXIL em cada tamanho
de heap declaram simultaneamente Raytracing Tier 1.1 em SFI0 e um recurso de
estrutura em PSV0. Os quatro passes acima têm variantes tratadas separadamente.
Esse inventário cobre o pacote de substituições. O conjunto de shaders usados
por uma sessão depende das cenas e inclui traduções sem substituição.

O passe misto `0873f80dd84a3c5c` ainda precisa de um produtor raster. Ao forçar
as três consultas a errar, o compilador elimina todos os stores, pois os ramos
que escrevem o buffer empacotado dependem do resultado das consultas. O
checkpoint recusa esse passe. A [auditoria do passe misto](warp-raster-mixed-shadow.md)
detalha a palavra empacotada, os resultados dos dois heaps e a captura necessária. Os quatro programas com corpos de candidatos
em `emit/sites/table.rs` também permanecem sem substituição verificada.
Eles incluem saída de visibilidade e dados de hits usados por passes posteriores.

A construção, cópia, atualização, reidratação, decodificação e o pool de
posições continuam disponíveis para os consumidores remanescentes. O estágio
seguinte é validar o produtor e os consumidores do buffer misto, depois
registrar em cenas 3D quais hashes e caminhos de BVH ou DispatchRays ainda
são usados. A condição final exige duas cenas em WARP nativo com saídas válidas
e contadores de consultas, dispatches e operações de estrutura zerados, junto
com prova de que o pool de posições não foi criado.
