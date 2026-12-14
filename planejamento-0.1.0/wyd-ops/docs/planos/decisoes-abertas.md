# Decisões abertas — questionamento, recomendações e critérios de pronto

> Consolidado de `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md`, `gaps-de-referencia-openwyd-e-deprecated.md` e `mapa-de-gaps.md`. Nenhuma decisão foi tomada aqui; cada item exige o “sim” do dono (`AGENTS.md` §5.8).

**Estado:** proposto (2026-12-06).

As tabelas §1–§6 registram as perguntas como estavam abertas; o fechamento de cada uma está na §7 e nos ledgers citados.

## Prioridade de fechamento (P0)

| ID | Pergunta | Descrição | Alternativas | Recomendação | Dono | Critério de pronto |
|---|---|---|---|---|---|---|
| ADR-SRV-0003 | Hot path monolítico por nó, dono único do estado de mundo, I/O fora do tick, binários `ecap`/`peer-a1`? | Adota como proposta as decisões do `deprecated` (`0001`, `0022`, `0026`) e OW-1. Enquanto proposta, não altera código. | (a) adotar; (b) estado compartilhado com lock; (c) I/O no tick; (d) binário único; (e) não registrar | A | `wyd-server` | ADR aceito + teste que falhe com I/O no tick |
| ADR-POR-0002 | A web nunca escreve estado vivo (fila drenada pelo servidor)? | Proíbe escrita de estado vivo pelo portal; escrita passa por fila drenada pelo servidor. | (a) proibir e usar fila; (b) permitir com autorização; (c) proibir só em produção | A | `wyd-portal` + `wyd-server` | BFF sem `UPDATE` em tabela de jogo + teste de concorrência |

## 1. Decisões de arquitetura (decididas em 2026-12-06) e propostas abertas

| ID | Pergunta | Descrição | Alternativas | Recomendação | Dono | Critério de pronto |
|---|---|---|---|---|---|---|
| ADR-SRV-0002 | Autoridade server-side com gate de versão no login? | Todo estado de jogo é autoridade do servidor; cliente tem versão validada no login. `EPROD` ausente hoje. | (a) autoridade total + gate; (b) autoridade parcial; (c) gate só no launcher | A | `wyd-server` | rota de login recusa versão incompatível, com teste |
| ADR-DB-0003 | Runner de migrations fora do boot (vs. embutidas no primeiro boot)? | `ADR-DB-0002` vigente; OpenWYD embute migrations. | (a) runner próprio; (b) embutidas como OpenWYD | A | `wyd-db` | ADR aceito + sem chamada no boot |
| ADR-DB-0004 | Conteúdo estático validado no boot? | Adota a validação do catálogo no boot (`0009` do legado). | (a) validar catálogo no boot; (b) validar só em CI | A (aceito 2026-12-06) | `wyd-db` | seeds `#192`–`#197` fechados |
| ADR-DB-0005 | Tokio + sqlx, pool real, save fora do tick? | Adota Tokio + sqlx com pool real; save fora do tick. | (a) adotar; (b) async diferido como legado `0006` | A | `wyd-db` | ADR aceito + sem save no tick |
| ADR-OPS-0013 | Ferramentas em `apps/` ou em `wyd-client/tools`? | Sem `apps/`; CLI `wyd-captura` em `wyd-client/tools`. | (a) manter `tools`; (b) mover para `apps/` | A (manter) | `wyd-ops` | ADR aceito |
| ADR-OPS-0014 | Telemetria e tracing com contrato O2? | `metrics`/`observability` existem; contrato O2 só na forma. | (a) contrato formal; (b) métricas ad hoc | A | `wyd-ops` | job de telemetria no CI |
| ADR-OPS-0015 | mTLS/gRPC no link interno (vs. HTTP+token)? | `wyd-ops` usa HTTP interno com token (`ADR-ADM-0001`). | (a) mTLS/gRPC; (b) HTTP interno com token | decidida e superada (aceito 2026-12-06; substituída no mesmo dia por `ADR-OPS-0019` — o censo mantém `aceito`, a vigência é do substituto) | `wyd-ops` + `wyd-admin` | decisão superada: vale o critério do `ADR-OPS-0019` — codec binário custom no link interno, sem uso de `grpc`/`tonic` e com framing no codec (issue #415); mTLS do transporte do controle é o `ADR-OPS-0022`, sem flag |
| ADR-OPS-0016 | Estrutura de módulos e padrões por crate? | Adota árvore por domínio e padrões por crate. | (a) adotar; (b) manter atual | A | `wyd-ops` | ADR aceito |
| ADR-LCH-0002 | Grupo `wyd-launcher/{core,ui}` ou dois crates irmãos? | Dois crates irmãos, janela Tauri fora de `default-members`. | (a) manter dois crates; (b) agrupar | A (manter) | `wyd-launcher` | ADR aceito |
| ADR-LCH-0003 | GUI do launcher em Tauri v2? | Janela Tauri já em uso. | (a) Tauri v2; (b) outro | A | `wyd-launcher` | ADR aceito |
| ADR-CORE-0002 | Inventário autoritativo e gema? | `wyd-core` sem inventário hoje. | (a) autoritativo no core; (b) distribuído | decidida (aceito 2026-12-06) | `wyd-core` | requisito + código |
| ADR-CORE-0003 | ECS manual, IA determinística, consumo do sim? | ECS manual diferido; IA determinística. | (a) adotar; (b) ECS com biblioteca | A | `wyd-core` | ADR aceito |
| ADR-ADM-0002 | Sancrate e painel do jogador? | Portal sem sancrate hoje. | (a) adotar; (b) adiar | decidida (aceito 2026-12-06) | `wyd-admin` | requisito + rota |
| ADR-BOT-0002 | IA de NPC, bots e árvore por domínio? | IA de NPC determinística. | (a) adotar; (b) adiar | A | `wyd-bots` | ADR aceito |
| ADR-PRT-0002 | Serialização manual, cena, layout, checksum? | Offsets explícitos no payload. | (a) manual; (b) gerado | A | `wyd-protocol` | captura provando layout |
| ADR-SIM-0002 | Compatibilidade `lvdif` 2/3? | `lvdif` ainda não tem regra no planejamento novo. | (a) ruleset legado isolado com fallback; (b) fora de escopo; (c) ler memória adjacente (recusado) | A ou B, nunca C | `wyd-sim` + `wyd-db` | ADR aceito |
| ADR-SIM-0003 | RNG de paridade (`rand()` MSVC)? | `wyd-sim` sem RNG de paridade. | (a) implementar; (b) RNG padrão | A | `wyd-sim` | módulo + teste de paridade |

### 1.1 Aceites posteriores a 2026-12-06 (decididos pelo dono)

Não restam propostas de arquitetura abertas: a última, `ADR-OPS-0022`, foi aceita em 2026-12-07.

| ID | Pergunta | Premissa medida (2026-12-07) | Alternativas | Decisão | Dono | Critério de pronto |
|---|---|---|---|---|---|---|
| ADR-OPS-0022 | O elo `admin → server` sobe sobre mTLS? | `grep -rln 'TlsAcceptor\|rustls\|ServerConfig' crates/*/src` = **0**; `grep -rln 'rustls\|Tls' crates/wyd-admin/src crates/wyd-server/src` = **0**; `grep -rn '\.pem\|certificad\|openssl\|rcgen' docker-compose*.yml wyd-ops/scripts` = **0**; elo em `http://server-canal-*:7101` (mesma porta das sondas) | (a) mTLS só no `admin → server`; (b) incluir `portal → admin`; (c) manter HTTP+token | **(a) aceita em 2026-12-07**, com sondas em HTTP em porta separada e **mTLS obrigatório sem flag** (o dono recusou a flag `off`) | `wyd-ops` + `wyd-admin` (aprovação de `wyd-server`) | ADR aceito + fatia `FATIA-002` + 1 handshake positivo e 3 negativos + `make gate-fast` |

A fatia que executa a decisão é `planejamento-0.1.0/wyd-ops/docs/planos/fatia-002-mtls-admin-server.md`; a issue de execução é a [#443](https://github.com/lucascantarelli/wyd/issues/443). Fora do caminho wire-first `#416`; entra antes do primeiro deploy fora de loopback.

## 2. Decisões de paridade de comportamento (OpenWYD)

| ID | Pergunta | Descrição | Recomendação | Dono | Critério de pronto |
|---|---|---|---|---|---|
| OW-1 | Um único dono do estado de mundo, sem lock, I/O fora do laço? | Invariante central do OpenWYD. Coberto parcialmente por ADR-SRV-0003. | A | `wyd-server` | teste que falhe com I/O no tick |
| OW-2 | RNG de paridade preservando ordem de chamadas? | Reimplementar `rand()` do MSVC. | A | `wyd-sim` | módulo de RNG + golden |
| OW-3 | Layout por offset explícito e alinhamento natural nos saves? | `STRUCT_MOB` = 816 B ainda não provado. | A | `wyd-protocol` | `STRUCT_MOB` provado por captura |
| OW-4 | Checksum não rejeitante por padrão? | Política de rejeição não registrada. | A com override | `wyd-protocol` | ADR + teste de recusa |
| OW-5 | mTLS/gRPC no link interno? | Topologia decidida em 2026-12-06 (`ADR-OPS-0019`); `ADR-OPS-0015` superado. | decidida (`ADR-OPS-0019`) | `wyd-ops` + `wyd-admin` | `ADR-OPS-0019` em vigor: codec binário custom e nenhum `grpc`/`tonic` (#415) |
| OW-6 | Web nunca escreve estado vivo; `delivery_queue` drenada pelo jogo? | Portal lê banco direto; escrita de estado vivo não proibida em documento novo. | A | `wyd-portal` + `wyd-server` | BFF sem `UPDATE` em tabela de jogo |
| OW-7 | Migrations embutidas aplicadas no primeiro boot? | Runner próprio (`ADR-DB-0002`). | decidida (`ADR-DB-0003`) | `wyd-db` | ADR de adoção |

## 3. Decisões de funcionalidade de jogo (G-01..G-20)

Todas fechadas em 2026-12-06; nenhuma página de requisito, tabela ou código foi criada (desbloqueio restante = implementação). Lacunas registradas em `lacunas.md` do sistema dono.

| ID | Funcionalidade | Descrição | Dono | Lacuna | Critério de pronto |
|---|---|---|---|---|---|
| G-01 | Guilda: criação, cargos, fama, `/sair` | Sem `guilda` em `crates/*/src`. | `wyd-core` | LCORE-06 | **fechada (2026-12-06)** — seis decisões de escopo respondidas pelo dono (operações, cargos, fama, inatividade, payloads, tabelas); desbloqueio restante = spec `aceita` + payloads mapeados + teste |
| G-02 | Guerra entre reinos e guerra de castelo | Sem `guerra`/`castelo`. | `wyd-core` | LCORE-07 | **fechada (2026-12-06)** — seis decisões de escopo respondidas pelo dono (entra na 0.1.0; agenda fixa semanal; maior pontuação captura castelo; imposto em ouro; canal global; persistência durável); desbloqueio restante = spec `aceita` + payloads + teste |
| G-03 | PK, chaos e penalidade de morte | Só menção em `session`; sem regra. | `wyd-core` | LCORE-08 | **fechada (2026-12-06)** — cinco decisões respondidas (flag PK manual com timeout; 3 faixas de chaos; perda de % EXP + drop de item; chaos auto por disparidade de nível, alvo pelo PK; valores H até captura) |
| G-04 | Party/grupo no fio | Sem módulo de party. | `wyd-core` | LCORE-09 | **fechada (2026-12-06)** — cinco decisões respondidas (até 8 membros, líder eleito; EXP por nível, drop individual; convite/aceite/saída livre; vida/posição no mini-mapa; MSG_Party* com offsets do legado) |
| G-05 | Chat (canal, sussurro, grito, `/gm`) | Sem módulo de chat. | `wyd-core` | LCORE-10 | **fechada (2026-12-06)** — cinco decisões respondidas (7 canais; raio por canal; mute/filtro básico + /gm; só trânsito; MSG_Chat* com offsets do legado) |
| G-06 | Trade entre jogadores | `payload` recusa `Trade` como `Unported`. | `wyd-core` | LCORE-11 | **fechada (2026-12-06)** — decisão do dono, opção 'Capturar e implementar'; desbloqueio = captura de `MSG_Trade` (A1) + spec aceita + teste de atomicidade |
| G-07 | Baú/armazém | Sem `bau`. | `wyd-core` | LCORE-12 | **fechada (2026-12-06)** — cinco decisões respondidas (100 slots/personagem; acesso por personagem; mover in-game, portal read-only; tabela game.storage com migração no runner; offsets H até captura) |
| G-08 | Loja de NPC e diálogo no fio | Sem arquivo de loja. | `wyd-core` | LCORE-13 | **fechada (2026-12-06)** — cinco decisões respondidas (tabela game.npc_shop com reposição; margem 50%; texto no conteúdo; validação server-side atômica; MSG_Shop*/MSG_Dialog* com offsets do legado) |
| G-09 | Teleporte e portais | Sem módulo de teleporte. | `wyd-core` | LCORE-14 | **fechada (2026-12-06)** — cinco decisões respondidas (/tp com destinos fixos; custo em scroll; GM livre; comando + portal físico; validação de colisão) |
| G-10 | Colisão de jogador e pathfinding | Só rota de NPC. | `wyd-core` | LCORE-15 | **fechada (2026-12-06)** — cinco decisões respondidas (grade por tile com altura; jogadores não colidem; A* por tile com custo medido; dados de colisão no content; paridade com cliente) |
| G-11 | Clima e ciclo dia/noite | Sem módulo. | `wyd-core` | LCORE-16 | **fechada (2026-12-06)** — cinco decisões respondidas (entra na 0.1.0; só visual; ciclo 2h com transição 5min; relógio do servidor; iluminação/céu/efeitos) |
| G-12 | Buffs/debuffs/affects | Sem `affect` no fio. | `wyd-core` | LCORE-17 | **fechada (2026-12-06)** — cinco decisões respondidas (duração/stacking/dispel; buff_bps na cadeia; aplicação por skill/item/clima; MSG_Affect* com offsets do legado; buffs persistem) |
| G-13 | Montaria | Sem `montaria`. | `wyd-core` | LCORE-18 | **fechada (2026-12-06)** — cinco decisões respondidas (entra na 0.1.0; montaria usável em combate com status que altera números do jogador; item com durabilidade, morte desmonta; persiste com aparência por item; MSG_Mount* com offsets do legado) |
| G-14 | Fadas e familiares | Sem `fada`/`familiar`. | `wyd-core` | LCORE-19 | **fechada (2026-12-06)** — cinco decisões respondidas (fada e familiar sistemas separados; buff passivo + bônus de drop; 1 slot ativo; persiste + evolução por EXP/nível; offsets H até captura) |
| G-15 | Eventos sazonais (Kefra, invasão, BR) | `events` é reserva. | `wyd-core` | LCORE-20 | **fechada (2026-12-06)** — cinco decisões respondidas (Kefra + invasão + BR; agendamento por conteúdo/cron; recompensa item/EXP + anúncio global; BR variação de cena; estado durável) |
| G-16 | Forja/crafting | Sem `forja`/`craft`. | `wyd-core` / `wyd-sim` | LSIM-05 | **fechada (2026-12-06)** — cinco decisões respondidas (chance % por nível, falha perde materiais; custo ouro + itens, receita no content; bônus por nível +1..+10 por item base; coeficiente do conteúdo + formula_version; fixture com seed fixa) |
| G-17 | Gema e refino no inventário | Sem regra de gema. | `wyd-core` / `wyd-sim` | LSIM-06 | **fechada (2026-12-06)** — cinco decisões respondidas (taxa % por nível, falha degrada item; bônus empilhável até limite; custo ouro + gema consumida; interação com inventário e durabilidade; offsets H até captura) |
| G-18 | Ranking e cash shop | Portal tem páginas; sem requisito de cash/ranking. | `wyd-portal` | LAC-POR-10 | **fechada (2026-12-06)** — cinco decisões respondidas (ranking top N por recorte com cache 60s; moeda premium via provedor externo; entrega por pedido drenado com idempotência; estorno devolve saldo; tabelas portal.shop_catalog/order/premium_balance) |
| G-19 | Aceite de termos, atalho, bloqueio com cliente aberto | Fechada em 2026-12-06. | `wyd-launcher` | LLCH-06 | **fechada (2026-12-06)** — três decisões respondidas (aceite de termos entra, texto fornecido pelo dono; bloqueio com cliente aberto NÃO entra; atalho na área de trabalho entra) |
| G-20 | RNG de paridade (`rand()` MSVC) | `wyd-sim` sem RNG de paridade. | `wyd-sim` | LSIM-07 | **fechada (2026-12-06)** — cinco decisões respondidas (reimplementar byte a byte; ordem preservada; módulo no wyd-sim com exceção a LCORE-03; vetor de seeds; consumo via interface tipada) |

**Specs escritas e aceitas em 2026-12-07 (`V`).** As 20 páginas de funcionalidade existem no
repositório e estão `aceito`: `G-01`–`G-17` em
`planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/` (um arquivo por grupo), `G-18` em
`planejamento-0.1.0/wyd-portal/docs/specs/g-18-ranking-e-cash-shop.md`, `G-19` em
`planejamento-0.1.0/wyd-launcher/docs/specs/g-19-aceite-de-termos-e-atalho.md` e `G-20` em
`planejamento-0.1.0/wyd-sim/docs/specs/g-20-rng-de-paridade.md`. O que as linhas acima chamam de
"desbloqueio restante = spec `aceita`" está cumprido: falta captura/payload do cliente 7662 e o teste
de cada regra, não a página.

## 4. Decisões de qualidade, SOLID e teste

| ID | Pergunta | Descrição | Recomendação | Dono | Critério de pronto |
|---|---|---|---|---|---|
| Q-2 | Estender piso de cobertura a `core`, `sim`, `net`, `protocol`? | Piso bloqueante só no launcher hoje. | A | `wyd-ops` | job de cobertura por crate no CI |
| Q-3 | Uniformizar `#![deny(missing_docs)]` nos 10 crates? | Presente em 7 crates, ausente em `protocol`, `launcher`, `launcher-ui`. | A | `wyd-ops` | `cargo doc` com warning como erro |
| Q-4 | Fechar `events`/`persistence` no `wyd-core` (implementar ou remover)? | Módulos reserva com 1 linha. | **decidida (2026-12-14, opção A):** os dois viram porta com adaptador em memória; `observability` e `validation` saem do crate | `wyd-core` | decisão na §8.1 do plano de camadas; execução na `C0` |
| Q-5 | Adicionar teste de navegador (Playwright) no portal? | E2E F1–F11 sem Playwright e sem `npm test` com cobertura. | A | `wyd-portal` | E2E com navegador real |
| Q-6 | Medir complexidade e carga? | “Baixa complexidade” sem número. | A | `wyd-ops` | número publicado |
| Q-7 | `skills`/`quests` do core devem consumir `wyd-sim`? | Apenas `combat` foi corrigido em 2026-12-05. | A (como combat) | `wyd-core` + `wyd-sim` | dependência declarada + teste de mutação |

## 5. Decisões de documentação e limpeza

| ID | Pergunta | Descrição | Recomendação | Dono | Critério de pronto |
|---|---|---|---|---|---|
| L-3 | Padronizar coluna de contagem com data de medição? | `wyd-db` “(piloto)” não informa contagem. | A | `wyd-ops` | coluna uniforme |
| L-5 | Declarar escopo de “arquivos” por linha (19/43/5)? | Três medições com escopos distintos. | A | `wyd-ops` | escopo explícito |
| L-7 | Remedir `metricas.md` “9 páginas” → 13? | `find` = 13 com as duas páginas novas. | A | `wyd-ops` | remedir ao aceitar |

## 6. Decisões de captura e cliente

| ID | Pergunta | Descrição | Recomendação | Dono | Critério de pronto |
|---|---|---|---|---|---|
| LPRT-03/06 | Captura do cliente 7662 para provar handshake de fio? | Nenhum handshake provado por captura. | capturar | `wyd-client` + `wyd-protocol` | pacote capturado + golden |
| D-3 | Checksum rejeita por padrão? | fechada por `ADR-PRT-0002` (2026-12-06). | A com override | `wyd-protocol` | ADR + teste de recusa |
| D-4 | `lvdif` 2/3 entra na 0.1.0? | fechada por `ADR-SIM-0002` (2026-12-06). | A ou B, nunca C | `wyd-sim` + `wyd-db` | ADR aceito |
| D-5 | Launcher vira grupo `{core,ui}`? | fechada por `ADR-LCH-0002` (2026-12-06). | A (registrar) | `wyd-launcher` | ADR aceito |

## 7. Resumo de contagem de decisões abertas

- Arquitetura (ADRs): **0** decisões de governança abertas — `GOV-01`–`GOV-07` foram decididas em 2026-12-06 na pauta canônica; o índice tem **31 aceitos, 16 propostos e 1 rejeitado** (2026-12-07), e **um dos aceitos está superado**, porque os aceitos de 2026-12-06 sem implementação concluída voltaram a `proposto` com a issue de implementação aberta e o `ADR-OPS-0022` foi aceito em 2026-12-07
- Paridade de comportamento (OW): **0** abertas (OW-1..OW-7 fechados em 2026-12-06)
- Funcionalidade de jogo (G): **0** abertas (G-01..G-20 fechadas em 2026-12-06)
- Qualidade/SOLID/teste (Q): **0** abertas (Q-2..Q-7 fechadas)
- Documentação/limpeza (L): **0** abertas (L-3, L-5, L-7 fechadas)
- Captura/cliente: **0** decisões abertas (LPRT-03/06 autorizadas; prova de captura pendente)

**Materializados em 2026-12-06 (aprovados pelo dono):**
- ADR-OPS-0022 (mTLS no `admin → server`) → `aceito (2026-12-07)` em `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0022-mtls-no-transporte-do-controle.md` + índice; mTLS obrigatório sem flag, executado pela `FATIA-002` (#443).
- ADR-SRV-0003 → `aceito (2026-12-06)` em `wyd-docs/docs/sistemas/wyd-server/arquitetura/adr/adr-srv-0003-...md` + índice.
- ADR-POR-0002 → `aceito (2026-12-06)` em `wyd-docs/docs/sistemas/wyd-portal/arquitetura/adr/adr-por-0002-...md` + índice.
- ADR-PRT-0002 (OW-3/OW-4) → `aceito (2026-12-06)` em `wyd-docs/docs/sistemas/wyd-protocol/arquitetura/adr/adr-prt-0002-...md` + índice.
- ADR-SIM-0003 (OW-2/OW-7) → `aceito (2026-12-06)` em `wyd-docs/docs/sistemas/wyd-sim/arquitetura/adr/adr-sim-0003-rng-de-paridade.md` + índice.
- ADR-OPS-0015 (OW-5) → `aceito (2026-12-06)` e **superado no mesmo dia pelo `ADR-OPS-0019`** em `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0015-mtls-grpc-no-link-interno.md` + índice; a issue #413 foi fechada como `not planned` em 2026-12-06T20:25:23Z para registrar a superação.
- LCORE-06 (G-01 Guilda) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — seis decisões de escopo respondidas pelo dono (operações, cargos, fama, inatividade, payloads, tabelas).
- LCORE-07 (G-02 Guerra e castelo) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — seis decisões de escopo respondidas pelo dono (entra na 0.1.0; agenda fixa semanal; maior pontuação captura castelo; imposto em ouro; canal global; persistência durável).
- LCORE-08 (G-03 PK, chaos e penalidade de morte) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (flag PK manual/timeout; 3 faixas chaos; perda % EXP + drop item; chaos auto por disparidade, alvo pelo PK; valores H até captura).
- LCORE-09 (G-04 Party) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (até 8 membros, líder eleito; EXP por nível, drop individual; convite/aceite/saída livre; vida/posição no mini-mapa; MSG_Party* com offsets do legado).
- LCORE-10 (G-05 Chat) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (7 canais; raio por canal; mute/filtro básico + /gm; só trânsito; MSG_Chat* com offsets do legado).
- LCORE-12 (G-07 Baú/armazém) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (100 slots/personagem; acesso por personagem; mover in-game, portal read-only; tabela game.storage com migração no runner; offsets H até captura).
- LCORE-13 (G-08 Loja de NPC e diálogo) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (tabela game.npc_shop com reposição; margem 50%; texto no conteúdo; validação server-side atômica; MSG_Shop*/MSG_Dialog* com offsets do legado).
- LCORE-14 (G-09 Teleporte e portais) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (/tp com destinos fixos; custo em scroll; GM livre; comando + portal físico; validação de colisão).
- LCORE-15 (G-10 Colisão e pathfinding) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (grade por tile com altura; jogadores não colidem; A* por tile com custo medido; dados de colisão no content; paridade com cliente).
- LCORE-16 (G-11 Clima e ciclo dia/noite) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (entra na 0.1.0; só visual; ciclo 2h com transição 5min; relógio do servidor; iluminação/céu/efeitos).
- LCORE-17 (G-12 Buffs/debuffs/affects) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (duração/stacking/dispel; buff_bps na cadeia; aplicação por skill/item/clima; MSG_Affect* com offsets do legado; buffs persistem).
- LCORE-18 (G-13 Montaria) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (entra na 0.1.0; montaria usável em combate com status que altera números do jogador; item com durabilidade, morte desmonta; persiste com aparência por item; MSG_Mount* com offsets do legado).
- LCORE-19 (G-14 Fadas e familiares) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (fada e familiar sistemas separados; buff passivo + bônus de drop; 1 slot ativo; persiste + evolução por EXP/nível; offsets H até captura).
- LCORE-20 (G-15 Eventos) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` — cinco decisões respondidas pelo dono (Kefra + invasão + BR; agendamento por conteúdo/cron; recompensa item/EXP + anúncio global; BR variação de cena; estado durável).
- LSIM-05 (G-16 Forja/crafting) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-sim/lacunas.md` — cinco decisões respondidas pelo dono (chance % por nível, falha perde materiais; custo ouro + itens, receita no content; bônus por nível +1..+10 por item base; coeficiente do conteúdo + formula_version; fixture com seed fixa).
- LSIM-06 (G-17 Gema e refino) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-sim/lacunas.md` — cinco decisões respondidas pelo dono (taxa % por nível, falha degrada item; bônus empilhável até limite; custo ouro + gema consumida; interação com inventário e durabilidade; offsets H até captura).
- LAC-POR-10 (G-18 Ranking e cash shop) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-portal/lacunas.md` — cinco decisões respondidas pelo dono (ranking top N por recorte com cache 60s; moeda premium via provedor externo; entrega por pedido drenado com idempotência; estorno devolve saldo; tabelas portal.shop_catalog/order/premium_balance).
- LLCH-06 (G-19 Launcher) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-launcher/lacunas.md` — três decisões respondidas pelo dono (aceite de termos entra com texto do dono; bloqueio com cliente aberto NÃO entra; atalho na área de trabalho entra).
- LSIM-07 (G-20 RNG de paridade) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-sim/lacunas.md` — cinco decisões respondidas pelo dono (reimplementar byte a byte; ordem preservada; módulo no wyd-sim com exceção a LCORE-03; vetor de seeds; consumo via interface tipada).
- LCORE-11 (G-06 Trade) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md`.
- Q-2 (piso de cobertura) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-ops/docs/lacunas.md` (OPS-Q2, §4).
- Q-3 (`missing_docs`) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-ops/docs/lacunas.md` (OPS-Q3, §4).
- Q-4 (eventos fire-and-forget) → `fechada (2026-12-06)` em `planejamento-0.1.0/wyd-core/lacunas.md` (LCORE-21, §2).

**Materializados em 2026-12-06 (segunda rodada, aprovados pelo dono):**
- ADR-SRV-0002 → `aceito (2026-12-06)` (opção A: autoridade total + gate).
- ADR-DB-0003 → `aceito (2026-12-06)` (opção A: runner próprio).
- ADR-DB-0004 → `aceito (2026-12-06)` (opção B: validar só em CI).
- ADR-OPS-0013 → **rejeitado (2026-12-06)**: a divergência do `ADR-0028` não foi adotada como ADR aceito; o código permanece como está (`wyd-client/tools`, sem `apps/`).
- ADR-OPS-0014 → `aceito (2026-12-06)` (opção A: contrato formal).
- ADR-LCH-0002 → `aceito (2026-12-06)` (opção A: manter dois crates).
- ADR-LCH-0003 → `aceito (2026-12-06)` (opção A: Tauri v2).
- ADR-CORE-0002 → `aceito (2026-12-06)` (opção A: autoritativo no core).
- ADR-CORE-0003 → `aceito (2026-12-06)` (opção A: adotar).
- ADR-ADM-0002 → `aceito (2026-12-06)` (opção A: adotar).
- ADR-BOT-0002 → `aceito (2026-12-06)` (opção A: adotar).
- ADR-PRT-0002 → `aceito (2026-12-06)` (opção A: manual).
- ADR-SIM-0002 → `aceito (2026-12-06)` (opção A: ruleset legado isolado).

**Materializados em 2026-12-06 (terceira rodada, aprovados pelo dono):**
- OW-1 → fechado por `ADR-SRV-0003` (aceito 2026-12-06): dono único do estado, I/O fora do tick.
- OW-2 → fechado por `ADR-SIM-0003` (aceito 2026-12-06): RNG de paridade.
- OW-3 → fechado por `ADR-PRT-0002` (aceito 2026-12-06): layout por offset explícito.
- OW-4 → fechado por `ADR-PRT-0002` (aceito 2026-12-06): checksum não rejeitante por padrão, com override.
- OW-5 → fechado por `ADR-OPS-0015` (aceito 2026-12-06, superado por `ADR-OPS-0019`): HTTP interno com token; topologia final é codec binário custom + mTLS na transporte (`ADR-OPS-0019`).
- OW-6 → fechado por `ADR-POR-0002` (aceito 2026-12-06): web não escreve estado vivo.
- OW-7 → fechado por `ADR-DB-0003` (aceito 2026-12-06): runner próprio de migrations.
- Q-5 → fechado (2026-12-06): teste de navegador (Playwright) no portal (opção A).
- Q-6 → fechado (2026-12-06): medição de complexidade e carga (opção A).
- Q-7 → fechado (2026-12-06): skills/quests do core consomem `wyd-sim` (opção A).
- L-3 → fechado (2026-12-06): coluna de contagem com data de medição (opção A).
- L-5 → fechado (2026-12-06): escopo de "arquivos" por linha (opção A).
- L-7 → fechado (2026-12-06): remediação de `metricas.md` "9 páginas" → 13 (opção A).
- LPRT-03/06 → autorizada (2026-12-06): captura do cliente 7662 para provar handshake (opção "Capturar"); permanecem bloqueadas como prova até a captura e a segunda leitura.
- D-3 → fechado por `ADR-PRT-0002` (aceito 2026-12-06): checksum rejeita por padrão com override.
- D-4 → fechado por `ADR-SIM-0002` (aceito 2026-12-06): lvdif 2/3.
- D-5 → fechado por `ADR-LCH-0002` (aceito 2026-12-06): launcher como dois crates irmãos (registrado).

**Total aberto neste consolidado:** **8 itens** no índice da pauta canônica — **7 bloqueios de execução + `ORG-Q5`** (higiene); as 7 decisões `GOV-01`–`GOV-07` foram decididas em 2026-12-06 e `ORG-Q1`–`ORG-Q8` estão decididas ou executadas em 2026-12-07. G-01..G-20 estão fechadas e OW, Q, L e captura fechados/autorizados em 2026-12-06 (terceira rodada). **O índice tem 31 aceitos, 16 propostos e 1 rejeitado** (2026-12-07): os aceitos de 2026-12-06 sem implementação concluída voltaram a `proposto` com issue aberta — proposta de ADR não é decisão nova escondida, é a mesma decisão com a implementação pendente. Nenhuma pode ser fechada por agente sem "sim" do dono (`AGENTS.md` §5.8).

## Pauta de frescor — `ADR-POR-0002` (2026-12-06)

Gate de frescor: cada premissa "não existe código" leva o grep datado no próprio item. Medido em
2026-12-06 sobre `D:\dolorestec\wyd2` (branch de trabalho), com o código já alterado.

| ID | Pergunta aberta | Premissa medida (grep datado 2026-12-06) | Alternativas | Dono | Critério de pronto |
|---|---|---|---|---|---|
| POR-F1 | `GRANT` mínimo em `game.account`/`game.account_wallet` ao `wyd_portal` volta à mesa? | `grep -rn 'INSERT INTO game\.\|UPDATE game\.' wyd-portal/src --include='*.ts'` = **0**; a escrita do BFF saiu e o cadastro usa `POST /accounts` | (a) manter o comando no admin; (b) conceder `INSERT` ao portal e apagar a rota | `wyd-portal` + `wyd-db` | decisão do dono; `ddl-confirmado.md` §7 reescrito se (b) |
| POR-F2 | Função `SECURITY DEFINER` no `wyd-db` substitui a rota do admin? | `grep -rn 'SECURITY DEFINER' crates/wyd-db` = **0**; não existe função privilegiada hoje | (a) manter `POST /accounts`; (b) criar função e chamar by `SELECT` do portal | `wyd-db` + arquitetura | decisão do dono; função + auditoria + prova de fronteira se (b) |

O mecanismo em vigor (comando autorizado no `wyd-admin`) foi medido em 2026-12-06: `POST
/api/conta/personagens` com o papel `wyd_portal` devolve `201`, a conta nasce com `coin = 0`, e
`SET ROLE wyd_portal; INSERT INTO game.account` devolve `permission denied for schema game`.

## Itens já resolvidos (referência)

- Q-1: fórmula de dano duplicada — corrigido em 2026-12-05 (LCORE-05, opção A).
- L-1, L-2, L-4, L-6: contagens corrigidas em 2026-12-05.
- P0-1: `wyd-core` passou a consumir `wyd-sim` (dependência declarada + teste de mutação).
