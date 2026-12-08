# WARP: teste de um passe de sombra sem raios

Este teste troca **só** o compute `07c93bfb77fecebb`. As duas consultas
passam a devolver o resultado de nenhum acerto e o código original após
cada consulta continua escrevendo suas saídas. As outras substituições,
o backend, as estruturas BVH e o restante do RT continuam ativos.

Na pasta da versão normal já compilada, rode
`py -3 tools/warp-profile/build-shadow-miss.py --dxc dxc --output target/shader-replace`.
O script compila e inspeciona ambos os layouts de heap. Arquivos do teste
vão em `shader-replace/warp-shadow-miss/`, nunca no lugar do shader normal
nem de seus arquivos `.views` e `.interface`.

Copie essa subpasta com a distribuição. Use **Teste: um passe de sombra
sem raios** no launcher atualizado ou `LARP_WARP_SHADOW_MISS=1` com WARP.
Mantenha 720p de saída e HUD padrão. A opção é ignorada no caminho hardware.
Se o pacote experimental estiver incompleto, a execução recusa o teste
em vez de silenciosamente usar o shader normal. A identidade da variante
fica distinta para o cache de aquecimento; o PSO usa os bytes reais de DXIL.

Para verificar no Windows, procure o hash `07c93bfb77fecebb` no evento
`shader replaced`. O caminho deve conter `warp-shadow-miss` e não exigir
estruturas ou heap de RT. O registro apenas da variante carregada na
inicialização não confirma execução. Compare a mesma cena com o teste
ligado e desligado; não use o modo de diagnóstico para medir FPS normal.
