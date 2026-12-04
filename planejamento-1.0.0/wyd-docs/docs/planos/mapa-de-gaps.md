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
não refaz censo. Totais de site e censo editorial têm dono único em `wyd-docs/wyd-docs-1.0.0.md` §9.1 e
não são repetidos aqui.

## 1. O que o planejamento cobre (a)

Cada linha cita a página que mediu o número; “autorais/total” é a árvore `docs/` do sistema e “planos”
e “roadmap” são as pastas `docs/planos/` e `docs/roadmap/`.

| Sistema | Autorais/total `docs` | Planos | Roadmap | Alvos e testes | Fonte medida |
|---|---:|---:|---:|---|---|
| `wyd-db` | 145 / 258 | 10 | 42 | 6 alvos, 36 integração (23 sistema + 13 contrato) + 63 lib | `wyd-db/docs/planos/metricas.md` |
| `wyd-ops` | 48 / 49 | 9 | 8 | 25 arquivos de teste Python (317 casos) e 1 Node (35 casos); 6 scripts `.mjs` | `wyd-ops/docs/planos/metricas.md`; casos em `wyd-ops/docs/planos/plano-de-testes.md` |
| `wyd-portal` | 25 / 26 | 2 | 13 | 0 testes; 4 pastas de teste vazias | `wyd-portal/docs/planos/metricas.md` |
| `wyd-admin` | 23 / 23 | 2 | 12 | 0 alvos, 4 unitários inline | `wyd-admin/docs/planos/metricas.md` |
| `wyd-protocol` | 9 / 9 | 2 | 12 | 3 alvos, 79 testes (57 lib + 10 golden + 8 hardening + 4 integração) | `wyd-protocol/docs/planos/metricas.md` |
| `wyd-client` | 20 / 21 | 2 | 6 | sem crate; 1 arquivo versionado | `wyd-client/docs/planos/metricas.md` |
| `wyd-core` | 17 / 18 | 2 | 7 | 0 alvos, 0 arquivos de teste | `wyd-core/docs/planos/metricas.md` |
| `wyd-server` | 15 / 16 | 3 | 6 | 0 alvos, 5 unitários inline | `wyd-server/docs/planos/metricas.md` |
| `wyd-bots` | 14 / 15 | 2 | 6 | 0 alvos, 0 arquivos de teste | `wyd-bots/docs/planos/metricas.md` |
| `wyd-launcher` | 14 / 15 | 2 | 6 | 6 alvos, 30 integração + 27 unitários | `wyd-launcher/docs/planos/metricas.md` |
| `wyd-net` | 14 / 15 | 2 | 7 | 0 alvos, 0 arquivos de teste | `wyd-net/docs/planos/metricas.md` |
| `wyd-sim` | 13 / 14 | 2 | 6 | 0 alvos, 0 arquivos de teste | `wyd-sim/docs/planos/metricas.md` |
| `wyd-docs` | 18 / 18 | 3 | 6 | 2 módulos de teste Python | `find wyd-docs/docs/sistemas/wyd-docs -name '*.md'`; [`metricas.md`](metricas.md) |

**O que ainda não está planejado ou está em execução:** os 13 sistemas têm dashboard, `docs/` e
`lacunas.md`; o aceite página a página continua pendente fora do `wyd-db`. O censo por estado, com as
exceções editoriais, é o de `wyd-docs/wyd-docs-1.0.0.md` §9.1 e não é repetido aqui. Planejamento em
execução: `wyd-db` (aceite página a página; cobertura de capacidade em **20** cobertas, medida em
2026-11-27) e `wyd-launcher` (distribuição congelada).

## 2. Distância entre plano e código (b)

Classificação por evidência; “esqueleto” = módulo reservado sem função pública de domínio.

| Sistema | Classe | Evidência medida (`V`, 2026-11-29) |
|---|---|---|
| `wyd-db` | implementado | 34 `.rs` em `crates/wyd-db/src`, 28 `.sql` com 109 `CREATE TABLE`, 6 alvos, 36 testes de integração e 63 na lib |
| `wyd-launcher` | implementado | 5 `.rs` em `crates/wyd-launcher/src`, 12 arquivos de teste, 30 testes de integração e 27 unitários |
| `wyd-ops` | automação implementada | 6 `.mjs` em `wyd-ops/scripts`, 25 arquivos de teste Python (317 casos) e 1 Node (35 casos), 7 actions, 6 workflows |
| `wyd-docs` | site implementado | `wyd-ops/src/wyd_ops/docs/build.py`, `wyd-ops/src/wyd_ops/gate/checks/` (16 verificadores), 2 módulos de teste Python |
| `wyd-server` | esqueleto com saúde | 12 `.rs`; 5 `pub fn`; `/health` e `/ready` em `src/health/mod.rs` |
| `wyd-admin` | esqueleto com saúde | 8 `.rs`; 5 `pub fn`; `/health` e `/ready` em `src/http/mod.rs` |
| `wyd-protocol` | codec implementado, sem prova de captura | 24 `.rs` em `src`; 35 `pub fn`; 3 alvos `[[test]]`; 79 testes; 198 opcodes e 23 layouts |
| `wyd-net` | esqueleto puro | 10 `.rs`; 0 `pub fn`; 0 alvos |
| `wyd-core` | esqueleto puro | 10 `.rs`; 0 `pub fn`; 0 alvos |
| `wyd-sim` | esqueleto puro | 9 `.rs`; 0 `pub fn`; 0 alvos |
| `wyd-bots` | esqueleto puro | 8 `.rs`; 0 `pub fn`; 0 alvos |
| `wyd-portal` | esqueleto de site | 10 arquivos em `wyd-portal/src` (1 página Next + pastas `.gitkeep`); sem `npm test` |
| `wyd-client` | sem crate | `crates/wyd-client` ausente; 1 arquivo versionado (`wyd-client/tools/.gitkeep`) |

Fora dos 13 sistemas de planejamento, `crates/wyd-ops-signer` tem comportamento (2 `.rs`, 7 testes:
4 na lib e 3 no bin) e é a dependência de assinatura do launcher; é um componente do `wyd-ops`, não um
14º sistema com inventário próprio.

Comandos usados na tabela: `find crates/wyd-<s>/src -name '*.rs' | wc -l`,
`grep -rho 'pub fn ' crates/wyd-<s>/src | wc -l`,
`find crates/wyd-<s>/tests -type f | wc -l`,
`grep -c '\[\[test\]\]' crates/wyd-<s>/Cargo.toml`,
`find wyd-portal/src -type f | wc -l` e `git ls-files wyd-client | wc -l`.

## 3. Bloqueios e obstáculos (c)

| Bloqueio | Sistemas | Evidência | Dono |
|---|---|---|---|
| crate ou alvo de teste inexistente | `admin`, `bots`, `core`, `net`, `server`, `sim` | `crates/wyd-<s>/tests/` vazio; 0 `[[test]]` (medido em 2026-11-29) | equipe de cada sistema |
| suíte de site sem `npm test` nem cobertura | `portal` | `wyd-portal/package.json` só tem `dev`, `build`, `start` | equipe do `wyd-portal` |
| cliente sem crate, `ECAP` e CLI | `client` | `test -d crates/wyd-client` falha; `lacunas.md` §2 | produto + arquitetura |
| captura de fio inexistente | `protocol`, `server`, `client` | `LPRT-03`/`LPRT-06` bloqueadas como prova | pesquisa + arquitetura |
| seed de desenvolvimento ausente | `db`, `server` | `seeds/dev.sql` não existe; 6 seeds bloqueados | arquitetura + curadoria |
| dependência entre sistemas | `net` → `core` → `server`; `db` serve `server`/`portal`/`admin` | grafo em `wyd-1.0.0.md` §7 | arquitetura |
| hospedagem de produção não provisionada | `ops` | `OPS-04` bloqueada em `wyd-ops/docs/lacunas.md` §2 | produto + `wyd-ops` |
| medição de volume e latência | `db` | `M20`; `retencao-e-capacidade.md` sem número | arquitetura |
| páginas `proposto` esperando aceite | todos fora do `db` | censo por estado em `wyd-docs/wyd-docs-1.0.0.md` §9.1; aceite página a página pendente | dono de cada sistema |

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
| leiaute de fio do `wyd-protocol` e fatias `WYDPRT-0.1.0`–`1.0.0` (#172–#181) | captura de fio S7 inexistente — nenhum byte de cliente foi medido | `wyd-protocol/lacunas.md` §2 (`LPRT-03`/`LPRT-06`) |
| peer A1 (#321, `estado/bloqueada` na API, 2026-12-04) | ECAP, CLI e peer existem; falta operar com o cliente 7662 e a segunda leitura de QA. O modelo de segunda leitura e o checklist da A1 saíram no PR #360 (squash `88de6768`, 2026-12-04), que é documentação: **a captura A1 continua pendente** | `LCLI-03`; `capture.wydcap` com `complete=true` |
| `wyd-net` F1–F4 (#150–#153) e composição de canal do `wyd-server` F1 (#183) | dependem do fio do `wyd-protocol` | `wyd-1.0.0.md` §7 (grafo) |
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
| dado de origem dos 6 seeds | `db` | arquitetura + curadoria | `riscos.md` `R-6` |
| `A11` (charset do login) | `server` | frente `wyd-server` | `wyd-db/lacunas.md` §2 |
| `LNET-01` (limites e timeout) | `net` | arquitetura + frente `wyd-net` | `wyd-net/lacunas.md` §2 |
| `LBOT-03` (limiar de carga) | `bots` | QA + `wyd-ops` | `wyd-bots/lacunas.md` §2 |
| evidência de `LCLI-03`/`LCLI-05` | `client` | Lucas Cantarelli / produto | `wyd-client/lacunas.md` §2 |
| `OPS-04` e `OPS-03.5` (produção e deploy) | `ops` | produto + arquitetura + `wyd-ops` | `wyd-ops/docs/lacunas.md` §2 |
| aceite página a página | todos | dono de cada sistema | `pendencias-de-fechamento.md` e `lacunas.md` |

## 5. O que esta página não faz

- Não decide frente, escopo, aceite ou lacuna; não altera `board`, fatia ou roadmap.
- Não mede produção, tráfego, latência ou custo.
- Não é dona de total de site nem de censo editorial: isso é de `wyd-docs/wyd-docs-1.0.0.md` §9.1 e
  do gate.
