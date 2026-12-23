# Catálogo de mapas/cena jogável — proposta de decisão

> Pergunta: "qual é a fonte e a curadoria do catálogo de mapas/cena jogável, quanto custa cada caminho e o que cada um desbloqueia?"
> Público: dono do produto, arquitetura, `wyd-db`, `wyd-core`, `wyd-server` e curadoria de conteúdo
> Dono: `wyd-db` + arquitetura (os mesmos donos nomeados em `GAP_INVENTORY.md` e `wyd-server/lacunas.md`)
> Base: `crates/wyd-db/migrations/0019_content_maps.sql`; `crates/wyd-db/seeds/conteudo.sql`; `planejamento-0.1.0/wyd-db/migrations/0019_content_maps.md`; `planejamento-0.1.0/wyd-db/ddl-confirmado.md` §5.24; `planejamento-0.1.0/wyd-db/pedido-de-curadoria-dos-seeds.md` §3.4 e §4; `planejamento-0.1.0/wyd-db/docs/planos/plano-de-dados-e-seeds.md` §4; `planejamento-0.1.0/wyd-db/plano-migrations.md` §4; `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-10-colisao-e-pathfinding.md`; `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-09-teleporte-e-portais.md`; `planejamento-0.1.0/wyd-core/lacunas.md`; `planejamento-0.1.0/wyd-server/lacunas.md`; `planejamento-0.1.0/wyd-client/docs/specs/inventario-da-arvore.md`; `planejamento-0.1.0/wyd-client/docs/specs/formato-object.md`; `planejamento-0.1.0/wyd-client/inventario-arvore-cliente.tsv`; `planejamento-0.1.0/wyd/sistemas/mundo.md`; `planejamento-0.1.0/GAP_INVENTORY.md`
> Revisado em: 2026-12-22

**Estado:** decidido (2026-12-21, opção A com recorte mínimo e ordem conteúdo→servidor — ver §6) e executado em 2026-12-22: `seeds/conteudo.sql` grava 1 mapa (`map_id = 0`, `Armia`), 2 rotas recíprocas `0→0` e 2 linhas novas de `content_source` (total 14), com `content_version = 8`; a medição está em `lacunas.md` §10 e a prova em §6. As opções abaixo ficam como registro das alternativas avaliadas.

## 1. O bloqueio, medido

| Fato | Medição | Fonte |
|---|---|---|
| Tabelas de mapa | `content.map_definition` e `content.teleport_route` existem; DDL aprovado em 2026-11-21 e página `aceito` em 2026-12-14 | `crates/wyd-db/migrations/0019_content_maps.sql`; `planejamento-0.1.0/wyd-db/migrations/0019_content_maps.md`; `planejamento-0.1.0/wyd-db/ddl-confirmado.md` §5.24 |
| Linhas de mapa no seed e no banco | **0 linhas** em `content.map_definition` e **0** em `content.teleport_route` no banco de dev; **0** `INSERT` de mapa nos sete arquivos de `crates/wyd-db/seeds/` (`V`, 2026-12-21) | `crates/wyd-db/seeds/`; `planejamento-0.1.0/wyd-db/lacunas.md` §10 |
| Proveniência | `content.content_source` tem **12** linhas em `conteudo.sql`; nenhuma de mapa (`V`, 2026-12-21) | `crates/wyd-db/seeds/conteudo.sql`; `planejamento-0.1.0/wyd-db/lacunas.md` §10 |
| Versão de conteúdo | `content_version` = **7**, com a nota dos seis seeds `0016`, `0017`, `0018`, `0020`, `0023` e `0027` (`V`, 2026-12-21) | `crates/wyd-db/seeds/conteudo.sql`; `planejamento-0.1.0/wyd-db/plano-migrations.md` §4; `planejamento-0.1.0/wyd-db/lacunas.md` §10 |
| Referências já existentes | `content.region` tem **52** linhas e não tem coluna `map_id`; `content.npc_definition` tem **6.111** linhas, todas com `map_id = 0`; `content.world_item_seed` tem **0** linhas no banco (o `content_source` declara 49, sem `INSERT` no seed); `content.quest_step` tem **4** linhas com `map_id`/`pos_x`/`pos_y` nulos; `game.city` tem **4** linhas com `map_id` nulo; `game.character` tem **38** linhas e **não tem coluna `map_id`** | `planejamento-0.1.0/wyd-db/lacunas.md` §10 (medição de 2026-12-21); `planejamento-0.1.0/wyd/sistemas/mundo.md` §3 |
| Cena no core | `Cena` tem `nome`, `largura` e `altura` (sem `map_id`); `Cena::limitar` prende o ponto a `0..largura-1` e `0..altura-1`; `POSICAO_INICIAL = (2096, 2096)` | `crates/wyd-core/src/dominio/cena/area.rs`; `crates/wyd-core/src/modelo/personagem.rs` |
| Cena no servidor | `MotorDoCanal::do_canal` e `com_persistencia` criam `Cena::nova(nome, 4096, 4096)` (`LADO_DO_MAPA`), com `nome = canal-{group_id}-{channel}`; não há leitura de `content.map_definition` nem `map_id` no runtime; o PvP do CPSock usa `pvp_permitido(true)` constante | `crates/wyd-server/src/bootstrap/composicao.rs`; `crates/wyd-server/src/dominio/canal.rs`; `crates/wyd-server/src/adaptador/entrada/cpsock/acoes.rs`; `planejamento-0.1.0/wyd-db/lacunas.md` §10 |
| Colisão | `LCORE-15` fechou em 2026-12-06: grade por tile com altura, bloqueio por tile, jogadores não colidem entre si, A* por tile, dados no content carregados no boot e paridade com o cliente 7662; a spec foi aceita em 2026-12-07; formato da grade e ordem dos passos seguem `H` | `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-15`); `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-10-colisao-e-pathfinding.md` §5 |
| Teleporte | `LCORE-14` fechou em 2026-12-06: destinos fixos, custo em item, GM livre, comando e portal físico, validação de colisão no destino; a spec foi aceita em 2026-12-07 | `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-14`); `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-09-teleporte-e-portais.md` |
| Fila do servidor | O próximo item em aberto é o catálogo de mapas/cena jogável; antes da decisão de §6 estava bloqueado por **fonte/curadoria**, e o dado ainda não existe (o `wyd-db` escreve depois da medição do cliente) | `planejamento-0.1.0/wyd-server/lacunas.md` (fila e bloqueios); `planejamento-0.1.0/GAP_INVENTORY.md` |
| Fila do core | `C5` está bloqueada por `LPRT-03`/captura A1 e pelo catálogo/curadoria de mapas do `wyd-db` (`LCORE-15`) | `planejamento-0.1.0/wyd-core/lacunas.md`; `planejamento-0.1.0/wyd-core/docs/planos/reorganizacao-em-camadas.md` |
| Árvore do cliente | **7.147** arquivos; **4** `.map` (212.228 B: `Field0815.map`, `Field0816.map`, `Field0915.map`, `Field0916.map`), **104** `.trn` (5.112.620 B), `AttributeMap.dat` (1.048.576 B em `client/Env/`, 1.048.580 B em `client/Mesh/`, 1.048.576 B em `client/UI/`) e `minimap.dat` (4.058 B em `client/`, 4.051 B em `client/UI/`) | `planejamento-0.1.0/wyd-client/docs/specs/inventario-da-arvore.md`; `planejamento-0.1.0/wyd-client/inventario-arvore-cliente.tsv` |
| Nomes de mapa e resolução de `map_id` | `object.bin` foi medido e **refutado** como tabela de nomes de mapa; **nenhum artefato medido** liga `map_id` a nome, região ou arquivo; a escala 4096×4096 está medida (`Field1616.trn` 49.160 B; `AttributeMap.dat` 1.048.576 B) | `planejamento-0.1.0/wyd-client/docs/specs/formato-object.md`; `planejamento-0.1.0/wyd-server/lacunas.md` §39; `planejamento-0.1.0/wyd-db/lacunas.md` §10 |
| Referência OpenWYD | `/tmp/openwyd` (`7404db3`): grep não achou `map_definition` nem `teleport_route`; mundo em grid global; `npc_definition.map_id` não é consumido para spawn; uso no formulário é a tabela fixa de 5 rótulos de cidade (0 Armia, 1 Azran, 2 Erion, 3 Nippleheim, 4 Noatum) | `webserver/internal/mapzones/mapzones.go`; `tmserver/internal/world/city.go`; `planejamento-0.1.0/wyd-db/lacunas.md` §10 |
| Árvore local | `wyd-client/files/` não está no repositório (só `wyd-client/tools/`); o cliente 7662 fica na máquina do operador, em árvore ignorada pelo git | `planejamento-0.1.0/wyd-client/docs/planos/roteiro-manual-de-captura-a1.md` §1; `planejamento-0.1.0/wyd-client/docs/specs/inventario-da-arvore.md` §3 |
| Pedido de curadoria dos seeds | Mapas (`map_definition`, `teleport_route`) estão **fora** do pedido dos seis seeds; pertencem ao bloco `0024` (hoje `0019`), que não é seed; se o dado existir no cliente, deve ser registrado como insumo de outra frente | `planejamento-0.1.0/wyd-db/pedido-de-curadoria-dos-seeds.md` §3.4 |
| Regra de conteúdo | Conteúdo (item, skill, NPC, **mapa**, quest, evento) mora em `content.*`, por `seeds/conteudo.sql`, escrito pela curadoria, em seed fora da série | `planejamento-0.1.0/wyd-db/docs/planos/plano-de-dados-e-seeds.md` §4 |
| Regra de seed | Seed é escrito à mão, sem gerador; cada dataset grava `content_source` com `path`, `sha256`, `size_bytes` e `row_count`; valor estimado ou inventado reprova a entrega; ausência é dado | `planejamento-0.1.0/wyd-db/plano-migrations.md` §4; `planejamento-0.1.0/wyd-db/pedido-de-curadoria-dos-seeds.md` §4 |
| Uso do cliente | O uso técnico do cliente 7662 foi autorizado por decisão do dono em 2026-12-04; a distribuição de conteúdo continua congelada; `Q-IP-2` pergunta sobre autorização para reproduzir, modificar ou redistribuir mapas | `planejamento-0.1.0/wyd-client/docs/specs/propriedade-intelectual-e-distribuicao.md`; `planejamento-0.1.0/wyd-client/docs/specs/inventario-da-arvore.md` §6 |

**Leitura do bloqueio.** O schema está fechado e o servidor já usa o grid fixo 4096×4096, mas o que falta é o **dado** de `content.map_definition` e `content.teleport_route` com fonte e curadoria. Sem ele, a cena do canal usa um mapa único implícito (`map_id = 0`), sem nome nem sinalizadores; as rotas de teleporte não têm origem/destino; o `map_id` de NPCs (todos `0`), itens de chão (0 linhas), quests (4 linhas nulas) e cidades (4 linhas nulas) não resolve contra um catálogo; e `game.character` não guarda `map_id`. A colisão por tile (`LCORE-15`) é um segundo dado, derivado do cliente (`AttributeMap.dat` e artefatos correlatos), e continua dependente de medição e da captura A1 (`F-movimento`/`F-cena`); o catálogo de mapas sozinho não fecha `G-10` nem `C5`.

## 2. O que já está decidido — não reabrir

| Item | Decisão vigente | Fonte |
|---|---|---|
| Fonte de verdade | Cliente 7662 medido; referência e `w2pp` só como `H` | `planejamento-0.1.0/wyd-ops/proposta-versoes-e-cobertura-funcional.md` §9 |
| Forma do mapa | `map_id` é a chave natural do cliente; `name`, `region_id`, `is_pvp`, `is_safe`, `is_dungeon`; sem DDL novo | `planejamento-0.1.0/wyd-db/ddl-confirmado.md` §5.24; `planejamento-0.1.0/wyd-db/migrations/0019_content_maps.md` |
| Forma da rota | Coordenada explícita origem→destino; `npc_id` anulável; custo em ouro do personagem; item exigido opcional; sem DDL novo | `planejamento-0.1.0/wyd-db/ddl-confirmado.md` §5.24 |
| Colisão | Grade por tile com altura; jogadores não colidem; A* por tile; dados no content; paridade com o cliente | `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-15`); `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-10-colisao-e-pathfinding.md` |
| Teleporte | Destinos fixos; custo em item; GM livre; comando e portal físico; validação de colisão | `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-14`); `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-09-teleporte-e-portais.md` |
| Seed | Escrito à mão, sem gerador; `content_source` obrigatório; sem valor inventado; ausência em `ausentes.tsv` | `planejamento-0.1.0/wyd-db/plano-migrations.md` §4; `planejamento-0.1.0/wyd-db/pedido-de-curadoria-dos-seeds.md` §4 |
| Conteúdo | Mapa é conteúdo em `content.*`, por seed fora da série | `planejamento-0.1.0/wyd-db/docs/planos/plano-de-dados-e-seeds.md` §4 |
| Uso do cliente | Uso técnico autorizado em 2026-12-04; distribuição congelada | `planejamento-0.1.0/wyd-client/docs/specs/propriedade-intelectual-e-distribuicao.md` |

## 3. As opções

### Opção A — Medir o cliente 7662 e curar o catálogo mínimo (recomendada)

**Fonte.** Árvore do cliente 7662: os quatro `.map`, os `.trn`, `AttributeMap.dat` e `minimap.dat`, medidos com `sha256` e tamanho. A `referência do jogo` entra só como pista `H`; `object.bin` não serve para nomes de mapa (`V`, `formato-object.md`).

**Curadoria.** O operador/QA mede e entrega, por dataset, `TSV` + `source.txt` (`path`, `sha256`, `size_bytes`, `row_count`, `medido_em`, `medido_por`, `cliente=7662`) + `ausentes.tsv`, no formato de `pedido-de-curadoria-dos-seeds.md` §4. O `wyd-db` confere contagem, `sha256`, chaves e unicidade, e escreve à mão as linhas de `content.map_definition` e `content.teleport_route` em `crates/wyd-db/seeds/conteudo.sql`, com a linha de `content.content_source`. Começa por um **recorte mínimo** (mapa inicial e rotas necessárias para a primeira cena), não pelos 52+ mapas de uma vez; o restante entra em lotes seguintes.

**Custo (artefatos e esforço).** Médio-alto. Exige: (1) localizar a fonte dos nomes e IDs de mapa no cliente (o `object.bin` foi refutado; `.map`, `.trn`, `minimap.dat` e `AttributeMap.dat` precisam de medição); (2) decodificar o formato do `.map`/`.trn` e da grade de colisão (`H`); (3) medir e entregar o TSV com `sha256`; (4) segunda leitura do dono/QA; (5) escrever o seed à mão e a linha de `content_source`; (6) decidir `content_version` (hoje 7; um dataset novo de mapa levaria a 8, o que contraria a frase "fecha em 7" de `plano-migrations.md` §4 e precisa de decisão explícita); (7) testes de seed e de consulta. Não há gerador versionado; a medição pode rodar fora do repositório, como em `proposta-decisoes-seeds.md` §4. A árvore do cliente precisa estar disponível na máquina do operador; a distribuição de conteúdo continua congelada.

**O que desbloqueia.**
- `content.map_definition` e `content.teleport_route` com procedência (`content_source`), destravando o item de fila do `wyd-server`.
- `Cena` com nome e dimensões do mapa do catálogo; o `MotorDoCanal` deixa de usar o nome `canal-*` e o grid fixo 4096×4096 sem mapa; o passo passa a ter limite por mapa.
- Posição inicial e `recall_x`/`recall_y` com mapa do catálogo; `map_id` de `npc_definition`, `world_item_seed`, `quest_step` e `game.city` passa a resolver contra `map_definition`.
- Rotas de teleporte (`G-09`) com origem/destino explícitos.
- Atlas do portal (`content.map_definition` já é lido pelo gateway em `crates/wyd-db/src/adaptador/postgres/gateway/conteudo/mod.rs`).
- Prepara as capturas `F-cena` e `F-movimento` e destrava a parte de mapa de `C5`.
- **Não desbloqueia sozinha:** a grade de colisão e a paridade de `G-10` (formato `H` e captura A1), a captura A1 (`LPRT-03`) nem o fechamento completo de `C5`.

**Risco.** Engenharia reversa sem formato publicado; nomes de mapa podem não estar no cliente; o custo de medir todos os mapas é maior que o recorte mínimo; o uso de conteúdo do cliente é técnico e não autoriza distribuição.

### Opção B — Catálogo mínimo de desenvolvimento, marcado como `dev-only`

**Fonte.** Valores mínimos definidos pelo dono (por exemplo, um mapa inicial com `map_id`, nome, largura, altura, flags, ponto de spawn/recall e uma rota), a partir de `mundo.md` e da referência, marcados `H`. Ficam em `crates/wyd-db/seeds/dev.sql` (ou em seed de desenvolvimento próprio), **não** em `seeds/conteudo.sql`, e não contam como catálogo de produção.

**Curadoria.** O dono define os valores; o `wyd-db` escreve as poucas linhas; não há medição do cliente nem `content_source` de dataset. A exceção precisa ser explícita e datada, com prazo de validade: sai quando a opção A entrar.

**Custo (artefatos e esforço).** Baixo-médio. Poucas linhas e nenhuma engenharia reversa; o custo real é a decisão do dono sobre os valores e sobre a exceção de colocar conteúdo em seed de desenvolvimento. Não altera `content_version` se ficar fora de `conteudo.sql`, mas também não gera proveniência.

**O que desbloqueia.**
- Cena com nome e dimensões no Compose/dev, em vez do grid fixo 4096×4096 sem mapa.
- Ponto de spawn/recall e uma rota de teleporte para exercitar o fluxo.
- E2E com cena não vazia e preparação das capturas `F-cena`/`F-movimento`.
- **Não desbloqueia:** o catálogo de produção, `content_source`, o atlas do portal em produção, `G-09`/`G-10` completos nem `C5`.

**Risco.** Dado inventado ou divergente do 7662; conflito com a regra "conteúdo em `conteudo.sql`" e "sem valor inventado"; vira dívida se não for substituído pela opção A. Só é aceitável com marcação `dev-only` e expiração explícitas.

### Opção C — Usar `referência do jogo` como fonte intermediária, reconferindo no 7662

**Fonte.** A árvore `referência do jogo` (nível 4, fora do git) já tem `0011_rotas_mundo.sql` e dados de mundo; dela saem candidatos a `map_definition` e `teleport_route`. Antes de virar seed, cada linha é reconferida no cliente 7662, e o `source.txt` entregue é o do cliente, não o da referência.

**Curadoria.** A curadoria compara referência × cliente, entrega o TSV com `source.txt` do cliente e `ausentes.tsv`; o `wyd-db` escreve à mão. A referência é pista `H`; não decide (`AGENTS.md` §3).

**Custo (artefatos e esforço).** Médio. É mais rápido que A se a referência já tiver mapas e rotas estruturados; exige a mesma reconferência, o mesmo `sha256` do cliente e a mesma revisão. Se a referência não tiver o dado ou estiver em versão diferente, o custo volta ao de A.

**O que desbloqueia.** O mesmo que A, com prazo menor se a referência tiver o dado; não substitui a medição do cliente nem fecha a colisão/`C5`.

**Risco.** Nível 4 não decide; dado de versão diferente; a árvore pode não estar disponível no ambiente; a proveniência precisa ser do cliente 7662, não da referência.

### Opção D — Não criar catálogo agora; cena sintética só em teste/código

**Fonte.** Constante de teste ou de composição (`Cena::nova("teste", 100, 100)`), sem linhas em `content`.

**Curadoria.** Nenhuma.

**Custo (artefatos e esforço).** Baixo: um ajuste de teste/composição, sem dado novo.

**O que desbloqueia.** Apenas testes de movimento e limite com cena não vazia. **Não desbloqueia** o catálogo, `map_definition`, `teleport_route`, `G-09`, `G-10`, o atlas do portal nem `C5`.

**Risco.** Vira constante escondida no código, contra `RF-COL-005` ("a colisão vem do content, não de constante no código"); não resolve o bloqueio.

## 4. Comparação

| Opção | Fonte | Curadoria | Custo | Desbloqueia | Não desbloqueia |
|---|---|---|---|---|---|
| **A (recomendada)** | Cliente 7662 medido (`.map`, `.trn`, `AttributeMap.dat`, `minimap.dat`); `referência do jogo` só como pista | Operador/QA mede; `wyd-db` escreve à mão com `content_source`; recorte mínimo primeiro | Médio-alto | Catálogo com procedência, cena real, spawn/recall, rotas, resolução de `map_id`, atlas do portal, preparo de `F-cena`/`F-movimento`, parte de mapa de `C5` | Grade de colisão/paridade de `G-10` e captura A1 (`LPRT-03`); fechamento completo de `C5` |
| **B** | Valores mínimos definidos pelo dono, marcados `H`, em seed `dev-only` | Dono define; `wyd-db` escreve; sem `content_source` | Baixo-médio | Cena > 0×0 em dev, movimento limitado, spawn/recall, uma rota, e2e e preparo de captura | Catálogo de produção, `content_source`, atlas do portal em produção, `G-09`/`G-10` completos, `C5` |
| **C** | `referência do jogo` como candidato, reconferido no cliente 7662 | Curadoria compara referência × cliente; `wyd-db` escreve à mão | Médio | O mesmo que A, se a referência tiver o dado | O mesmo que A; não substitui a medição do cliente |
| **D** | Constante de teste/composição, sem `content` | Nenhuma | Baixo | Só testes de movimento/limite com cena não vazia | Catálogo, `map_definition`, `teleport_route`, `G-09`, `G-10`, portal, `C5` |

## 5. Recomendação

**Opção A, com recorte mínimo.** É o único caminho que respeita a fonte de verdade já decidida (cliente 7662 medido), produz `content_source` e destrava o item de fila do `wyd-server` sem inventar dado. O recorte mínimo reduz o custo: mede primeiro o mapa inicial e as rotas necessárias para a primeira cena; o restante entra em lotes seguintes, com o mesmo formato de entrega.

**Opção B só como ponte temporária**, se o dono quiser destravar a cena de desenvolvimento antes de a medição do cliente começar. Nesse caso, a aprovação precisa declarar: (1) que o dado é `dev-only` e não conta como catálogo; (2) que sai quando a opção A entrar; (3) que não gera `content_source` nem fecha `G-09`/`G-10`/`C5`.

**Opção C** só se a `referência do jogo` já tiver o dado estruturado e a reconferência no 7662 for mais barata que medir do zero; não é atalho para pular a medição. **Opção D** não resolve o bloqueio e só serve para teste isolado.

## 6. Decisão do dono (2026-12-21) — executada em 2026-12-22

**Decisão do dono (2026-12-21, `V`):** **opção A — cliente 7662 medido**, com o recorte mínimo abaixo.
O pedido de medição no formato de §4 está em `planejamento-0.1.0/wyd-db/pedido-de-medicao-mapas.md`
(2026-12-22), atendido em 2026-12-22.

**Entrega e execução (2026-12-22, `V`):** a medição local do cliente 7662 deu `name = 'Armia'` para
`map_id = 0` (`client/UI/UIString.txt`, sha256
`1906ca236025755a7647ce1fa42c1cce037c5d060ad443272e2514fa03d7e2cd`, 3.890 B; `client/UI/strdef.txt`
confirma `_NN_Armia`) e as zonas de teleporte `Zona_de_Teleporte(Noatun)` em 2117/2101 e
`Zona_de_Teleporte(Armia)` em 1045/1725 em `client/minimap.dat` (sha256
`76b9a9d9a4615ffbcb5e3efff879db8fda653eba2050e068006c54ec479037d2`, 4.058 B), com coordenadas
confirmadas pelas capturas reais `teleporte-012615` (Noatun→Armia) e `teleporte-085843`
(Armia→Noatun): `0:2116,2100 ↔ 0:1044,1724`. O cliente usa um grid global 4096×4096 e não expôs
segundo `map_id`; por isso `content.map_definition` tem **1 linha** (`0`, `Armia`, `region_id` nulo,
sinalizadores `false`) e `content.teleport_route` tem **2 linhas** recíprocas `0→0` (`npc_id` e
`req_item_index` nulos, `coin=0`, `req_level=1`, `enabled=true`). `content.content_source` passou de
12 para **14** linhas (`client/UI/UIString.txt` e `client/minimap.dat`, `row_count` 1 e 2) e
`content.content_version` passou de **7 para 8**. Os campos sem prova ficaram em default/NULL e estão
em `ausentes.tsv`; o seed está em `crates/wyd-db/seeds/conteudo.sql` e os testes `seeds_pg` (7/7) e
`sistema` (75/75) passaram em PostgreSQL 17 descartável. O bloqueio de `name` de §10.4 ficou
desfeito; o restante do catálogo, colisão e `map_id` de NPC/item/quest/cidade seguem fora.

1. **Fonte:** cliente 7662 medido (`.map`, `.trn`, `AttributeMap.dat` e `minimap.dat`), com entrega de
   `TSV` + `source.txt` (`path`, `sha256`, `size_bytes`, `row_count`, `medido_em`, `medido_por`,
   `cliente=7662`) + `ausentes.tsv`, no formato de `pedido-de-curadoria-dos-seeds.md` §4. A
   `referência do jogo` e o OpenWYD/`w2pp` entram só como pista `H`; `object.bin` não fornece nomes
   de mapa (`V`, `formato-object.md`). Quem mede é o operador/QA; o `wyd-db` confere contagem,
   `sha256`, chave e unicidade e escreve o seed à mão.
2. **Recorte mínimo e ordem conteúdo→servidor:** o lote de conteúdo que antecede `ReqTeleport` e o
   teleporte no servidor grava, na mesma entrega:
   - `content.map_definition` com **`map_id = 0`** — o único `map_id` presente nos 6.111
     `content.npc_definition` e no ponto inicial `2096/2096` — e com o `map_id` de destino do
     primeiro par de rota, quando a medição do cliente provar um segundo mapa (se o destino for o
     mesmo `map_id = 0`, a rota fica `0→0`);
   - `content.teleport_route` com o par recíproco **Armia↔Noatun** (zona de teleporte e portal de
     retorno de `mundo.md` §2), isto é, duas linhas origem→destino e destino→origem, com
     `from_map_id`/`to_map_id`/coordenadas medidos no cliente 7662. As coordenadas OpenWYD
     `(2116,2100) ↔ (1044,1724)` são só pista `H` até a captura.
   O `name` (NOT NULL), os sinalizadores `is_pvp`/`is_safe`/`is_dungeon`, o `region_id` e os campos
   de rota sem prova entram apenas quando medidos; sem prova, os opcionais ficam no default do
   schema (`region_id`, `npc_id`, `req_item_index` nulos; sinalizadores `false`; `coin=0`;
   `req_level=1`; `enabled=true`) e a ausência é registrada em `ausentes.tsv`. Se o nome dos mapas
   não tiver fonte medida, nenhuma linha de mapa/rota é escrita e o bloqueio continua. A
   largura/altura não é coluna de `map_definition`: a cena já usa 4096×4096 medido (`lacunas.md`
   §10; §39 do `wyd-server`) e esta decisão não cria DDL novo.
3. **Onde o seed mora:** nova seção de mapas/rotas em `crates/wyd-db/seeds/conteudo.sql`, antes do
   bloco final de `content_version`, com uma linha nova em `content.content_source` para o dataset
   medido. Não criar arquivo de seed próprio nem alterar `db-init`/`wyd-ops`.
4. **`content_version`:** o seed de mapas, escrito em 2026-12-22, levou de **7 para 8** (dataset novo
   em `conteudo.sql`) e a nota do bloco final cita o dataset de mapas; `plano-migrations.md` §4,
   `plano-de-dados-e-seeds.md` e as citações de "fecha em 7" foram atualizadas na mesma entrega. O
   banco de dev sob `content_version = 7` não foi alterado.
5. **Ordem e fora desta decisão:** em 2026-12-21 a ponte dev-only de `mapa-trocado`
   (`wyd-server/lacunas.md` §40.5) ficou **recusada**. Em **2026-12-22** o dono aprovou a ponte
   dev-only `teleporte-dev` (default desligada, rotas `(2116,2100) ↔ (1044,1724)`, máscara
   `x & 0xFFFC`/`y & 0xFFFC`), fora de `content` e sem `content_source`, junto com a fatia A
   (`ReqTeleport` 16 B + teleporte imediato + `Action Effect=1`); ela **não conta como catálogo**,
   não fecha `G-09`/`LCORE-14`/`C5` e sai quando a opção A entrar. As capturas reais
   `teleporte-012615` (Noatun→Armia) e `teleporte-085843` (Armia→Noatun) confirmaram C2S
   `ReqTeleport` `0x0290` 16 B, S2C `Action` `0x036c` 52 B com `HEADER.ID` do mob e `ClientTick`
   do servidor, e a troca visual nas duas rotas; a implementação está registrada em
   `wyd-server/lacunas.md` §40.5.1. O lote de mapas+rotas acima foi escrito em
   `seeds/conteudo.sql` em 2026-12-22 (`content_version = 8`); `ReqTeleport` em conteúdo segue
   pendente de aprovação. Ficam fora: outros mapas/rotas além do par medido, `map_id` em
   `game.character`, `world_item_seed`, `quest_step`, `game.city.map_id` e colisão `G-10`.

## 7. O que esta proposta não decide

- Na decisão de 2026-12-21 não escreveu seed, TSV, `content_source`, migration, código ou teste; a execução de 2026-12-22 escreveu a seção de mapas/rotas e o teste, sem versionar TSV.
- Não mediu o cliente 7662 na decisão de 2026-12-21; a medição local de 2026-12-22 está em §6 e `lacunas.md` §10.6. A referência OpenWYD foi consultada em 2026-12-21 (`lacunas.md` §10), sem gerar dado de catálogo.
- Não fecha `LCORE-15`, `LCORE-14`, `C5` nem `LPRT-03`; a colisão e a paridade continuam dependentes da captura A1 (`F-movimento`/`F-cena`).
- Em 2026-12-21 não alterava `content_version`, `seeds/conteudo.sql`, `db-init` nem CI; em 2026-12-22 o recorte levou `seeds/conteudo.sql` e `content_version` a 8, sem mudar `db-init` nem CI.
- Não cria ADR: a decisão é de dado e de curadoria, não muda schema, fronteira nem operação; fica no documento dono, com o ID desta proposta.
