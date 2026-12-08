> Pergunta: "para cada sistema `wyd-*`, o que o plano cobre, o que o código entrega, o que bloqueia e o que ainda depende do dono?"
> Público: dono do produto, arquitetura, `wyd-ops` e equipes dos sistemas
> Dono: `wyd-docs` (mapa); cada sistema é dono das métricas e do estado que esta página cita
> Base: `docs/planos/metricas.md` de cada sistema; `docs/planos/plano-de-testes.md`; `lacunas.md`; árvore viva do repositório em 2026-12-04
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-29); revisão de 2026-12-04

# Mapa de gaps — planejamento × código dos sistemas `wyd-*`

Esta página cruza quatro coisas por sistema: (a) o que o planejamento cobre e o que ainda não cobre,
(b) a distância entre plano e código, (c) os bloqueios concretos e (d) as decisões que faltam, separadas
das já tomadas. Ela **não decide** nada, não abre frente nem fatia e não substitui `metricas.md`,
`plano-de-testes.md` ou `lacunas.md` de cada sistema.

**Marcas:** `V` = medido em 2026-12-04 com o comando citado; `(inferência)` = leitura desta revisão.
Os números de páginas vêm das páginas `metricas.md` de cada sistema, remedidas em 2026-12-04; esta página
não refaz censo. Totais de site e censo editorial têm dono único em `wyd-docs/wyd-docs-0.1.0.md` §9.1 e
não são repetidos aqui.

## 0. Dashboard de métricas (2026-12-06)

Visão consolidada de lacunas, recursos e funcionalidades. Fontes: `*/lacunas.md`, `wyd-db/docs/planos/metricas.md`,
`wyd-0.1.0.md` §1.5 e §6.1, `wyd-docs/wyd-docs-0.1.0.md` §9.1. Números medidos (`V`) onde há comando;
"não medido" onde o catálogo não existe.

### 0.1 Lacunas (12 sistemas com `lacunas.md`)

| Indicador | Valor | % |
|---|---:|---:|
| Total de lacunas | 144 | 100% |
| Fechadas | 118 | 81,9% |
| Bloqueadas | 26 | 18,1% |
| Propostas | 0 | 0% |

### 0.2 Recursos (wyd-db piloto)

| Recurso | Feito | Total | % |
|---|---:|---:|---:|
| Migrations (arquivos) | 28 | 34 | 82,4% |
| Tabelas com DDL fechado | 109 | 109 | 100% |
| Capacidades cobertas | 27 | 39 | 69,2% |
| Páginas de tabela (manuais) | 109 | 109 | 100% |
| Seeds | 0 | 6 | 0% (bloqueados) |

### 0.3 Sistemas por classe de implementação

| Classe | Sistemas | % do total (13) |
|---|---|---:|
| Implementado (comportamento) | `wyd-db`, `wyd-launcher`, `wyd-admin`, `wyd-portal` | 30,8% |
| Automação implementada | `wyd-ops`, `wyd-docs` | 15,4% |
| Esqueleto operacional | `wyd-server`, `wyd-protocol`, `wyd-net`, `wyd-core`, `wyd-sim`, `wyd-bots` | 46,2% |
| Sem crate próprio | `wyd-client` | 7,7% |

### 0.4 Funcionalidades

| Indicador | Valor |
|---|---|
| Funcionalidades no catálogo | não medido (catálogo não existe — `wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7) |
| Cobertura funcional | meta 100%, não medida |
| Gap IDs principais | `LPRT-03`, `LPRT-06` (fio), `LCLI-03` (captura), `LNET-01` (limites), `LBOT-03` (limiar), `LSIM-01..03` (fórmula), `OPS-04` (produção), `LAC-POR-09/10` (custódia admin) |

### 0.5 Decisões que exigem aprovação do dono

Lista consolidada em `planejamento-0.1.0/wyd-0.1.0.md` §6.1 e `wyd-ops/docs/pauta-de-decisoes-pendentes.md`:
`Q-DP-2`, `CAP-08`, seeds (dado de origem), `A11`, `LNET-01`, `LBOT-03`, evidência de `LCLI-03/05`,
`OPS-04`, `OPS-03.5`, aceite página a página, e as decisões `proposto`/`bloqueada` listadas nos
`lacunas.md` de cada sistema.

---

## 1. O que o planejamento cobre (a)

Cada linha cita a página que mediu o número; “autorais/total” é a árvore `docs/` do sistema e “planos”
e “roadmap” são as pastas `docs/planos/` e `docs/roadmap/`. No `wyd-db`, o dono soma a essa árvore
`planejamento-0.1.0/wyd-db/docs/` (comando em `metricas.md`).

| Sistema | Autorais/total `docs` | Planos | Roadmap | Alvos e testes | Fonte medida |
|---|---:|---:|---:|---|---|
| `wyd-db` | 147 / 260 | 10 | 42 | 10 alvos `[[test]]`; 97 na lib e 13 de contrato sem banco (2026-12-04); alvos PG exigem banco | `wyd-db/docs/planos/metricas.md` |
| `wyd-ops` | 48 / 49 | 9 | 8 | 28 arquivos de teste Python (351 casos) e 2 Node (40 casos); 6 scripts `.mjs` | `wyd-ops/docs/planos/metricas.md`; casos em `wyd-ops/docs/planos/plano-de-testes.md` |
| `wyd-portal` | 8 / 8 | 2 | 13 | 2 arquivos de E2E (`F1–F11` verde em 2026-12-04); `acessibilidade/`, `contrato/` e `integracao/` vazias | `wyd-portal/docs/planos/metricas.md` |
| `wyd-admin` | 9 / 9 | 3 | 12 | 6 alvos PostgreSQL (76 cenários) + 108 testes inline | `wyd-admin/docs/planos/metricas.md` |
| `wyd-protocol` | 9 / 9 | 2 | 12 | 3 alvos, 79 testes (57 lib + 10 golden + 8 hardening + 4 integração) | `wyd-protocol/docs/planos/metricas.md` |
| `wyd-client` | 20 / 21 | 2 | 6 | sem crate; 1 arquivo versionado | `wyd-client/docs/planos/metricas.md` |
| `wyd-core` | 17 / 18 | 2 | 7 | 0 `[[test]]`, 3 arquivos de teste (20 blocos inline) | `wyd-core/docs/planos/metricas.md` |
| `wyd-server` | 15 / 16 | 3 | 6 | 0 `[[test]]`, 8 arquivos de teste (42 blocos inline) | `wyd-server/docs/planos/metricas.md` |
| `wyd-bots` | 14 / 15 | 2 | 6 | 0 `[[test]]`, 2 arquivos de teste (14 blocos inline) | `wyd-bots/docs/planos/metricas.md` |
| `wyd-launcher` | 14 / 15 | 2 | 6 | 0 `[[test]]`, 10 arquivos (47 integração + 40 unitários) | `wyd-launcher/docs/planos/metricas.md` |
| `wyd-net` | 6 / 6 | 2 | 7 | 0 `[[test]]`, 2 arquivos de teste (19 blocos inline) | `wyd-net/docs/planos/metricas.md` |
| `wyd-sim` | 13 / 14 | 2 | 6 | 0 `[[test]]`, 2 arquivos de teste (18 blocos inline) | `wyd-sim/docs/planos/metricas.md` |
| `wyd-docs` | 8 / 8 | 3 | 6 | 2 módulos de teste Python | `find wyd-docs/docs/sistemas/wyd-docs -name '*.md'`; [`metricas.md`](metricas.md) |

**O que ainda não está planejado ou está em execução:** os 13 sistemas têm dashboard, `docs/` e
`lacunas.md`; o aceite página a página continua pendente fora do `wyd-db`. O censo por estado, com as
exceções editoriais, é o de `wyd-docs/wyd-docs-0.1.0.md` §9.1 e não é repetido aqui. Planejamento em
execução: `wyd-db` (aceite página a página; cobertura de capacidade em **20** cobertas, medida em
2026-11-27) e `wyd-launcher` (distribuição congelada).

## 2. Distância entre plano e código (b)

Classificação por evidência; “esqueleto” = módulo reservado sem função pública de domínio.

| Sistema | Classe | Evidência medida nos `metricas.md` de cada sistema (`V`, 2026-12-04) |
|---|---|---|
| `wyd-db` | implementado | 48 `.rs` em `crates/wyd-db/src`, 35 `.sql` com 109 `CREATE TABLE`, 10 alvos, 97 na lib e 13 de contrato sem banco (2026-12-04) |
| `wyd-launcher` | implementado | 12 `.rs` em `crates/wyd-launcher/src` (medido em 2026-12-05), 10 arquivos de teste, 47 testes de integração e 40 unitários |
| `wyd-ops` | automação implementada | 6 `.mjs` em `wyd-ops/scripts`, 28 arquivos de teste Python (351 casos) e 2 Node (40 casos), 7 actions, 7 workflows |
| `wyd-docs` | site implementado | `wyd-ops/src/wyd_ops/docs/build.py`, `wyd-ops/src/wyd_ops/gate/checks/` (16 verificadores), 2 módulos de teste Python |
| `wyd-server` | esqueleto operacional com harness de captura | 19 `.rs`; 60 `pub fn`; 8 arquivos de teste (42 blocos inline); `/health`, `/ready`, `POST /internal/v1/control`, `ECAP` e peer A1; **sem login de jogo** (`V`, 2026-12-04) |
| `wyd-admin` | implementado | 33 `.rs`; 108 testes na lib; 6 alvos e 76 cenários PostgreSQL (`V`, 2026-12-04) |
| `wyd-protocol` | codec implementado, sem prova de captura | 24 `.rs` em `src`; 35 `pub fn`; 3 alvos `[[test]]`; 79 testes; 198 opcodes e 23 layouts |
| `wyd-net` | transporte implementado, sem fio real | 11 `.rs`; 41 `pub fn`; 2 arquivos de teste (19 blocos inline) (`V`, 2026-12-04) |
| `wyd-core` | regras puras parciais | 13 `.rs`; 44 `pub fn`; 3 arquivos (18 blocos inline); sem guilda, guerra, inventário, loja ou NPC, e `events`/`persistence` são reservas de 1 linha (`V`, 2026-12-04); a fórmula de dano **não é mais duplicada**: o crate declara `wyd-sim` e reexporta fórmula e aritmética (`V`, 2026-12-05; `LCORE-05` e `planejamento-0.1.0/wyd-core/docs/planos/duplicacao-da-formula-de-dano.md`) |
| `wyd-sim` | fórmulas puras implementadas | 12 `.rs`; 21 `pub fn`; 2 arquivos (18 blocos inline) (`V`, 2026-12-04) |
| `wyd-bots` | QA de processo | 9 `.rs`; 15 `pub fn`; 2 arquivos (14 blocos inline); sonda HTTP `/health`, **não** cliente de jogo (`V`, 2026-12-04) |
| `wyd-portal` | site implementado | 76 arquivos em `wyd-portal/src`; 19 páginas; 22 rotas; E2E F1–F11 verde contra PostgreSQL em 2026-12-04, sem navegador (`V`) |
| `wyd-client` | sem crate próprio | `crates/wyd-client` ausente; CLI `wyd-captura` em `wyd-client/tools` com 32 testes; binário do cliente fora do git (`V`, 2026-12-04) |

O crate `crates/wyd-ops-signer` foi **removido em 2026-12-04** com a execução do workspace único: era a
dependência de assinatura do launcher num segundo manifesto e num segundo lock, sem canonização própria.
A assinatura do manifesto é produzida pelo binário `crates/wyd-launcher/src/bin/wyd-manifest-sign.rs`, chamado pelo job `manifesto-assinado` do `.github/workflows/release.yml`; a lacuna `LLCH-05` fechou em 2026-12-05, com a rotação em `planejamento-0.1.0/wyd-launcher/docs/specs/manifesto-e-patch.md` §3.2.

Comandos usados na tabela: `find crates/wyd-<s>/src -name '*.rs' | wc -l`,
`grep -rho 'pub fn ' crates/wyd-<s>/src | wc -l`,
`find crates/wyd-<s>/tests -type f | wc -l`,
`grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-<s>/src | wc -l`,
`grep -c '\[\[test\]\]' crates/wyd-<s>/Cargo.toml`,
`find wyd-portal/src -type f | wc -l` e `git ls-files wyd-client | wc -l`.

## 3. Bloqueios e obstáculos (c)

| Bloqueio | Sistemas | Evidência | Dono |
|---|---|---|---|
| nenhum teste atravessa o fio do cliente | `protocol`, `net`, `server`, `bots` | `LPRT-03`/EPROD; sem login, nenhum teste de jogo é possível (2026-12-04) | equipe de cada sistema |
| suíte de site sem navegador e sem cobertura de linha | `portal` | `package.json` tem `test:e2e`/`test:e2e:planejamento`, mas não há Playwright nem `npm test` com cobertura | equipe do `wyd-portal` |
| cliente sem crate próprio e captura A1 não executada | `client` | `test -d crates/wyd-client` falha; CLI e ECAP existem; `LCLI-03` aguarda operador | produto + arquitetura |
| captura de fio inexistente | `protocol`, `server`, `client` | `LPRT-03`/`LPRT-06` bloqueadas como prova | pesquisa + arquitetura |
| seed de desenvolvimento ausente | `db`, `server` | `seeds/dev.sql` não existe; os 6 seeds de conteúdo foram aplicados em 2026-12-03 | arquitetura + curadoria |
| dependência entre sistemas | `net` → `core` → `server`; `db` serve `server`/`portal`/`admin` | grafo em `wyd-0.1.0.md` §7 | arquitetura |
| hospedagem de produção não provisionada | `ops` | `OPS-04` bloqueada em `wyd-ops/docs/lacunas.md` §2 | produto + `wyd-ops` |
| medição de volume e latência | `db` | `M20`; `retencao-e-capacidade.md` sem número | arquitetura |
| páginas `proposto` esperando aceite | todos fora do `db` | censo por estado em `wyd-docs/wyd-docs-0.1.0.md` §9.1; aceite página a página pendente | dono de cada sistema |

### 3.1 Entregas de 2026-12-02/04 e bloqueios que restam

Registro do que saiu do papel **sem depender de captura do cliente** e do que continua parado. Toda
linha desta tabela é `V` (PR mergeado em `develop`); o que não fecha, aponta o bloqueio nomeado em
§3. Fonte: PRs #309–#314, #358, #357 e #360.

| PR | Sistema | Entrega | Prova |
|---|---|---|---|
| #309 | `wyd-server` | endpoint de status `serv00.htm` (`render_status_body`, `online_por_canal`) e sonda UDP (`eco_udp`, `SONDA_UDP`), conforme `deprecated/docs/cliente/formatos.md` §4.1 | 8 testes (4 lib + 4 contrato) |
| #310 | `wyd-launcher` | formato `serverlist.bin` (7040 B, ofuscação por célula) e `sn.bin` (143 B): `build`/`decode`/`filled`/`parse_sn`/`build_sn`/`channel_row_count` | 5 testes |
| #311 | `wyd-server` | rota `/serv00.htm` consome `status::render_status_body`; `Resposta.corpo` vira `String` | 3 testes de integração |
| #312 | `wyd-launcher` | integração do formato (roundtrip, rejeição) + paridade local contra o `serverlist.bin` capturado | 4 testes + 1 ignorado |
| #313 | `AGENTS.md` | §4 reflete `/serv00.htm` e o formato do `wyd-launcher` | texto |
| #314 | `wyd-ops` | gate `skills` exige a seção `## Skills carregadas` no template de PR (6 campos) | 2 testes |
| #358 | `wyd-protocol` | lote #342–#356: `FrameBuffer`, `split_frame_exact`, `inspect_exact`, `Header::decode_checked`, `ChecksumOutcome`, `WirePayload::decode_checked`, `Opcode::accepts`, `ported_opcodes` e `ErrorClass` | 79 testes; alvo `hardening_codec` |
| #357 | `wyd-protocol` | documentação do codec, da fila e das contagens alinhada ao estado de 2026-12-04 | `make gate-fast` |
| #360 | `wyd-client` | modelo de segunda leitura de QA e checklist da A1, em `docs/specs/pacote-de-decisao-captura-a1.md` e `docs/planos/roteiro-manual-de-captura-a1.md`; nenhuma captura foi executada | squash `88de6768`, 2026-12-04 |

**O que continua bloqueado, e por qual bloqueio:**

| Item | Bloqueio | Evidência |
|---|---|---|
| leiaute de fio do `wyd-protocol` e fatias `WYDPRT-0.1.0`–`0.1.0` (#172–#181) | captura de fio S7 inexistente — nenhum byte de cliente foi medido | `wyd-protocol/lacunas.md` §2 (`LPRT-03`/`LPRT-06`) |
| peer A1 (#321, `estado/bloqueada` na API, 2026-12-04) | ECAP, CLI e peer existem; falta operar com o cliente 7662 e a segunda leitura de QA. O modelo de segunda leitura e o checklist da A1 saíram no PR #360 (squash `88de6768`, 2026-12-04), que é documentação: **a captura A1 continua pendente** | `LCLI-03`; `capture.wydcap` com `complete=true` |
| `wyd-net` F1–F4 (#150–#153) e composição de canal do `wyd-server` F1 (#183) | dependem do fio do `wyd-protocol` | `wyd-0.1.0.md` §7 (grafo) |
| contagens reais por canal no `/serv00.htm` | dependem de sessão/canal (`wyd-net`) | este mapa §3 |
| `wyd-sim` F1–F3 (#187–#189) e combate do `wyd-core` F2 (#138) | dependem de curadoria/seeds que fixam fórmulas | `wyd-sim/lacunas.md` §2 (`LSIM-01`–`LSIM-03`) |
| seeds #192–#197 (`wyd-db`) | dado de origem sob curadoria — não inventável | `wyd-db/docs/planos/riscos.md` `R-6` |
| `LCLI-05` (#199) e evidência de `LCLI-03` | captura manual do cliente 7662 (WYD.exe elevado) | `wyd-client/lacunas.md` §2 |
| #294 (reconciliar `main` com `develop`) | decisão do dono | `wyd-ops/docs/lacunas.md` §2 |
| #144 (publicação e redirect do `wyd-docs`) | adiado por decisão do dono (2026-12-02) | página `WYDDOC-F3` |

## 4. Decisões (d)

### Já decididas (não reabrir aqui)

| Decisão | Data | Onde |
|---|---|---|
| `D-01` = A (foco no `wyd-db`) | 2026-11-24 | `wyd-ops/docs/prioridade-do-projeto.md` §0.1 |
| `D-05` = A (workspace/toolchain) | 2026-11-25 | `wyd-ops/dossie-d-05.md` |
| `LPRT-03`/`LPRT-06` (política de fio) | 2026-11-25 | `wyd-protocol/lacunas.md` §2 |
| `LCLI-02`, `LCLI-03`, `LCLI-05` (opção A) | 2026-11-25 | `wyd-client/lacunas.md` §2 |
| `M21` (escopo do portal) | 2026-11-20 | `wyd-db/lacunas.md` §2 |
| `A20` (MFA para staff) | 2026-11-18 | `wyd-db/lacunas.md` §2 |
| `LSIM-01`–`LSIM-03` (fórmula e vetores) | 2026-11-23 | `wyd-sim/lacunas.md` §2 |
| `Q-BOT-3` (política de limiar) | 2026-11-23 | `wyd-bots/lacunas.md` §2 |

### Pendentes — dependem do dono, não desta página

| Pendência | Sistema | Dono indicado | Evidência |
|---|---|---|---|
| `Q-DP-2/validação` (parecer jurídico) | `db` | jurídico | `wyd-db/docs/index.md` |
| `CAP-08` não executável (terceiro) | `db` | produto | `wyd-db/docs/planos/riscos.md` `R-7` |
| dado de origem dos 6 seeds | `db` | fechado em 2026-12-03 (fonte `wyd_legacy` reconferida, diferença nomeada em cada arquivo) | `riscos.md` `R-6`; `sistema_pg` (`seeds_pg`) |
| `A11` (charset do login) | `server` | frente `wyd-server` | `wyd-db/lacunas.md` §2 |
| `LNET-01` (limites e timeout) | `net` | arquitetura + frente `wyd-net` | `wyd-net/lacunas.md` §2 |
| `LBOT-03` (limiar de carga) | `bots` | QA + `wyd-ops` | `wyd-bots/lacunas.md` §2 |
| evidência de `LCLI-03`/`LCLI-05` | `client` | Lucas Cantarelli / produto | `wyd-client/lacunas.md` §2 |
| `OPS-04` e `OPS-03.5` (produção e deploy) | `ops` | produto + arquitetura + `wyd-ops` | `wyd-ops/docs/lacunas.md` §2 |
| aceite página a página | todos | dono de cada sistema | `pendencias-de-fechamento.md` e `lacunas.md` |

## 5. O que esta página não faz

- Não decide frente, escopo, aceite ou lacuna; não altera `board`, fatia ou roadmap.
- Não mede produção, tráfego, latência ou custo.
- Não é dona de total de site nem de censo editorial: isso é de `wyd-docs/wyd-docs-0.1.0.md` §9.1 e
  do gate.
