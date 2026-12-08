# Contrato do passe misto de sombras

No checkpoint raster, o hash `0873f80dd84a3c5c` continua sendo recusado.
A auditoria abaixo usa o HLSL de referência do repositório e o DXIL que o DXC
produz nos heaps de 1.000.000 e 2.097.152 descritores.

## Endereço e palavra escrita

O mesmo UAV tipado `RWBuffer<float4>` é lido e escrito no slot de tabela
`_80 + 0x100`. O shader carrega o descritor via `t252 space1` e a palavra
`_775` a partir de `_772`, um índice calculado como três vezes o índice de
registro, limitado a 134217727. Os dois pontos de escrita do HLSL afetam
essa mesma palavra e usam os quatro canais do store. O formato DXGI real
do descritor e os eventuais aliases precisam ser confirmados na captura.

| Bits | O que o código faz |
| --- | --- |
| 0–14 | Preserva os bits lidos. Para construir a origem do raio, interpreta essa parte como half sem o bit de sinal. |
| 15 | Coloca 1 quando encontra um oclusor elegível. Nas lanes que não escrevem, o valor anterior permanece. |
| 16–26 | Preserva os 11 bits lidos, mesmo passando por conversão exata para float e de volta. |
| 27–31 | Preserva os cinco bits lidos com a máscara `0xF8000000`. |

Nas duas saídas válidas, a expressão empacotada é equivalente a
`palavra_anterior | 0x00008000`. Os caminhos de store são mutuamente
exclusivos para uma lane. A consulta longe após uma falha da consulta
próxima pode disparar a escrita interna. A escrita final cobre o caminho
só-longe ou um acerto próximo elegível. Quando os testes anteriores
dispensam as consultas, quando o raio é inválido ou quando todas as
consultas elegíveis falham, a operação esperada é preservar o registro
existente. Isso inclui preservar os campos vizinhos de cada registro de
três palavras. O passe não inicializa os registros nem avança contadores
globais. O scratch local dos walks não é uma saída do passe.

O DXIL normal tem três pontos de consulta e dois pontos de
`bufferStore.f32` com máscara 15. A especialização que força as três
respostas a falhar elimina os dois stores. O DXC ainda mantém as
consultas nessa especialização. Removê-las também produz zero stores.
Nos três casos o DXIL não contém atômicas ou instruções de atualização
de contador. Reproduza com
`python tools/warp-profile/audit-mixed-shadow.py --dxc <dxc>`.
A ferramenta trabalha em uma pasta temporária.

## Produtores e consumidores

O próprio passe misto é um leitor e modificador comprovado do primeiro
dword. `RaytraceShadows_Shared` (`51ada146938b49a2`) carrega os mesmos
campos, usa índice de três palavras e grava bit 15 sob condição de acerto.
Isso comprova um contrato comum, mas os descritores são dinâmicos e o
código sozinho não prova se ambas as variantes tocam o mesmo recurso
em uma sessão. Os quatro shaders `DeferredGather` das variantes mixed
e shared, wave32 e wave64, são candidatos concretos a produtores. Eles
escrevem registros de três palavras com a mesma repartição na primeira
palavra e deixam bit 15 em zero. Ainda falta associar os recursos nos
eventos e identificar o primeiro consumidor posterior que testa bit 15.

Os predicados `_922` e `_1121` são calculados antes das consultas e
decidem quais lanes chegam a elas. A primeira consulta usa a estrutura
da tabela `+0x80` com máscara `0x80`. As duas outras usam a estrutura
`+0x20` com máscara `0x40` e rejeição de faces traseiras. O código
anterior à consulta fornece posição, direção, limites e seleção de
região. Ele ainda permite acertos e falhas diferentes sob os mesmos
predicados locais. A equivalência de uma alternativa raster exige um
sinal de visibilidade para essas duas classes de geometria, inclusive
oclusores fora da visão da câmera. Os dados offline não identificam
um recurso raster disponível ali que reproduza essa visibilidade.

## Captura autorizada para fechar o contrato

Use Windows nativo em um sistema que execute o título autorizado com
o caminho normal de RT, sem o perfil raster, com resolução e HUD
habituais. Uma GPU compatível com o caminho normal também serve para
investigar a cadeia de recursos. Use captura GPU do PIX com
`LARP_PIX=1` e `LARP_PIX_MARKERS=all`. Capture um frame 3D estável
com o passe `0873f80dd84a3c5c` e um segundo frame em que um oclusor
atravesse a sombra, se o mesmo passe for executado.

Para cada ocorrência, registre a ordem de eventos e PSOs, o shader e
as dimensões do dispatch. Resolva a entrada da tabela `_80 + 0x100`
ao ID real do recurso no PIX, incluindo formato, faixa, estado e
aliases. Pelo histórico do recurso, anote o último produtor antes
do passe e o primeiro leitor depois, inclusive cópias, transições
e barreiras UAV. Para lanes selecionadas, guarde os três dwords em
hex antes e depois, o bit 15 anterior e novo, `_922`, `_1121`,
`_1123`, e qual consulta acertou. Inclua amostras de acerto próximo,
acerto longe após falha próxima, caminho só-longe e falha de todas
as consultas. Capture também as entradas de visibilidade e as matrizes
da tabela `_80 + 0x120` para localizar uma fonte raster candidata.
Se faltar um caminho no primeiro par de frames, capture só o evento
adicional necessário. Mantenha a captura completa no sistema autorizado.
Para compartilhar os resultados, bastam IDs de eventos/recursos,
hashes, formatos, offsets, dimensões e poucas palavras por caso.

Separadamente, o passe de irradiância próxima `5f13c9550dc4ab39`
tem uma saída observável para a ausência de oclusão. Sua variante
raster mantém o índice do probe e a linha da cascata, grava 0,5 em
todos os canais e exige a interface de tabelas esperada. Esse passe
não escreve o buffer empacotado investigado acima.
