# WYD 0.1.0 — panorama e plano de execução

> **Marco atual:** `0.1.0` (stage 0). **Alvo:** `1.0.0` (jogo completo).
>
> **Escopo do marco (2026-12-06; revisão de 2026-12-27):** produção, VPS, contrato, backup e deploy de
> produção ficam **fora** da `0.1.0`; o `ADR-OPS-0002` vale a partir da `1.1.0`. O que a `0.1.0` entrega é o
> loop jogável completo (NPCs, lojas, combate, progressão, itens, skills, classes/linhagens e a quest
> Campo de Treinamento, em frentes ordenadas — [`GAP_INVENTORY.md`](GAP_INVENTORY.md) §Revisão de
> 2026-12-27) e a operação local/homologação, não um ambiente publicado.

> **Estado: plano de trabalho, não decisão aprovada.** Este documento é o painel único do projeto
> inteiro: o que existe, o que está medido, em que ordem o planejamento avança e qual é a verificação de
> cada etapa — inclusive a verificação de cobertura funcional que fecha a `0.1.0` (§4.2). Ele **não**
> substitui o plano diretor de nenhum sistema e **não** decide arquitetura.
>
> Medido em **2026-11-19**. Toda contagem traz a fonte; número sem fonte é `H`.
>
> **Alvo declarado pelo dono em 2026-11-20:** a `1.0.0` é o **jogo completo** — todos os sistemas e
> funcionalidades do jogo oficial funcionando —, e o critério de saída é **cobertura funcional de
> 100%** (§4.2). O número de cobertura é medido em §1.5; nenhum total de funcionalidade é estimado
> aqui.

---

## 0. Como ler

| Se você quer… | Vá para |
|---|---|
| saber o que está pronto e o que não está | §1 |
| saber quanto do jogo já funciona | §1.5 |
| saber o que já foi decidido e o que está aberto | §2 |
| ver contradições que precisam de decisão do time | §3 |
| saber a ordem de execução e a verificação de cada fase | §4 |
| saber o que este plano não decide | §5 |
| saber o que fazer em seguida, por ganho ÷ esforço | §6 |
| saber a ordem de execução, os bloqueios e o mapa da captura | [`wyd-ops/docs/planos/planejamento-do-projeto.md`](wyd-ops/docs/planos/planejamento-do-projeto.md) |
| saber quem decide o quê, o que já pode ser ligado e em que ordem | §7 |
| saber onde cada artefato mora e qual sistema é dono dele | §8 |

---

## 1. Estado medido (recontado em 2026-11-29)

### 1.1 Por sistema

Esta tabela resume o estado de cada sistema no planejamento e **não repete contagem de documentos**: a contagem vigente de cada sistema é a de §1.1.1. As duas seções não disputam o mesmo número.

| Sistema | Estado | Evidência |
|---|---|---|
| `wyd-db` | piloto concluído (`W0`–`W5`, `B0`–`B5`; `V`, 2026-12-23): **43 de 43** migrations escritas (`0001`–`0043`, sem seeds) e **43** `.sql`, com o ledger em 43, `SCHEMA_VERSION = 43`, `content_version = 8`, 111 tabelas, 7 seeds fora da série em `crates/wyd-db/seeds/` (a aplicação do zero em PostgreSQL 17 descartável foi medida em 2026-12-23 com 40 `SCHEMA_VERSION = 43`; recontagem de arquivos/tabelas/constante em 2026-12-31) e 149 `.rs` em `src/`; **13 de 13** em `specs/`, matriz `CAP-nn` de **39** capacidades; dicionário **completo** (110 páginas de tabela); `A11`, `A20` e `M21` seguem externas | `GAP_INVENTORY.md`; `wyd-db/lacunas.md` §1 e §11, 2026-12-23 |
| `wyd-protocol` | implementado (`P0`–`P5` executadas e gerador versionado `LPRT-16` entregue em 2026-12-17): **40 `.rs` em `src/`** (6440 linhas; 37 da biblioteca e 3 do comando gerador), 10 `.rs` de teste, 3 alvos e **111 testes verdes**; 28 layouts portados de 198 opcodes; 20 lacunas fechadas (**0 abertas**; `LPRT-03`/`LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro); capturas reais executadas em 2026-12-20/21 (6 completas, 0 aceitas); golden segue pendente (0 de 5 famílias; falta segunda leitura independente) | `GAP_INVENTORY.md`; `wyd-protocol/lacunas.md`, 2026-12-17 |
| `wyd-docs` | plano diretor e lacunas + site implementado (Zensical desde 2026-12-06); 5 páginas em `docs/`; proposta da verificação de aceite em 2026-11-23 | `find planejamento-0.1.0/wyd-docs -name '*.md'`, 2026-11-23 |
| `wyd-portal` | implementado (`P0`–`P7` concluídos em 2026-12-12/14; `V`, 2026-12-18): 19 páginas Next.js, 23 rotas de API, 129 arquivos em `src/`, 22 em `tests/` (13 E2E); **33 `RF-POR`**, 11 `RNF-POR`; **0 lacunas abertas** (10 fechadas); clientes HTTP de saída com prazos e teto de corpo desde 2026-12-18 (`lacunas.md` §Revisão de 2026-12-18); `A20`/`M21` seguem `EXT` e `G-18` (cash shop) depende de provedor externo | `GAP_INVENTORY.md`; `wyd-portal/lacunas.md` §1, 2026-12-18 |
| `wyd-admin` | implementado (`P0`–`P6` concluídos em 2026-12-12; `V`, 2026-12-17): **125 `.rs`** em `src/` (12.967 linhas; maior 281), 29 arquivos de teste, 0 chamadas `sqlx::query*` em `src/`; **15 `RF-ADM`**, 10 fatias; zero lacunas bloqueadas | `GAP_INVENTORY.md`; `wyd-admin/lacunas.md` §1, 2026-12-17 |
| `wyd-ops` | plano diretor e `lacunas.md` com **7 `RF-OPS` + 5 `RNF-OPS`**, 6 fatias e dashboard; `OPS-04` segue bloqueada e `OPS-05` fechada em 2026-11-26; só Dockerfiles e `scripts/`, sem CLI da ferramenta nem perfil de Compose de verificação documental | `GAP_INVENTORY.md`; `wyd-ops/docs/lacunas.md`, 2026-12-17 |
| `wyd-net` | implementado (`N0`–`N5` concluídos em 2026-12-17): 35 `.rs` em `src/` (2775 linhas), 89 funções públicas, 78 testes verdes em 6 alvos + guarda (revisões de 2026-12-18: timeout de escrita pelo prazo ocioso, EOF prematuro em `ler_exato`, primitivo único de escrita no socket, `ConexaoTokio::escritor` interno e revisão da escrita com prazo de perfil, sonda via `Transporte` com prazo de handshake, `sondar_caminho` para `/ready` e `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0); revisão da N3 fechou recuo de aceite e liberação real de vaga/cota (`cpsock/testes_rede.rs`, 10 testes); 8 `RF-NET` + 6 `RNF-NET`; **4 lacunas fechadas, 0 abertas** (`LNET-01` medida e fechada em 2026-12-17; `LNET-02`/`LNET-03` implementadas no `wyd-server`) | `GAP_INVENTORY.md`; `wyd-net/lacunas.md` §1, 2026-12-17 |
| `wyd-core` | implementado em camadas (`C0`–`C4`, `C6` e `Q-CORE-5`/`LCORE-22` concluídos em 2026-12-15/17): 57 `.rs` em `src/` (2715 linhas), 8 arquivos de teste e 68 testes verdes; **22 lacunas fechadas, 0 abertas**; 8 `RF-CORE` + 6 `RNF-CORE`; `C5` segue bloqueada por captura A1/catálogo de mapas | `GAP_INVENTORY.md`; `wyd-core/lacunas.md` §1, 2026-12-17 |
| `wyd-server` | implementado (`R0`–`R7` concluídos; `V`, 2026-12-23): 194 `.rs` em `src/`, **422 testes listados sem `pg` / 442 com `--features pg`** (20 de sistema, executados em PostgreSQL 17 descartável em 2026-12-23); login CPSock, seleção/entrada em cena, persistência de sessão/personagem e movimento (`LSIM-09`) implementados e provados em e2e com PostgreSQL real; spawn pela última cidade implementado em 2026-12-23 (`D1=A, D2=A, D3=A, D4=A, D5=T1`: migration `0040`, `last_city`, `dominio/cidade.rs`, `Restart` com payload/handler e `Action Effect=1`; o `Restart` automático de 180 s foi implementado em 2026-12-28 como regra de produto, não da referência, com relógio injetável (`V` no servidor; captura do gatilho no 7662 segue `H`) e resta `ChangeCity` só log); `ECAP`, peer A1, sonda UDP do CPSock de produção, `/serv00.htm` na porta 80 e alias `127.0.0.2:8281` do canal 2 no Compose de dev implementados; **0 lacunas abertas**; captura A1/golden e `F-chat`/C/party pendentes | `GAP_INVENTORY.md`; `wyd-server/lacunas.md` §1 e §43, 2026-12-23 |
| `wyd-sim` | implementado (`S0`–`S5` concluídas em 2026-12-15/17): **36 `.rs`** em `src/` (1321 linhas), 11 `.rs` de teste (1083 linhas), 4 alvos e **70 testes verdes**; 5 fórmulas com fixture (`damage`, `accuracy`, `drop`, `economy`, `movement`) e **39 vetores**; **10 lacunas fechadas, 0 abertas** | `GAP_INVENTORY.md`; `wyd-sim/lacunas.md` §1, 2026-12-17 |
| `wyd-launcher` / UI | implementado (`L0`–`L6` e `U1`–`U4`/`U6` executados em 2026-12-15/16): 71 `.rs` (171 testes, 77 de `src/`; `adaptador/processo/{mod,apoio,testes}.rs`) + 13 `.rs`/66 testes da UI; 0 lacunas abertas; `U5` (smoke Windows/WebView2) e `LLCH-04` (NSIS/updater) pendentes | `GAP_INVENTORY.md`; `wyd-launcher/lacunas.md` §1, 2026-12-17 |
| `wyd-client` | **7 lacunas fechadas, 0 bloqueadas** (`LCLI-03`/`LCLI-05` fecharam em 2026-12-16/12-04; `LCLI-02` em 2026-11-25); **7 `RF-CLI` + 5 `RNF-CLI`**; CLI `wyd-captura` em `wyd-client/tools/` implementada (51 testes; duas sessões ECAP simultâneas); `ECAP`/peer no `wyd-server`; captura A1 e golden seguem evidência operacional pendente | `GAP_INVENTORY.md`; `wyd-client/lacunas.md` §2, 2026-12-17 |
| `wyd-bots` | implementado (`B0`–`B6` aplicadas em 2026-12-15/16; clientes HTTP e CPSock endurecidos em 2026-12-18): **37 `.rs`** em `src/` (2719 linhas), 6 `.rs` de teste e **79 testes verdes**; **6 fechadas, 0 abertas** (`LBOT-03` fechada no escopo de processo, escada de jogo pendente de `LPRT-03`/EPROD); `LBOT-05` segue `H` para combate/skill/item/trade/quest/morte/canal | `GAP_INVENTORY.md`; `wyd-bots/lacunas.md` §1, 2026-12-18 |

### 1.1.1 Recontagem de 2026-12-01, atualizada em 2026-12-03 (`V`; iniciada em 2026-11-29)

O estado medido de cada sistema, com o número que cada dashboard declara e o que a verificação confere:

| Sistema | Páginas `.md` | Planejamento | Ledger | Código |
|---|---:|---|---|---|
| `wyd-db` | 357 | 40 fatias `WYDDB`, **43 de 43** migrations, 7 seeds, 111 tabelas, `SCHEMA_VERSION = 43`, 13 de 13 em `specs/` | 3 bloqueadas: `A11`, `A20`, `M21` | **149 `.rs`** em `src/`, com comportamento |
| `wyd-protocol` | 25 | teto de 131 páginas, 6 `RF-PRT` + 6 `RNF-PRT`, 10 fatias `WYDPRT` | 20 fechadas, 0 bloqueadas (`LPRT-03`/`LPRT-06` fecharam em 2026-12-16) | **40 `.rs`** em `src/` (6440 linhas), 28 layouts, 111 testes verdes, gerador versionado `LPRT-16`; captura A1/golden pendentes |
| `wyd-docs` | 23 | 7 `RF-DOC` + 5 `RNF-DOC`, 4 fatias; site com **305** páginas montadas e censo de **586** páginas de documentação (299 publicadas + 287 de planejamento; 200 `aceito` / 384 `proposto` / 1 `rejeitado`) — medido em 2026-12-07, dono em `wyd-docs-0.1.0.md` §9.1 | 14 fechadas, 0 abertas (`LPDOC-12` decidida em 2026-11-19: build Linux/container) | site Zensical implementado em `wyd-docs/` |
| `wyd-portal` | 30 | 33 `RF-POR` + 11 `RNF-POR`, 12 fatias `WYDPOR` entregues (F0 `#160`; F1–F11 `#161`–`#171`) | 10 fechadas, 0 abertas | 19 páginas e 23 rotas de API; domínio em `src/dominio/`, casos de uso em `src/aplicacao/`, adaptadores em `src/adaptadores/` (inclui cliente HTTP de saída com prazos e teto de corpo), auth/MFA em `src/auth/` e composição em `src/bootstrap/`; E2E em `tests/e2e/planejamento.mjs` |
| `wyd-admin` | 28 (9 publicadas + 19 de planejamento) | 15 `RF-ADM` + 5 `RNF-ADM`, 10 fatias entregues (#208–#217) | 7 fechadas, 0 bloqueadas | **125 `.rs`** em `src/` (12.967 linhas), 29 arquivos de teste, 0 chamadas `sqlx` em `src/`; nenhum módulo acima de 300 linhas |
| `wyd-ops` | 56 | 7 `RF-OPS` + 5 `RNF-OPS`, 6 fatias `WYOPS`; board com 121 itens (a #230 fora) | `OPS-04` bloqueada; `OPS-05` fechada em 2026-11-26 | nenhum crate próprio; scripts e actions |
| `wyd-net` | 17 | 8 `RF-NET` + 6 `RNF-NET`, F1–F4 entregues (PR #335) | 4 fechadas, 0 bloqueadas (`LNET-01` medida em 2026-12-17; `N3`, `N4` e `N5` fechadas em 2026-12-17; plano `N0`–`N5` concluído e sem item executável desbloqueado) | 35 `.rs` (transporte, sessão única, limites, backpressure, métricas, domínio puro, portas, aplicação e adaptador Tokio), 78 testes verdes em 6 alvos + guarda; handshake real bloqueado por `LPRT-03` |
| `wyd-core` | 22 | 8 `RF-CORE` + 6 `RNF-CORE`, F1–F4 entregues (PR #335) | 22 fechadas, 0 abertas (`LCORE-22` fechada em 2026-12-17) | **57 `.rs`** em `src/` (2715 linhas), 8 arquivos de teste, 68 testes verdes (`C0`–`C4`, `C6`, `Q-CORE-5`) |
| `wyd-server` | 18 | 7 `RF-SRV` + 6 `RNF-SRV`, F1–F3 entregues (PR #335) | 20 fechadas, 0 abertas | **132 `.rs`** em `src/` (18.430 linhas), 23 arquivos de teste, **281 testes sem `pg`/295 com `pg`**; login CPSock, seleção/entrada em cena, persistência e movimento (`LSIM-09`) implementados; `ECAP`, peer A1, sonda UDP do CPSock de produção, `/serv00.htm` na porta 80 e alias `127.0.0.2:8281` do canal 2 no Compose de dev implementados; `F-chat`/C e party pendentes |
| `wyd-sim` | 16 | 7 `RF-SIM` + 6 `RNF-SIM`, F1–F3 entregues (PR #335) | 10 fechadas, 0 abertas | **36 `.rs`** em `src/` (1321 linhas), 11 `.rs` de teste (1083 linhas), 4 alvos (`aplicacao`, `cenario`, `contrato`, `propriedade`) e **70 testes verdes**; 5 fórmulas com 39 vetores; guardas em `tests/qualidade/guardas.rs` + `guardas/regras.rs` |
| `wyd-launcher` | 19 | 10 `RF-LCH` + 5 `RNF-LCH`, 4 fatias | 4 fechadas, 0 abertas | **71 `.rs`** (171 testes, 77 de `src/`; `adaptador/processo/{mod,apoio,testes}.rs`) e UI com 13 `.rs` (66 testes); `U5` e `LLCH-04` pendentes |
| `wyd-client` | 26 | 7 `RF-CLI` + 5 `RNF-CLI`, 4 fatias (`WYDCLI-F0`–`F3`); F1 e F2 concluídas em 2026-12-04 | 7 fechadas, 0 bloqueadas (`LCLI-03` fechada em 2026-12-16) | crate `wyd-client/tools` (CLI `wyd-captura`, 51 testes verdes; duas sessões ECAP simultâneas desde 2026-12-17); ECAP/peer no `wyd-server`; capturas reais executadas em 2026-12-20/21 (A1 completa em 2026-12-21; 6 completas, 0 aceitas; `registro-do-cliente.md` §7.3); árvore local ignorada pelo git |
| `wyd-bots` | 17 | 6 `RF-BOT` + 5 `RNF-BOT`, F1–F3 entregues (PR #335) | 6 fechadas, 0 abertas (`LBOT-03` fechada no escopo de processo; `LBOT-05` bloqueada para o resto) | **37 `.rs`** em `src/` (2719 linhas), 6 `.rs` de teste, **79 testes verdes**; `LBOT-05` segue `H`; escada de jogo `LBOT-03` pendente de `LPRT-03`/EPROD |

**Conjunto (`V`, 2026-12-04):** **531** páginas de documentação no censo (276 publicadas + **255** de planejamento; **164** `aceito` + **366** `proposto` + 0 sem linha + 1 fora),
281 páginas montadas, 112 páginas de issue, **122 issues mapeadas** e **159 issues na API em 2026-12-04**
(16 abertas + 143 fechadas, incluindo as tarefas operacionais #260 e #262), além do board `WYD 1.0.0`
com **121 itens** na medição de 2026-11-29 (a #230 segue fora; `github-mapping.md` §7, não reconferido). Em
2026-12-04, depois dos PRs #335, #336, #341 e #361 e do fecho da #199, a API conta **16 issues abertas** — todas bloqueadas por
captura, direitos, série do banco, staging, release ou decisão de dono. Os números vivem em
`checklist-aceite-donos.md`, no `github-mapping.md` §7 e na verificação; esta tabela cita, não é dona.

**Decisões de dono já tomadas desde 2026-11-24:** `D-05` aprovada em 2026-11-25 (toolchain e digest
por imagem aplicados; workspace Cargo único não executado), `OPS-05` fechada em 2026-11-26, `Q-SKILL-1`
e `OPS-06` fechadas em 2026-11-29. O foco segue a decisão de 2026-11-24 (`D-01` = A); trocar a ordem
das frentes ou importar a #230 no board é pergunta da `checklist-aceite-donos.md` §7.

### 1.2 `wyd-db`, página por pasta

| Pasta | Escritas | Planejadas | Observação |
|---|---:|---:|---|
| `docs/` raiz (`index`, `convencoes`, `glossario`) | 3 | 3 | fecha |
| `docs/arquitetura/` | 17 | 17 | `index` + 13 páginas + 3 de `adr/`; `implantacao` e `modelo-conceitual` entraram no lote F (2026-11-24) e a pasta fecha; `retencao-e-capacidade` é `proposto` com volume pendente |
| `docs/specs/` | 20 | 20 | `index` + 19; os 6 fluxos e os 5 estados estão escritos; `requisitos-nao-funcionais` entrou no lote E e `stakeholders` e `rastreabilidade` no lote F (2026-11-24); a pasta fecha |
| `docs/dicionario-dados/` | 21 | 21 (+109 de tabela) | `index`, `como-ler` e os **19 domínios** (2026-11-21); as 109 por tabela são manuais (`M26`) e **109 existem** (2026-11-22) |
| `docs/planos/` | 9 | 10 | `index` + 8 planos escritos, inclusive `plano-de-documentacao`, `plano-de-testes` e `plano-de-manutencao` (lote C); falta `metricas` (`M20`) |
| `docs/roadmap/` | 42 | 42 | `index`, `fases` e as 40 `WYDDB-nnn` escritas; as issues nascem na Onda 8 |
| `docs/guia-desenvolvedor/` | 11 | 11 | 3 páginas anteriores + 7 recortes + `pool-e-transacoes` (lote E); fecha |
| `docs/guia-administrador/` | 8 | 8 | `index`, `configuracao`, `instalacao`, `diagnostico`, `backup-e-restore`, `recuperacao-de-desastre`, `sustentacao` e `manutencao-rotineira` (os dois últimos do lote D; pasta no teto) |
| `docs/guia-teste/` | 7 | 7 | `index`, contrato, sistema, `piramide-e-alvos`, `gates-e-anti-skip`, `fixtures-e-factories` e `dados-de-teste` (os dois últimos do lote D; pasta no teto) |
| `docs/guia-documentacao/` | 5 | **5** | `index`, `estilo-e-linguagem`, `estrutura-e-navegacao`, `revisao-e-publicacao` e `imagens-e-evidencias` (lote C); o teto da pasta caiu de 8 para 5 em 2026-11-24 (`Q-BLK-01`) |
| `migrations/` | 43 | 43 | `index` escrito em 2026-11-23 (`Q-M33-4`); **43 arquivos `.sql`** (`0001`–`0043`, sem os sete seeds, que ficam em `crates/wyd-db/seeds/`; o `0040` em 2026-12-23, o `0041` em 2026-12-28 e `0042`/`0043` em 2026-12-30), aplicados do zero pelo runner (`SCHEMA_VERSION = 43`; recontado em 2026-12-31) |
| `src/` | 37 | 59 | `migrate/` e `provision/` têm página por arquivo |
| `specs/` | **13** | 12 (+1) | 2026-11-29: `index`, `fixtures-e-factories`, `dados-de-teste`, `resources/README`, 6 `alvos/*` (com `runner-pg`) e `capacidades`, `contrato` e `sistema`, com a matriz `CAP-nn` |
| `prompts/` | 0 | 9 | |
| `skills/` | 0 | 9 | |

**Totais planejados:** **144** páginas autorais em `docs/` + 109 por tabela, escritas à mão (`M26`) + 36 de migration + 59 de `src/`
+ 13 de teste + 9 prompts + 9 skills (`wyd-db-0.1.0.md` §4; as skills vivem em `.agents/skills/wyd-db/` desde 2026-11-29 e a pasta `prompts/` não existe). **Escritas:** **143 páginas autorais com
corpo** em `docs/` (143 arquivos, incluindo os índices que já viraram página), fora de `gerado/`, que reúne **110 arquivos**
(as 109 páginas de tabela e o índice); 28 em `migrations/`, 37 em `src/` (2026-11-24).

### 1.3 Série de migrations

| Indicador | Valor | Fonte |
|---|---:|---|
| Arquivos da série | **40** (`0001`–`0043`, sem os sete seeds, fora da série) | `plano-migrations.md` §3; `crates/wyd-db/migrations/`, 2026-12-23 |
| Tabelas | **110** | `plano-migrations.md` §3; `crates/wyd-db/seeds/`, 2026-12-17 |
| Arquivos de seed | **7** | `crates/wyd-db/seeds/`, 2026-12-17 |
| Tabelas com DDL fechado | **110 de 110** | `ddl-confirmado.md` §1 |
| Tabelas desenhadas e aguardando aprovação | 0 | `ddl-confirmado.md` §1 |
| Arquivos com DDL inteiro fechado | 40 arquivos na série (`0001`–`0043`) | `migrations-checklist.md` §4; `plano-migrations.md` §3, 2026-12-23 |
| `SCHEMA_VERSION` | **40** | `crates/wyd-db/src/lib.rs`, 2026-12-23 |

### 1.4 Repositório, GitHub e operação

| Fato | Valor | Fonte |
|---|---|---|
| Visibilidade / branch padrão | público / `develop` | API do GitHub, 2026-11-19 |
| Issues / milestones / Projects | **122 issues mapeadas**; **159 issues na API em 2026-12-04** (16 abertas + 143 fechadas) / 13 milestones (M0–M5 + F1–F7) / habilitado, project `WYD 0.1.0` nº 10 ligado ao repositório, **122 itens** (27 Done, 85 Backlog, 10 Bloqueado) com `Sistema`, `Fase`, `Prioridade`, `Marco` e `Status` preenchidos, medição de 2026-12-01 | API do GitHub, 2026-12-03; board de 2026-12-01; detalhe em `wyd-ops` §10.3 |
| Merge permitido | squash, branch apagada no merge | API do GitHub |
| Secret scanning / Dependabot | ativos | API do GitHub |
| `crates/*` | 10 pastas, todas membros do workspace único: 6 com comportamento (`wyd-db`, `wyd-launcher`, `wyd-launcher-ui`, `wyd-admin`, `wyd-server`, `wyd-protocol`) e 4 com esqueleto desde 2026-12-01, nenhuma vazia; `wyd-ops-signer` saiu em 2026-12-04 | `find crates` |
| Código Rust real | `referência do jogo` com 375 arquivos, **0 versionados** | `git ls-files acervo de referência do jogo` |
| Raiz | `Cargo.toml` de workspace (ADR-OPS-0001) com 11 membros e **um** `Cargo.lock`; `rust-toolchain.toml` e `Makefile` versionados | `git ls-files Cargo.toml Cargo.lock rust-toolchain.toml Makefile`, 2026-12-04 |
| CI | Workflows `ci`, `pages`, `code-stable`, `issue-status`, `release`, `images` e `labels`; `ci.yml` agrega os checks obrigatórios `gate-code`/`gate-db`/`gate-docs`/`gate-security` e o aviso único no fim; 10 actions em `.github/actions/`; estado real em `wyd-ops/docs/devops/index.md` | `.github/workflows/` |
| Workflows de referência na referência | 3 (`ci`, `bench`, `release`) | `referência do jogo` |
| Site de documentação | Zensical 0.1.5 + Python 3.15; **305 páginas montadas de 13 sistemas** e **586 páginas de documentação (299 publicadas + 287 de planejamento)**; build estrito e CI verdes | `wyd-docs-0.1.0.md` §9.1; `wyd-docs/`, 2026-12-07 |
| Cliente | 7.147 arquivos e 567 MB em `wyd-client/files/`, ignorado; `WYD.exe` com hash medido | `wyd-client/registro-do-cliente.md`, 2026-11-22 |

### 1.5 Cobertura funcional da `0.1.0`

A `0.1.0` é o jogo completo (§4.2), então a medida que decide a versão é **cobertura funcional**, não
página escrita. Esta seção é o **dono do número agregado**: total de funcionalidades do catálogo e
fração com prova, medidos com data, quando o catálogo existir.

Uma entrada conta quando está `aceita` — fluxo com passo a passo, dono entre os 13 sistemas, prova
(golden, captura datada ou leitura do cliente, com segunda leitura) e versão em que entra; sem prova
ela não conta. O molde da entrada é de `wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7, que
ainda é proposta: enquanto não for executada, esta tabela fica em “não medido”, não em estimativa.

| Indicador | Valor (2026-11-20) | Fonte |
|---|---|---|
| Funcionalidades no catálogo | não medido | catálogo funcional não existe (`wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7) |
| Funcionalidades `aceitas` | não medido | idem |
| Cobertura | meta **100%**, não medida | §4.2 |

**Escopo decidido em 2026-11-23 (`LCORE-01`):** a `0.1.0` continua jogo completo; o escopo é o
catálogo completo medido no cliente 7662, e o primeiro domínio executável é entrar na cena com
posição/estado inicial, sem inventário, combate ou chat. A lista completa continua sendo o catálogo,
não uma lista fixa inventada; a cobertura segue **não medida**.

Nenhum total é estimado antes do levantamento: os 13 sistemas técnicos não são 13 funcionalidades, a
lista de domínios citada pelo dono (classes, skills, refinamento, guerras, cidadania, estados
especiais, montarias, invocações, transformações, magias, quests, guildas) é pauta de levantamento,
não catálogo, e o inventário de referência (`wyd-protocol` §0.4) é baseline de referência, não total
alvo. Contagem de funcionalidade sem catálogo é `H`, nunca estimativa. Cobertura declarada sem data é
`H` também: cada valor desta tabela entra com a data em que foi medido.

---

## 2. O que está decidido e o que está aberto

### 2.1 Decidido (`aceito`)

| ID | Decisão | Data |
|---|---|---|
| `P-01` | 4 schemas por domínio: `content`, `game`, `portal`, `ops`; nada em `public` | 2026-11-17 |
| `P-02` | tabela no singular, `snake_case` | 2026-11-17 |
| `P-03`–`P-22` | PK identity, PK composta em filha, sem UUID, `TIMESTAMPTZ`, dinheiro inteiro, `TEXT`+`CHECK`, `INET`, coluna gerada, `NOT NULL` por padrão, constraint nomeada, índice parcial, FK indexada, trigger só mecânica, view de leitura, papéis separados, migration imutável, sem soft-delete genérico, retenção declarada, PII só em `portal` | 2026-11-17 |
| `ADR-DB-0001` | provisionamento de papel é fase própria, fora da série | 2026-11-17 |
| `ADR-DB-0002` | runner de migrations próprio, com ledger por versão | 2026-11-18 |
| `M1`–`M7`, `M9`, `M16`–`M20`, `M22`–`M25`, `A9`–`A10`, `A12`–`A16`, `D1`–`D14` | decisões de desenho fechadas, cada uma com evidência em `lacunas.md`; `M8` deferida e `M21`/`A11` externas | 2026-11-17/18 |

São **dois** ADRs. Não existe catálogo prévio; ADR nasce de decisão tomada, não de planejamento.

### 2.2 Aberto

| Grupo | Abertas | Exemplos |
|---|---:|---|
| Lacunas `B`/`A`/`M` | 0 | `M27` e `M28` fecharam em 2026-11-21, `M29`, `M30` e `M31` em 2026-11-22, e `M32` e `M33` em 2026-11-23; 35 fecharam; 0 propostas; 3 seguem `externa` (`A11`, `A20`, `M21`); a lista completa está em `wyd-db/lacunas.md` §1 |
| Externas | 3 | `A11`, `A20`, `M21` |
| Divergências do plano diretor | 0 | `P1`–`P11` fechadas (`wyd-db/lacunas.md` §1 e §3) |
| DDL não desenhado | 0 tabelas | todas as **111** têm coluna desenhada; **43 arquivos de migration** para 111 tabelas (`plano-migrations.md` §3; `SCHEMA_VERSION = 43`, 2026-12-31), com **sete seeds** escritos à mão fora da série (`plano-migrations.md` §4) |
| ADR de fronteira pessoa × conta | sem número | citada em `lacunas.md` §0.2 e `rascunho-accounts.md` |

---

## 3. Divergências entre documentos e realidade

As divergências abertas ficam nas lacunas do sistema dono (`<sistema>/lacunas.md` §1). Esta seção não mantém registro histórico de divergências já resolvidas.

---

## 4. Plano de fases

Cada fase termina com uma verificação verificável. Nenhuma fase começa antes da verificação anterior, salvo decisão
explícita do time.

### Fase 0 — Fundação e memória do projeto ✅ (2026-11-19)

- [x] Medir repositório, planejamento, GitHub e CI sem alterar nada.
- [x] Reescrever `AGENTS.md` com hierarquia de fontes e invariantes.
- [x] Registrar panorama neste arquivo.
- [x] Criar memória de trabalho — hoje no MCP `freebuff-memory` (`usar-memoria`), sem arquivo no repositório.
- [x] Criar skills `auditar-planejamento` e `planejar-sistema`, e o prompt de auditoria.

**Verificação:** um agente novo consegue dizer o que está planejado, o que é referência e o que é proibido
sem abrir a referência.

### Fase 1 — Gestão do trabalho no GitHub ✅ (2026-11-19)

Proposta em `wyd-ops/proposta-gestao-github-e-ambientes.md` aprovada e executada (§10 dela).

- [x] Habilitar Projects do repositório e criar o project `WYD 0.1.0` com campos `Sistema`,
      `Fase`, `Prioridade` e `Marco` (além do `Status` padrão).
- [x] Criar as labels `area/*` (13), `estado/*` (3), `origem/referência` e `risco/*` (2), sem duplicar
      tipo em label.
- [x] Criar os milestones `M0 — Fundação` a `M5 — Operação`.
- [x] Criar `.github/ISSUE_TEMPLATE/` com `bug`, `planejamento`, `decisao`, `tarefa` e `config.yml`,
      e `.github/pull_request_template.md` com verificação de documentação, prova e escopo.
- [x] Configurar ruleset de `develop` e `main`: PR obrigatório, sem deleção, sem force-push.
      **Sem *required status check***: não há check que reporte (entra na Fase 4).
- [x] Migrar as 40 issues planejadas de `docs/roadmap/` para issues reais **só depois** de as páginas
      existirem; as 40 páginas com DoD fecharam em 2026-11-22 e as issues #82–#121 foram criadas.

**Verificação:** uma issue do roadmap chega ao board com sistema, fase e prioridade; o board mostra 40
itens, o mesmo número de páginas `WYDDB-nnn`. **Fechado em 2026-11-22** (`V`, `wyd-ops` §10.3): 40
itens com os cinco campos preenchidos, 5 views e o project ligado ao repositório.

### Fase 2 — Fechar o `wyd-db`

Ordem derivada de `plano-migrations.md` §9 e `proposta-paginas.md`; não é ordem nova.

- [ ] Fechar as lacunas pendentes com o dono nomeado em `lacunas.md` (bloqueantes primeiro).
- [ ] Escrever as 6 páginas de migration restantes (seeds), quando o dado de origem estiver verificado; os arquivos são escritos à mão, sem gerador (`plano-migrations.md` §4).
- [x] Aprovar os cinco lotes propostos (`0022`, `0025`, `0026`, `0028`, `0029`) em `ddl-confirmado.md` antes da página — aprovados em 2026-11-21; nenhum lote aguarda aprovação.
- [ ] Escrever `specs/` (requisitos, regras, NFR, casos de uso, fluxos, estados, rastreabilidade).
- [x] Concluir as 109 páginas por tabela (`M26`: à mão, sem gerador; **109/109** escritas em 2026-11-22); as **19** páginas de domínio também estão escritas (2026-11-22).
- [ ] Escrever `planos/` (verde em dados, qualidade, métricas, riscos, execução).
- [ ] Escrever `guia-administrador/`, `guia-documentacao/` e o restante de `guia-teste/`.
- [ ] Criar `specs/` e `prompts/`/`skills/` do sistema.
- [ ] Validar o site: `make doc-build` (Zensical com `strict`) sem link
  morto nem diagrama inválido.

**Verificação:** 36 páginas de migration (as 36 escritas e aplicadas; os seis seeds fecharam em 2026-12-03) + 19 páginas de domínio + 109 páginas por tabela (**109/109** concluídas em 2026-11-22, `wyd-db-0.1.0.md` §6.8); `planos/metricas.md` mede o
fechamento; nenhuma afirmação de comportamento sem `V`; site estrito passa.

### Fase 3 — Planejar os 12 sistemas restantes

- [ ] Aprovar o molde de planejamento por sistema (o de `wyd-db` é a referência, não o texto).
- [x] Escolher o segundo piloto por dependência: **`wyd-protocol`**, decidido em 2026-11-19;
      `wyd-docs` também foi aberto para publicar a documentação oficial.
- [ ] Para cada sistema: dashboard `<sistema>-0.1.0.md`, `docs/` com público e pergunta por página,
      `src/` por unidade de responsabilidade, `specs/` por alvo, `prompts/`, `skills/`.
- [ ] Definir a comunicação entre sistemas (protocolo, mensagens, dono do contrato) antes de planejar
      o interior de cada um.
- [ ] Mapear o que cada sistema consome do `wyd-db` por porta, não por tabela.

**Verificação:** todo sistema tem fronteira, entradas/saídas, requisitos com ID, plano de teste e roadmap
com DoD; nenhum sistema depende de tabela de outro sem contrato.

### Fase 4 — Implementação

- [ ] Criar o workspace Rust na raiz com `Cargo.toml`, `rust-toolchain.toml` e `Makefile`.
- [ ] Implementar na ordem de dependência, uma issue por PR, TDD, cobertura ≥ 85%.
- [ ] Substituir o CI stub por workflows reutilizáveis + actions compostas.
- [ ] Rodar o corte vertical do `wyd-db` (`0001`–`0007`, 22 tabelas) antes dos 25 arquivos restantes da série.
- [ ] Provar isolamento entre `portal` e `game` por `permission denied`, não por revisão.

**Verificação:** `fmt`, `clippy -D warnings`, testes, cobertura, migrations e build verdes em PR; E2E do
sistema executando contra Postgres real; cobertura funcional de §1.5 medida a cada versão entregue.

### Fase 5 — Operação

- [ ] Ambiente local em Docker Compose; CI efêmero em runner hospedado.
- [ ] Homologação em free tier só para portal e banco, com dado sintético.
- [ ] Produção com servidor de jogo em máquina própria/VPS; free tier não serve (hiberna).
- [ ] Observabilidade e alertas definidos antes do primeiro deploy.

**Verificação:** nenhum segredo em repositório; deploy reproduzível; rollback ensaiado; alerta testado.

### 4.1 Série de versões do `wyd-protocol` (`0.1.0` → `1.0.0`)

O `wyd-protocol` entrega em versões menores, abertas na `0.1.0` e fechadas na `0.1.0`. Escopo, verificação
e pré-requisito de cada fatia são de `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §9.1 e
não se repetem aqui. Nesta seção a `0.1.0` é a versão do **crate**; o alvo do jogo completo é §4.2, e
as duas coisas não se substituem. Estado `P`: nenhuma versão entregue, nenhum opcode gerado, nenhuma
data.

A série é o eixo de entrega para fatiar sprints, issues e milestones: cada issue pertence a
exatamente uma versão — a que serve a verificação dela — e a ordem das versões é ordem de entrega, não
calendário. Quem escreve issue usa o fatiamento de
`planejamento-0.1.0/wyd-protocol/docs/planos/reorganizacao-em-camadas.md`; como a versão aparece no board foi decidido
pelo dono de operação em 2026-11-20 — milestone por versão, com migração ainda não executada
(`wyd-ops/proposta-versoes-e-cobertura-funcional.md` §4) — e não é decisão desta página. Só o
`wyd-protocol` tem série escrita hoje: o fatiamento `0.1.0` → `1.0.0` dos outros sistemas é decisão
do dono de cada um, na mesma escala de versões já escolhida para o board.

Isso não muda as fases acima: fase é estágio do projeto; versão é fatia de entrega do crate e do
catálogo, dentro da Fase 4.

### 4.2 Critério de saída da `0.1.0` — jogo completo

`0.1.0` aqui não significa “planejamento concluído”: significa **jogo completo**. Declarado pelo dono
em 2026-11-20. A versão sai quando 100% das entradas do catálogo funcional estiverem `aceitas` — cada
uma com fluxo, dono, prova e versão —, sem entrada aberta e com todos os checks de sistema verdes.

O mesmo critério mede as versões menores: uma fatia `0.x` fecha quando as entradas que ela promete
estão `aceitas`, e o jogo fecha quando todas estiverem. A fatia não recalcula cobertura: lê a de §1.5,
que é a única contagem agregada.

| Critério | Como se verifica |
|---|---|
| fatia `0.x` | entradas prometidas pela fatia `aceitas`, lidas de §1.5 |
| cobertura funcional | total e fração de §1.5, medidos do catálogo, com data |
| fluxo por funcionalidade | entrada do catálogo com passo a passo e estado |
| prova por funcionalidade | golden, captura datada ou leitura do cliente, com segunda leitura |
| sistema dono | cada entrada aponta um dos 13 sistemas, sem dono duplicado |
| release | verificação da Fase 5: deploy reproduzível e rollback ensaiado |

Consequências para este plano:

1. **Planejar página não é entregar funcionalidade.** Fechar as páginas de um sistema continua sendo
   pré-requisito para implementá-lo, mas não conta cobertura.
2. **O catálogo funcional é pré-requisito do plano de sprint.** Sem ele a `0.1.0` não tem como ser
   medida e nenhuma versão menor pode ser declarada completa — planejamento fechado não supre a
   falta do catálogo.
3. **A contagem é daqui.** Total de funcionalidades e fração coberta são números deste panorama
   (§1.5); o catálogo é dono da entrada e da prova, e nenhuma página recalcula o agregado.
4. **As fases continuam estágios.** A mudança é de alvo e de critério de saída, não de ordem: a Fase 4
   implementa, a Fase 5 opera, e a `0.1.0` exige as duas.

O catálogo funcional não existe hoje: a divisão de dono (`wyd-core`/`wyd-sim`/`wyd-db`) e o molde de
entrada estão propostos em `wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7.

---

## 5. O que este documento não decide

- Não decide arquitetura de nenhum sistema; o dono é o plano diretor de cada um.
- Não decide data nem prioridade de release; o alvo “jogo completo” está registrado como declaração
  do dono (2026-11-20), com o critério em §4.2.
- Não fecha lacuna: lacuna é fechada em `lacunas.md`, pelo dono nomeado.
- Não estima cobertura funcional: §1.5 mede, com data e fonte, e “não medido” é resposta válida
  enquanto o catálogo não existir.
- Não declara versão entregue: declarar `0.x` ou `0.1.0` exige o critério de §4.2, não a conclusão
  das páginas de planejamento.
- Não cria ADR: ADR nasce de decisão tomada, com “como verificar”.
- Não define o molde dos 12 sistemas restantes; propõe que o de `wyd-db` seja a base.
- Não escolhe hospedagem: a proposta está em `wyd-ops/proposta-gestao-github-e-ambientes.md` e
  depende de aprovação.
- Não mede qualidade de código: o código existente é inicial (núcleo do `wyd-db` e `wyd-launcher`, sondas e assinador) e não há código de produção em todos os sistemas para medir.

---

## 6. Próximos passos priorizados por ganho ÷ esforço (2026-11-19, revisto em 2026-11-23)

Ordem por **desbloqueio ÷ esforço**, não pela sequência das fases de §4. `automação` significa
executável agora, sem decisão pendente; `usuário` significa que só o dono decide ou autoriza. Todo
item termina num resultado observável — nenhum é "revisar" ou "amadurecer". O único passo que publicou foi o 2,
dentro da janela declarada pelo dono.

| # | Passo | Desbloqueia | Por que é rápido (o que já existe) | Pré-requisito | Executa | Termina quando |
|---:|---|---|---|---|---|---|
| 1 | Capturar o marcador público atual e registrar o custo de publicação | dimensiona a janela de congelamento e fixa o baseline `D0` do conteúdo público antes de congelar | reutilizou runs e deployments já identificados, os horários de `created_at`/status final e o marcador das duas árvores | nenhum | automação | **feito** (`V`, 2026-11-19): `assets/site.js` respondeu 200 com a URL literal do Highlight.js e as durações #4/#6/#8 foram 49/43/29 s; o registro está em `wyd-docs-0.1.0.md` §7.3 |
| 2 | Declarar a janela sem publicação e executar o checklist de rollback | fecha `LPDOC-01`, a lacuna que segura a publicação contínua do site | os dois runs estão elegíveis, o build dos dois commits passou em Linux (`V`, §7.3) e o checklist de 10 passos já está escrito | declaração de congelamento do dono | usuário declara; automação executa | **feito** (`V`, 2026-11-19): #2 publicou `2378b62b` (`npm/highlight.js`), #4 restaurou `0d765858` (`cdn-release`); deployments `7911886524` e `7911904845` `success`; `LPDOC-01` fechada |
| 3 | Decidir o conteúdo que fica público depois da restauração | evita manter o site atrás de `develop` sem decisão registrada | a consequência já estava no critério de parada de §7.3; a decisão coube em uma frase | nenhum | usuário | **feito** (`V`, 2026-11-19): decisão do dono — o site fica em `0d765858…` até o merge do PR, que publica o tip `aedd1f73…` de conteúdo idêntico; registrado em `wyd-docs-0.1.0.md` §7.3 (linha 3) e §9 |
| 4 | Fechar `LPDOC-12` fixando o build suportado em Linux/container | remove ambiguidade do build local; era a lacuna `P1` que faltava fechar | o erro `PosixPath` está reproduzido e o mesmo comando passa em container nos dois commits | nenhum | usuário (dono: operação) | **feito** (`V`, 2026-11-19): decisão do dono fixou Linux/container como build suportado, com Windows fora de escopo; `lacunas.md` fechou `LPDOC-12` e §7.1 registra que o build roda em Linux e que no Windows falha por `PosixPath` |
| 5 | Medir o comportamento real do CI `ci.yml` como baseline do plano do `wyd-ops` | dá base verificável para a Fase 4 (CI real) e tira a causa de `H` | runs, jobs e log já estavam acessíveis por leitura; faltava medir o efeito real do defeito de shell que `D3` apontava | nenhum | automação | **feito** (`V`, 2026-11-19): run #14 (`44505419869`) e job `Get Info` (`135495629487`) `success`, saída `version`/`commit` vazias; registrado em `wyd-ops` §2 e §2.1 |

**A fila que serve à `0.1.0` é outra.** Os cinco passos acima fecharam fundação e publicação do site;
nenhum deles mede funcionalidade. Com o alvo de §4.2, o primeiro passo que destrava a versão é o
catálogo funcional (§1.5): enquanto ele não existir, a cobertura fica “não medido” e nenhuma versão
pode ser declarada completa, por mais páginas que o planejamento feche. Executar a divisão
`wyd-core`/`wyd-sim`/`wyd-db` e o molde de entrada está proposto em
`wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7 e é passo de `usuário`, não de automação.

**Foco revisto em 2026-11-23, depois de `Q-SRV-5` e `Q-PRT-1`. A ordem de execução daqui para frente é
esta seção** — §7.5 cita, não repete.

### 6.1 Estado medido das lacunas (2026-11-23, atualizado em 2026-12-05)

| Sistema | Lacunas | Abertas | Propostas | Fechadas | Externas | Fonte |
|---|---:|---:|---:|---:|---:|---|
| `wyd-protocol` | 20 | 2 | 0 | 18 | 0 | `lacunas.md` §1 |
| `wyd-client` | 7 | 1 | 0 | 6 | 0 | idem |
| `wyd-net` | 4 | 1 | 0 | 3 | 0 | idem |
| `wyd-core` | 21 | 0 | 0 | 21 | 0 | idem |
| `wyd-sim` | 10 | 3 | 0 | 7 | 0 | idem |
| `wyd-server` | 5 | 0 | 0 | 5 | 0 | idem |
| `wyd-db` | 39 | 0 | 0 | 36 | 3 | idem |
| `wyd-admin` | 7 | 0 | 0 | 7 | 0 | `lacunas.md` (Fechadas; 7 `LAC-ADM` + 2 decisões sem ID) |
| `wyd-portal` | 10 | 0 | 0 | 10 | 0 | `lacunas.md` §1 |
| `wyd-launcher` | 6 | 0 | 0 | 6 | 0 | `lacunas.md` §1 |
| `wyd-bots` | 4 | 0 | 0 | 4 | 0 | idem |
| `wyd-docs` | 14 | 0 | 0 | 14 | 0 | idem |
| **Total** | **147** | **10** | **0** | **137** | **0** | `*/lacunas.md` |

`LAC-POR-09` = A foi o delta `0 abertas / −1 proposta / +1 fechada`; `Q-NET-1` = A não alterou as
contagens, e a execução de `LCLI-02` em 2026-11-25 fechou a linha com `0 abertas / −1 proposta /
+1 fechada` (lista, manifesto e verificador do patch). `wyd-ops` não tem
`lacunas.md`; não entra na soma. As 3 externas do `wyd-db` são `A11`, `A20` e `M21`:
decididas, mas dependentes de frente fora do banco. O total de 121 é a soma das 12 tabelas de lacunas,
não uma estimativa; cada linha vem do registro do sistema. O `wyd-admin` registra ainda 2 decisões sem
ID, fora da soma de lacunas.

**Leitura.** 7 itens ainda não fechados, todos abertos e nenhum em proposta. Desses, **0 têm pergunta
de desenho isolada aguardando resposta**; **1 é medição com política decidida** (`LNET-01`,
`Q-NET-1` = A), com execução autorizada e artefato pendente; **6 não entram numa rodada de decisão
técnica** (`LPRT-03` e `LPRT-06` são medição de fio e dependem do `ECAP` operado; `LCLI-03` tem QA
definido (Lucas Cantarelli, que não é o operador) e espera a primeira ficha assinada; `A11`, `A20` e
`M21` são execução externa). `LBOT-03` fechou em 2026-12-04 no escopo de processo. O item jurídico `LCLI-05` saiu da fila em 2026-12-04 por decisão de uso do dono, sem
evidência documental do titular. Das 16 perguntas originalmente registradas sem resposta,
**quatorze foram respondidas pelo dono** — `Q-NET-2` = A (`LNET-02`), `Q-SIM-1` = A (`LSIM-01`),
`Q-SIM-4` = A (`LSIM-04`), `Q-SIM-3` = A (`LSIM-03`), `Q-SIM-2` = A (`LSIM-02`), `Q-BOT-1` = A
(`LBOT-01`), `Q-BOT-2` = A (`LBOT-02`), `Q-BOT-3` = A (política de `LBOT-03`), `Q-NET-1` = A (política de
`LNET-01`), `Q-LCH-1` = A (`LLCH-01`), `Q-LCH-2` = A (`LLCH-02`), `Q-LCH-3` = A (`LLCH-03`), `Q-LCH-4` =
A (`LLCH-04`) e `LAC-POR-09` = A — e **duas foram derivadas das regras vigentes**: `Q-NET-4` = A
(`LNET-04`) e `Q-BOT-4` = A (`LBOT-04`); não resta pergunta sem resposta. A autorização da captura (A1 = A, 2026-11-23) e o estado das respostas estão na
[`pauta`](wyd-ops/checklist-aceite-donos.md) e em `wyd-ops/docs/lacunas.md`.

**Fora da soma.** `wyd-ops` não tem `lacunas.md`; sua pergunta de hospedagem (`Q-OPS-2`,
`wyd-ops/docs/proposta-decisoes-ops.md` §4) foi **respondida em A em 2026-11-24** — VPS paga com
processo persistente e Compose — e **não** entra nos 118. A escolha não aplicou VPS, contrato, backup
nem operação; a execução continua pendente de `wyd-ops`.

### 6.2 Frentes candidatas, com o que cada uma fecha e libera

> **O ranking vigente das frentes do projeto é publicado em `wyd-ops/docs/prioridade-do-projeto.md`**
> (2026-11-24): ele ranqueia finalizar o `wyd-db`, expandir os outros sistemas e resolver as lacunas
> abertas, com número e fonte, e recomenda a trajetória. Esta tabela fica como registro da avaliação de
> 2026-11-19/23; onde divergir, vale a página publicada.

| Frente | Fecha com a recomendação | Tira da espera do dono | Libera | Pré-requisito | Custo |
|---|---:|---:|---|---|---|
| **A. Rodada de decisões do dono** (concluída: `wyd-sim`, `wyd-launcher`, `wyd-bots`, `wyd-net` e `wyd-portal`) | **1** (`LAC-POR-09`, fechada) | **0** | a onda B (versão e local dos vetores decididos; fixtures ainda dependem de implementação) e a decisão da F9 do portal | resposta do dono; nenhuma página nova | uma sessão de decisão; sem código |
| **B. Captura A1** (peer do passo 0, `ECAP`, CLI, captura) | **1** (`LPRT-03`); prepara `LPRT-06` | 1 | X12, offsets de payload por `Type`, handshake do `net`/`server` e o caminho do `bots` | autorizada em 2026-11-23; peer/ECAP/CLI implementados em 2026-12-03; captura real pendente | implementação do peer, endpoint e CLI entregue; falta a captura real — **11 arquivos autorais**, 0 migrations |
| **C1. Decidir o que resta do `wyd-db`** | **0 lacunas** (0 abertas, 0 propostas); `Q-CAP-1`, `Q-CAP-2` e `Q-CAP-3` decididas; `Q-DP-2/artefato` definido em A (2026-11-24), `Q-DP-2/validação` pendente; `Q-RET-3`, `Q-RET-6` e `Q-RET-7` decididas em A (2026-11-24), aplicação pendente | **0 decisões de retenção** | página de retenção entregue como `proposto`, com volume pendente; matriz e sinal aplicados; `Q-RET-3` é 1 tabela/1 tela sem job; `Q-RET-6/7` condicionam aplicação | `Q-CAP-1/2/3` resolvidas; `Q-DP-2/artefato` definido; `Q-RET-3/6/7` decididas; `Q-DP-2/validação` continua separada | página, matriz, sinal, formato, política de mercado, backup e retenção por ciclo de vida entregues; restam aplicações e validação separada |
| **C2. Executar o `wyd-db`** | **0 lacunas**; 7 páginas bloqueadas, seeds aplicados (36/36 no ledger), aceite da série e 5 aplicações de retenção | 0 | `SCHEMA_VERSION` 36, aceite da série e corte vertical; expurgos só com job | aceite por página e corte vertical; `wyd-ops` | execução e curadoria, não decisão |
| **D. Expandir propostas** | **1–2** (`LCLI-02`; `LCLI-03` é execução) | 0–2 | nada além do próprio `wyd-client` | — | baixo retorno: nenhum dos 7 não fechados ainda espera resposta recomendada; `LPRT-03`/`LPRT-06` são medições |

**Recomendação registrada em 2026-11-23 (histórico): a frente B (captura A1) era a próxima.** A rodada A de decisões de lacuna encerrou:
`Q-SIM-2`, `Q-SIM-3`, `Q-BOT-1`, `Q-BOT-2`, `Q-BOT-3`, `Q-NET-1`, `Q-LCH-1`, `Q-LCH-2`, `Q-LCH-3`,
`Q-LCH-4` e `LAC-POR-09` já foram respondidas (A), e as lacunas de decisão do portal fecharam. Não resta
pergunta de desenho no quadro de lacunas; a captura A1 é a única autorização que remove o bloqueio de fio
e libera `LPRT-03`, além de preparar `LPRT-06`, `X12` e a onda C; **foi autorizada em 2026-11-23**. `LPRT-06`
só fecha com as capturas B/C e o seed sintético; `LBOT-03` e `LNET-01` esperam a primeira execução, não
uma resposta. `LNET-04` e `LBOT-04` já fecharam por regra vigente; a rodada não as reabre. **A
implementação de A1 era a frente seguinte até a reavaliação de 2026-11-24**: fecha 1 item (`LPRT-03`), prepara o segundo e é a única que
remove o bloqueio do fio; a autorização já foi dada. **C1 não tem decisão de retenção aberta**: `Q-RET-3`
foi resolvida em A (2026-11-24); `Q-CAP-1` foi resolvida e a página já existe como `proposto`, com volume pendente;
`Q-CAP-2` foi resolvida em A e aplicada na página; `Q-CAP-3` foi resolvida em A e aplicada;
`Q-RET-3` foi respondida em A (2026-11-24), sem parecer, e não é mais decisão aberta; `Q-RET-6` e `Q-RET-7` foram respondidas em A (2026-11-24) e suas aplicações continuam pendentes; o **artefato** de validação de `Q-DP-2` foi decidido em A (parecer escrito por finalidade) em 2026-11-24, mas o parecer não existe e `Q-DP-2/validação` continua pendente. **C2 é execução**, não decisão: 7 páginas bloqueadas, 6 seeds e 1/28 migration
aceita; os expurgos de `Q-RET-1/2/4` têm decisão, mas continuam pendentes de índice/`DELETE`/job e não
são código imediato. **D tem retorno marginal**: proposta nova só alcança `LCLI-02`/`LCLI-03`, e o resto é
medição ou direito autoral. O catálogo funcional (§1.5) continua sendo o que destrava a declaração de
versão; ele é descoberta e não substitui a rodada.

**Decisão do dono em 2026-11-23:** a próxima sessão é a captura A1; `Q-CAP-1` fica na sequência. A
implementação, a captura e o golden ainda não foram executados; a decisão é de prioridade, não de
fechamento de `LPRT-03`.

**Reavaliação de 2026-11-24 — `Q-FOCO-1 = D`:** o responsável priorizou a remoção dos bloqueios das
**26 páginas de `docs/` do `wyd-db`** antes de A1. A decisão de 2026-11-23 fica no histórico e **A1
não é cancelada**: continua autorizada, apenas deixa de ser o foco imediato. O foco D não tornava as 26
páginas daquele momento escrevíveis de uma vez (12 restam agora); a primeira sessão foi o lote de
**entrada na cena** (`Q-PAG-1 = A`):
`criacao-e-selecao-de-personagem`, `carregamento-e-save` e `estado/personagem`, usando o DDL fechado de
`0006`/`0009`. As três foram escritas em 2026-11-24 como `proposto`; a fila caiu de **26** para **23**.
O segundo lote, de **economia e custódia**, escreveu `concessao-de-grant`, `compra-e-credito`,
`estado/grant` e `estado/item-e-refino` com o DDL de `0011`/`0012`/`0021`, e a fila caiu de **23** para
**19**. Em seguida, as respostas de 2026-11-24 a `Q-BLK-01`–`Q-BLK-03` retiraram três páginas do teto
(**147 → 144**) e o **lote C** escreveu quatro (`imagens-e-evidencias`, `plano-de-manutencao`,
`backup-e-restore` e `recuperacao-de-desastre`), levando a fila de **19 para 12**, e `arquitetura/fluxo-de-dados.md`, escrita em seguida, levou a **11**. As **38 lacunas** seguem
**0/0/35/3** e as **7 decisões de retenção** seguem **7/0**. A comparação
quantitativa, a execução e as dependências declaradas estão em
[`lacunas.md`](wyd-db/lacunas.md) §6.5.

### 6.3 Perguntas do dono — nenhuma pergunta de desenho de lacuna; 0 decisões de retenção no `wyd-db`

Não há pergunta de desenho no quadro de lacunas. A última, `LAC-POR-09`, foi respondida em 2026-11-23:
BFF fecha o leilão vencido, `wyd-ops` agenda e alerta, e falha é reentrante. As opções, o trade-off e a
fonte de cada resposta estão nas páginas donas (`wyd-sim/docs/proposta-decisoes-sim.md`,
`wyd-launcher/docs/proposta-decisoes-launcher.md`, `wyd-bots/docs/proposta-decisoes-bots.md`,
`wyd-net/docs/proposta-decisoes-net.md` e `wyd-portal/docs/proposta-decisoes-portal.md`). A captura A1
foi autorizada em 2026-11-23; é autorização de implementação, não pergunta de desenho. A ordem e o custo estão na pauta em `wyd-ops/checklist-aceite-donos.md` §2 e nos
documentos donos.

Fora do quadro de lacunas, o `wyd-db` **não mantém decisão de retenção aberta** registrada em
[`lacunas.md`](wyd-db/lacunas.md) §3: `Q-RET-3` foi respondida em A
(2026-11-24), por ciclo de vida da pessoa, sem parecer e sem transformar a dispensa em validação jurídica.
`Q-RET-6` foi respondida em A (2026-11-24): financeiro/custódia sem expurgo e `market_notification` lida
com 90 dias; a aplicação (índice, job e preservação legal) continua pendente. `Q-RET-7` foi respondida em
A (2026-11-24): cópia diária de 30 dias, rotação, criptografia fora do host e restore trimestral;
fornecedor, RPO/RTO, rotina e ensaio continuam pendentes. `Q-CAP-1`, `Q-CAP-2` e `Q-CAP-3` foram
respondidas em 2026-11-23 (A); a página existe como `proposto`, com volume pendente de medição (`M20`), a
matriz de `Q-CAP-2` está aplicada e o sinal de `Q-CAP-3` também. Elas não são lacunas abertas e não são
execução; não resta decisão de capacidade nem de retenção. **Fora delas, o dono definiu em 2026-11-24 o
artefato de validação de `Q-DP-2` (A): parecer jurídico escrito, por finalidade; o parecer não existe e
`Q-DP-2/validação` continua pendente como registro separado.**

**Nomeações de 2026-11-23.** Fora da fila de desenho, o dono assumiu a segunda leitura da captura
(`LCLI-03`; **Lucas Cantarelli**, dono do produto, que não é o operador, com o dono do `wyd-protocol` como
suplente) e a responsabilidade nominal por direitos (`LCLI-05`), mantendo a distribuição congelada.
Também decidiu as políticas de `Q-IP-3`–`Q-IP-6`, iniciou o pedido externo de `Q-IP-1`/`Q-IP-2` e fixou
`Q-IP-2` no escopo B (árvore inteira); o inventário item a item
(`wyd-client/docs/specs/inventario-da-arvore.md`) e o pacote do pedido
(`wyd-client/docs/specs/pedido-ao-titular.md`) existem, mas o pedido não foi enviado. Em **2026-12-04**
o dono declarou o uso técnico autorizado e encerrou o pedido. `LCLI-03` continua dependendo da ficha
assinada; `LCLI-05` fechou por decisão de uso, sem evidência documental do titular; `LCLI-02` foi
executada e fechada em 2026-11-25 com a lista medida, o manifesto e o verificador. A distribuição de
conteúdo segue congelada.

`Q-NET-2` saiu desta fila: o dono respondeu **A** em 2026-11-23 — impor o build-alvo 7662 no handshake,
com erro tipado para build não suportado — e `LNET-02` fechou no registro, com a decisão em
`wyd-net/docs/proposta-decisoes-net.md` §4 e §6. `Q-SIM-3` também saiu: o dono respondeu **A** em
2026-11-23 e `LSIM-03` fechou; local e formato estão definidos, mas as fixtures não foram
implementadas. `Q-SIM-2` saiu na mesma data: o dono respondeu **A** e `LSIM-02` fechou, com
`formula_version` próprio registrado junto do `content_version` usado. `Q-BOT-1` também saiu: o dono
respondeu **A** em 2026-11-23 e `LBOT-01` fechou, com o ambiente alvo em CI efêmero; `Q-BOT-2` foi
respondida na sequência.

`Q-BOT-2` saiu nesta data: o dono respondeu **A** — seed declarativo em `crates/wyd-db/seeds/dev.sql`,
banco recriado por execução, 5 linhas em 5 tabelas e hash Argon2id de `dev-only` — e `LBOT-02` fechou,
com B3 e B5 decididos; a próxima pergunta do `bots` era `Q-BOT-3` (política de limiar). O seed não foi
implementado.

`Q-LCH-1` saiu nesta data: o dono respondeu **A** — manifesto JSON versionado e canônico, com `sha256`
por arquivo, `channel`, `version` e `min_version` — e `LLCH-01` fechou, com o contrato L1 decidido e o
item 1 da verificação cumprido; `Q-LCH-3` era a dependente seguinte. O manifesto não foi implementado.

`Q-LCH-3` saiu nesta data: o dono respondeu **A** — assinatura Ed25519 destacada sobre os bytes
canônicos, verificada antes de aplicar, chave privada só no `wyd-ops` — e `LLCH-03` fechou, com L5
decidido, item 2 da verificação cumprido e `X11` **decidida**; `Q-LCH-2` era a pergunta seguinte. A assinatura
não foi implementada.

`Q-LCH-2` saiu nesta data: o dono respondeu **A** — portal/publicação com cache local, lendo
`game.server_channel` — e `LLCH-02` fechou, com L2 decidido. A lista não foi implementada.

`Q-LCH-4` saiu nesta data: o dono respondeu **A** — instalador Tauri (NSIS) + updater Ed25519,
publicado em GitHub Releases pelo `wyd-ops` — e `LLCH-04` fechou, com L6 decidido e o launcher em **0
lacunas abertas**. O instalador e o updater não foram implementados.

`Q-BOT-3` saiu nesta data: o dono respondeu **A** — medir e congelar o limiar na primeira execução no CI
efêmero, sem número antes da medição; ao atingi-lo, o bot para de subir, drena e reporta — fixando a
política de B4. **`LBOT-03` fechou no escopo de processo** (execução de 2026-12-04, escada de processo em 2026-12-17); a escada de jogo segue pendente de `LPRT-03`/EPROD. O cenário de jogo e o número não foram implementados.

`Q-NET-1` saiu nesta data: o dono respondeu **A** — medir e congelar os valores, com a forma do N6 fechada
(balde por conexão, porte por IP, total por shard, timeout; recusa tipada, contador e fechamento) —
fixando a política de `LNET-01`, que fechou pela medição de 2026-12-17 (escada 1–200 em loopback no
Compose; `wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2). O cenário de `Q-BOT-3` deve declarar o
perfil de teste para não medir o limite por IP; a pergunta seguinte foi `LAC-POR-09`. O número foi
congelado em `modelo/perfil.rs::PerfilDeRede::medido`, aplicado pela `N3` (fechada em 2026-12-17) no
listener CPSock com recusa tipada e teste de motivo, transportado pela `N4` (fechada em 2026-12-17; revisão da `N4` em 2026-12-18 corrigiu o prazo total do
handshake, adicionou testes de handshake lento e de serialização de escritores concorrentes, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e cobriu EOF prematuro em `ler_exato`) e guardado
pela `N5` (fechada em 2026-12-17, 68 testes na `N5` e 78 no estado atual, cobertura da N5 remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções); o plano de camadas do `wyd-net` está concluído e não há próximo item
executável desbloqueado na fila.

`Q-SIM-4` saiu desta fila: o dono respondeu **A** em 2026-11-23 — aritmética inteira em estado e
economia, percentual em bps, arredondamento meio-para-longe-do-zero uma vez por fórmula, divisão
inteira com overflow verificado e `f64` só em exibição. A escala 1/1000 foi dispensada na mesma data:
não há coluna fracionária no schema (`grep` em `wyd-db/migrations`; vida/AC/dano em `INTEGER`/`SMALLINT`,
dinheiro e taxa em inteiro — `P-07`). `LSIM-04` fechou, com o motivo em
`wyd-sim/docs/proposta-decisoes-sim.md` §4 e §6.

`Q-SIM-1` também saiu: o dono respondeu **A** na mesma data — fatia vertical com vetor por fórmula
(dano físico, chance de acerto, drop, uma fórmula de economia e o deslocamento puro do passo 6) — e
`LSIM-01` fechou, com `X4` passando a `decidido`. Depois, o dono respondeu **Q-SIM-3 = A** e **Q-SIM-2 = A**: `LSIM-03`
fechou com local/formato dos vetores definidos e `LSIM-02` fechou com a versão de fórmula própria;
nenhuma fixture foi criada. O `sim` não tem mais pergunta aberta, e a onda B ainda exige a implementação
das fórmulas e fixtures para provar determinismo (`§7.7`). As demais respostas vêm por dependência: `LAC-POR-09` é da onda D/F9;
as respostas do launcher, do `wyd-bots` e do `wyd-net` já dadas são da onda E e a implementação depende da
C; `LNET-01` foi medida em 2026-12-17; `LBOT-03` espera a escada de jogo; e A1, autorizada em 2026-11-23, é implementação que destrava a onda C. `Q-NET-4` e `Q-BOT-4` saíram por regra vigente e não voltam à fila.

Com as recomendações A, `LNET-01` foi medida e fechada em 2026-12-17 (escada 1–200 em loopback no
Compose; `wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2); a `N3` foi fechada em 2026-12-17 com
o perfil medido aplicado ao listener CPSock, recusa tipada por motivo, 50 testes verdes e verificação em
loopback na §4.6.3, e a `N4` foi fechada em 2026-12-17 com o adaptador Tokio consumido pelo listener
CPSock; 63 testes na `N4` (78 no estado atual após as revisões de 2026-12-18, incluindo a revisão da escrita com primitivo único, `ConexaoTokio::escritor` interno e testes reais de caminho bloqueado em <1 s), cobertura `llvm-cov` remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções (contra 89,03% linhas/89,77% regiões em 2026-12-17) e verificação em loopback na
§4.6.4; a `N5` do `wyd-net` fechou em 2026-12-17 (guarda de importação/300 linhas em `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`, 68 testes na `N5` e 78 no estado atual, cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções) e o plano `N0`–`N5` está concluído, sem próximo item executável desbloqueado na fila. `LBOT-03` já tem a política (`Q-BOT-3` = A) e mantém fechado o escopo de processo; a escada de
jogo só fecha com o fio de jogo. Escolher B/C fecharia por decisão, mas com a consequência da linha acima,
e não foi o escolhido. A única resposta que restava, `LAC-POR-09`, foi fechada em 2026-11-23. Cada fechamento entra no documento
dono com data e evidência, como manda `AGENTS.md` §5, item 8.

### 6.4 O que não entra nesta rodada

| Item | Por que não entra na rodada | Frente |
|---|---|---|
| `LPRT-03`, `LPRT-06` | são medição de fio, não escolha; a parte decidível já foi decidida em 2026-11-20 | B (captura A1) |
| `LCLI-02` | depende de `Q-IP-1`/`Q-IP-2` (direitos) e da lista do patch; não é escolha isolada | `LCLI-05`/direitos |
| `LCLI-03` | QA definido em 2026-11-23 (**Lucas Cantarelli**, dono do produto, que não é o operador); falta a primeira ficha assinada com o nome do operador | execução de B |
| `LCLI-05` | fechada em **2026-12-04** por decisão de uso do dono, sem pedido formal e sem evidência documental do titular; distribuição de conteúdo congelada; `LCLI-02` fechada em 2026-11-25 | fora desta rodada |

A distribuição do conteúdo que a lista de `LCLI-02` descreve continua congelada por decisão do dono;
`LCLI-05` fechou em 2026-12-04 por decisão de uso, não por evidência documental. `LCLI-02` fechou em
2026-11-25 como decisão de conteúdo e verificação, mas o patch não é publicado.

### 6.5 Depois da rodada

A rodada de respostas terminou. A captura A1 foi **autorizada em 2026-11-23 (resposta A)**, com motivo medido e custo da alternativa na pauta em `wyd-ops/checklist-aceite-donos.md` e
nos documentos donos;
`Q-LCH-1` = A, `Q-LCH-2` = A, `Q-LCH-3` = A, `Q-LCH-4` = A, `Q-BOT-1` = A, `Q-BOT-2` = A, `Q-BOT-3` = A,
`Q-NET-1` = A, `Q-SIM-2` = A, `Q-SIM-3` = A e `LAC-POR-09` = A já foram registradas. Os passos abaixo
são a consequência da rodada, não a fila de perguntas.

1. **Captura A1 pela opção A — autorizada em 2026-11-23** — implementar o peer do passo 0 com handshake
   mínimo local, o `ECAP` e a CLI, e capturar; fecha `LPRT-03` somente após a segunda leitura e registra a
   build de `LPRT-09` na ficha (já decidida em 2026-11-23). A segunda leitura tem assinante definido
   (`LCLI-03`: **Lucas Cantarelli**, dono do produto; suplente `wyd-protocol`). `LPRT-06` continua nas
   capturas B/C.
2. **`LPRT-06`**, com B e C, que exigem a conta sintética de `seeds/dev.sql`; os seis seeds de
   `wyd-db` entram aqui, não antes.
3. **`LNET-03` implementada** — a regra já está fixada em `R6`/`D9`/`ux_session_viva_por_conta`
   (`wyd-net/docs/proposta-decisoes-net.md` §5); falta o transporte, e a posição é antes da
   implementação de `LSIM` porque é o login (passo 2 do esqueleto, critério C3).
4. **`LSIM-01`/`LSIM-02`/`LSIM-04` implementadas** — a lista (com o deslocamento puro), a versão da
   fórmula e a aritmética estão decididas; falta escrever as fórmulas e os vetores no passo do esqueleto.
5. o **catálogo completo** segue como descoberta, com `LCORE-01` fixando que a `0.1.0` é jogo completo
   e o primeiro domínio é a entrada na cena.

Nenhuma posição é cronograma: é dependência declarada nas fontes citadas. O que continua aberto
depois da rodada e da captura é a primeira ficha assinada de `LCLI-03` e as medições de `LNET-01` e
`LBOT-03`; `LCLI-02` fechou em 2026-11-25 e `LCLI-05` fechou em 2026-12-04 por decisão de uso.

---

## 7. Mapa dos sistemas, contratos e ordem de execução (2026-11-22)

> Esta seção é o **mapa**: quem decide o quê, o que cada sistema entrega a quem, o que já pode ser
> ligado e em que ordem. Ela **cita** o documento dono de cada contrato e de cada lacuna em vez de
> repetir o conteúdo — um fato, um dono. Medido em 2026-11-22: nenhum sistema tinha código de
> produção (`crates/*` com 9 pastas contendo apenas `.gitkeep`). Em 2026-12-04 são 10 pacotes em
> `crates/` num workspace único: `wyd-db`, `wyd-launcher`, `wyd-launcher-ui`, `wyd-admin`, `wyd-server` e
> `wyd-protocol` com comportamento, os demais com esqueleto (§1.1.1).

O **cruzamento plano × código** — o que está implementado, o que é esqueleto e o que ainda não tem crate —
está em [`GAP_INVENTORY.md`](GAP_INVENTORY.md), por sistema. Esta seção fica com o
desenho e a ordem; o mapa mede a distância até o código.

### 7.1 Responsabilidade por sistema

“Responsabilidade” é o que **só** aquele sistema decide. Se a decisão aparece em dois sistemas, ela
tem dois donos e é defeito (§3).

| Sistema | Responsabilidade (decide sozinho) | Não é dele | Plano | Estado do plano |
|---|---|---|---|---|
| `wyd-protocol` | layout do fio, `Type`, cabeçalho, ofuscação, checksum, DTO e regra “sem I/O” | socket, sessão, regra de jogo | 25 páginas | implementado (`P0`–`P5` e gerador versionado `LPRT-16`, 2026-12-17): 40 `.rs` (6440 linhas), 111 testes, 28 layouts; `LPRT-03`/`LPRT-06` fechadas como escopo/registro; captura A1/golden pendentes |
| `wyd-net` | conexão: aceite, sessão, ordem, timeout, limite, reação a erro | byte, opcode, regra | 17 páginas | proposto: 8 `RF-NET` + 6 `RNF-NET`, 5 fatias; 4 lacunas fechadas (`LNET-01` medida em 2026-12-17; `N3`, `N4` e `N5` fechadas em 2026-12-17; plano `N0`–`N5` concluído e sem item executável desbloqueado) |
| `wyd-core` | comportamento: tick, cena, entidades, combate, IA, estados | fórmula, SQL, fio | 22 páginas | implementado em camadas: 8 `RF-CORE` + 6 `RNF-CORE`; 22 lacunas fechadas (`Q-CORE-5` implementada em 2026-12-17; 68 testes); `C5` bloqueada por captura/catálogo |
| `wyd-sim` | cálculo puro e determinístico | quando aplicar, balanceamento | 16 páginas | implementado (`S0`–`S5`, 2026-12-17): 7 `RF-SIM` + 6 `RNF-SIM`; 10 lacunas fechadas; 36 `.rs`, 70 testes, 39 vetores |
| `wyd-db` | schema, migrations, DDL, transação, retenção | comportamento, fio, UI | 357 páginas | piloto concluído: 40 fatias, 43/43 migrations, 7 seeds, 111 tabelas, `SCHEMA_VERSION = 43`, 149 `.rs`; 3 bloqueadas (`A11`, `A20`, `M21`) |
| `wyd-server` | processo por canal, topologia, ciclo de vida, controle, captura local e peer de A1 | regra, fio, deploy | 18 páginas | implementado (`R0`–`R7`, 2026-12-17): 7 `RF-SRV` + 6 `RNF-SRV`; 20 fechadas; 132 `.rs`, 276/290 testes; `ECAP`/peer implementados; captura A1/golden pendentes |
| `wyd-admin` | backoffice de staff, custódia de item, auditoria | regra de jogo, UI pública | 25 páginas | implementado (`P0`–`P6`, 2026-12-12): 15 `RF-ADM` + 5 `RNF-ADM`; 7 fechadas; 125 `.rs` (12.967 linhas), 29 arquivos de teste |
| `wyd-portal` | site público, conta web, armaria/mercado web, NOC | redirecionar ao admin, custódia | 30 páginas | implementado (`P0`–`P7`, 2026-12-12/14): 33 `RF-POR` + 11 `RNF-POR`; 10 fechadas; 19 páginas, 23 rotas, 129 arquivos em `src/`, 22 em `tests/`; clientes HTTP de saída com prazos e teto desde 2026-12-18; `G-18` externo |
| `wyd-launcher` | manifesto, patch aplicado, integridade local | conteúdo do patch, hospedagem | 19 páginas | implementado (`L0`–`L6`, `U1`–`U4`/`U6`): 10 `RF-LCH` + 5 `RNF-LCH`; 4 fechadas; 171 testes (77 de `src/`; `adaptador/processo/{mod,apoio,testes}.rs`) + 66 da UI; `U5` e `LLCH-04` pendentes |
| `wyd-client` | captura e registro do cliente real, artefato de cliente | fio, manifesto, regra | 26 páginas | 7 `RF-CLI` + 5 `RNF-CLI`; 7 fechadas, 0 bloqueadas (`LCLI-03` fechada em 2026-12-16); CLI `wyd-captura` (51 testes); captura A1 pendente |
| `wyd-bots` | cenário de QA de fio, carga e convivência | codec, ambiente, métrica | 17 páginas | implementado (`B0`–`B6`): 6 `RF-BOT` + 5 `RNF-BOT`; 6 fechadas, 0 abertas (`LBOT-03` fechada no escopo de processo; escada de jogo pendente); 79 testes; `LBOT-05` `H` |
| `wyd-docs` | publicação, verificação editorial, contagens do site | conteúdo de sistema | 23 páginas + site | implementado: 7 `RF-DOC` + 5 `RNF-DOC`, 4 fatias; 14 lacunas fechadas |
| `wyd-ops` | CI, imagem, deploy, observabilidade, topologia de ambiente | regra, fio, escrita administrativa | 56 páginas | proposto: 7 `RF-OPS` + 5 `RNF-OPS`, 6 fatias + `OPS-04`; 1 bloqueada |

### 7.2 Grafo de dependência

Aresta = “consome contrato de”. A direção do dado é a da seta; quem decide o contrato é o alvo da
seta, exceto quando a linha do §7.3 diz outro dono.

```mermaid
flowchart LR
  client[wyd-client] -->|bytes capturados| protocol[wyd-protocol]
  protocol -->|codec| net[wyd-net]
  net -->|frame tipado| core[wyd-core]
  core -->|fórmula| sim[wyd-sim]
  core -->|C4 CoreRepository| db[(wyd-db)]
  server[wyd-server] -->|compõe| net
  server -->|compõe| core
  admin[wyd-admin] -->|HTTP /internal/v1/control| server
  admin -->|escrita e auditoria| db
  portal[wyd-portal] -->|leitura| db
  launcher[wyd-launcher] -->|manifesto e artefato| ops[wyd-ops]
  launcher -->|patch| client
  bots[wyd-bots] -->|codec em modo cliente| protocol
  bots -->|conexão de teste| net
  ops -->|imagem e deploy| server
  docs[wyd-docs] -.->|publica o planejamento de| protocol
```

Duas arestas são de **processo**, não de runtime: `client → protocol` (a captura alimenta a prova do
fio) e `docs → …` (o site publica o planejamento). Nenhuma delas é dependência de execução.

### 7.3 Contratos entre sistemas

Só entra aqui contrato com dono nomeado. Estado **decidido** = a decisão está escrita e datada no
documento citado; **proposto** = existe desenho, falta aprovação; **lacuna** = a pergunta está aberta.

| # | Contrato | De → para | Forma | Dono | Estado | Onde |
|---|---|---|---|---|---|---|
| X1 | codec do fio | `protocol` → `net`, `bots` | `encode`/`decode`, erro tipado, sem I/O | `wyd-protocol` | decidido | `LPRT-18`, `LPRT-08`, `LPRT-13` |
| X2 | ordem por conexão | `net` → `core` | entrega serializada | `wyd-net` | decidido | `LPRT-12` |
| X3 | payload tipado e validado | `protocol` → `core` | tipo por família, offset nunca cruza | `wyd-core` | decidido | `LPRT-18` |
| X4 | fórmula determinística | `sim` → `core` | função pura, sem I/O | `wyd-sim` | decidido | `LSIM-01`, `LSIM-02`, `LSIM-04` (2026-11-23) |
| X5 | leitura e persistência | `core` → `db` | `CoreRepository` com `load_session`, `load_character` e `commit(UoW)`; sem SQL no core | `wyd-core` (forma), `wyd-db` (adapter) | decidido | `LCORE-04`; `wyd-core-0.1.0.md` §3.2 |
| X6 | estado durável × memória | `core` ↔ `db` | durável crítico antes do ack; posição no release; sem snapshot periódico na primeira fatia | `wyd-core` + `wyd-db` | decidido | `LCORE-02`; `wyd-core-0.1.0.md` §3.2 |
| X7 | composição do processo | `server` monta `net`+`core` | uma porta por canal | `wyd-server` | decidido | `LSRV-01`, `LSRV-02` |
| X8 | controle administrativo | `admin` → `server` | `POST /internal/v1/control`, `200 {delivered_to}`, `503` sem escrita | `wyd-server` (forma), `wyd-admin` (elo) | decidido | `LAC-ADM-03` |
| X9 | segredo do elo de controle | `ops` → `server` | `WYD_SERVER_CONTROL_TOKEN`, distinto do portal | `wyd-ops` | decidido | `LAC-ADM-03` §3.3 |
| X10 | métrica para NOC | `server` → `portal` | `/metrics` Prometheus, coleta `wyd-ops` | `wyd-ops` | decidido | `LAC-POR-06` |
| X11 | manifesto e patch | `ops` → `launcher` → `client` | manifesto com hash por arquivo | `wyd-launcher` | **decidido em 2026-11-23:** JSON canônico (`Q-LCH-1`) + Ed25519 (`Q-LCH-3`); launcher implementado (`L0`–`L6`); instalador/updater (`LLCH-04`) pendente | `LLCH-01`, `LLCH-03` |
| X12 | captura como prova | `client` → `protocol` | bytes + ficha + anonimização + 2ª leitura | `wyd-protocol` (processo), `wyd-client` (execução) | processo e D3–D6 decididos; 0 capturas (`ECAP`/peer/CLI implementados; captura A1 pendente) | `LPRT-10`, `goldens/como-capturar.md` |
| X13 | ambiente de bot | `ops` → `bots` | ambiente efêmero, conta sintética | `wyd-ops` + QA | decidido em 2026-11-23: ambiente em CI efêmero (`Q-BOT-1` = A) e conta/personagem em `seeds/dev.sql` (`Q-BOT-2` = A) | `LBOT-01`, `LBOT-02` |
| X14 | imagem do site | `ops` → `docs` | imagem publicada no GHCR, consumida por Compose | `wyd-ops` | decidido | `plano-imagem-e-compose-do-site.md` |

`LCORE-03` fixou a fronteira de X4: o `sim` é função pura e o core decide/aplica. X4 está **decidido**
desde 2026-11-23: a lista (`LSIM-01`/`Q-SIM-1`), a versão da fórmula (`LSIM-02`/`Q-SIM-2`) e a aritmética
(`LSIM-04`/`Q-SIM-4`) fecharam; falta escrever a fórmula e o vetor, não escolher contrato.

### 7.4 O que já pode ser ligado

“Ligado” = existe contrato decidido e dono nomeado o bastante para implementar **sem decisão nova**.
Isto não é previsão de entrega; é leitura de estado.

| Ligação | Por que já pode | O que ainda falta |
|---|---|---|
| `protocol` ↔ `net` (camada de quadro) | `LPRT-08`, `12`, `13` e `18` decididas; o codec não faz I/O | offsets de payload por `Type` — depende de captura |
| `db` ↔ dados (schema) | 111 de 111 tabelas com DDL fechado; 43 de 43 migrations na série (ledger 43, 7 seeds, `SCHEMA_VERSION = 43`; recontado em 2026-12-31) | `A11`/`A20`/`M21` dependem de captura/titular |
| `core` ↔ `db` (C4) | C4 decidida em 2026-11-23: uma porta, UoW por comando, transação no `db` | adapter PostgreSQL implementado (2026-12-16/17; 13 cenários em `tests/sistema/core_repository.rs`, 73 testes de sistema em PG17; `OpenSessionWithHandoff` na mesma transação) |
| `sim` ↔ `core` (X4) | `LSIM-01`, `LSIM-02`, `LSIM-03` e `LSIM-04` decididas em 2026-11-23: lista com vetor por fórmula, versão própria da fórmula, local/formato dos vetores e aritmética fixa | fórmulas e fixtures escritas (`S0`–`S5`, 39 vetores, 70 testes); coeficiente sem fonte continua `H` (`LSIM-08` provisório) |
| `admin` ↔ `db` | 14 rotas de C4, 15 `RF-ADM`, zero lacuna aberta | `P0`–`P6` concluídos (125 `.rs`); dependências externas: custódia real/carga de anúncios (`LAC-POR-09`/`LAC-POR-10`) e `G-18` |
| `portal` ↔ `db` | 33 `RF-POR`, leitura por view, zero lacuna aberta | `P0`–`P7` concluídos (19 páginas, 23 rotas); `G-18` cash shop depende de provedor externo |
| `admin` → `server` (controle) | forma e autenticação decididas em 2026-11-22 | endpoint `/internal/v1/control` implementado e testado no `server`, com consumo pelo loop de sessão em 2026-12-17 (`wyd-server/lacunas.md` §18) |
| `docs` ↔ todos | 13 sistemas publicados; build, `verificação automática` e contagens verdes na mesma montagem (2026-11-22) | nada de decisão; falta o conteúdo de cada sistema |
| `docs` ↔ `ops` (imagem) | Dockerfile, Compose e workflow escritos nesta entrega | primeira execução do workflow no GitHub |
| `client` (registro) | árvore medida com hash; localização e escopo estreito da ferramenta aprovados (`LCLI-04`) | D3–D6 decididos; `ECAP`/peer e CLI `wyd-captura` implementados (51 testes; duas sessões simultâneas); falta operar a captura A1 |
| `bots` ↔ `server` (E2E de fio) | código real (B1), ambiente (`B2`) e conta/personagem (`B3`) decididos em 2026-11-23; `Q-BOT-3` fixou a política de carga | `server` e bots implementados (`B0`–`B6`, 68 testes; seções 17–20 do `wyd-server`); `seeds/dev.sql` e escada de jogo (`LBOT-03`) pendentes; `LBOT-05` `H` |
| `launcher` ← `wyd-ops` / portal (manifesto, canais e pacote) | L1, L2, L5 e L6 decididos em 2026-11-23: JSON canônico + Ed25519 + portal/cache + instalador NSIS/updater | `L0`–`L6` e `U1`–`U4`/`U6` executados (171 testes, 77 de `src/`, + 66 da UI; `adaptador/processo/{mod,apoio,testes}.rs`); `LLCH-04` (NSIS/updater) e `U5` (Windows) pendentes; `Q-LC-4` atualizada em 2026-12-29 (sync grava só `serverlist.bin`/`sn.bin`, sem sidecar) |

### 7.5 O que **não** pode ser ligado ainda

| Frente | Bloqueio | ID |
|---|---|---|
| limites do `net` | medidos e aplicados em 2026-12-17 (`LNET-01` fechada; `N3`–`N5`); handshake real via e2e do `wyd-server` | — |
| handshake do fio | `LPRT-03`/`LPRT-06` fechadas em 2026-12-16 como decisão de escopo/registro; login/seleção/entrada em cena usam bytes medidos do legado; golden da captura A1 pendente | `LPRT-03`, `LPRT-06` |
| peer de captura A1 | peer A1 implementado no `wyd-server` (opção A); a condição C foi reprovada na medição em 2026-11-23; captura A1 real pendente | `LSRV-05`; §9.1 da spec |


Consequência prática: o fluxo CPSock de login, seleção/entrada em cena e movimento já está implementado e provado no e2e com PostgreSQL real (2026-12-16/17), com bytes medidos do legado; a captura A1 real e o golden seguem pendentes.

**Decisão registrada em 2026-11-23: `Q-SRV-5` = C, com quarentena.** O peer de A1 seria o servidor de referência
de `referência do jogo`, executado localmente e somente como harness: loopback, versão/hash na ficha, sem cópia
de código e com os bytes do peer marcados como `H`. A condição foi **medida na mesma data e reprovada**
(`wyd-server/docs/specs/endpoint-de-captura.md` §9.1): o binário sobe em loopback, mas `referência do jogo` não
é versionado (`git ls-files acervo de referência do jogo` = 0), o boot exige `MIGRATIONS_DIR` fora do default
`/migrations` e a verificação compilado espera 12000 contra o cliente 7640/7662. Pela contingência de
`Q-SRV-5`, **A1 passa a depender da opção A** — peer no `wyd-server`, passo 0 —; B continua recusada por
inventar handshake.

**Decisão de build registrada em 2026-11-23: `Q-PRT-1` = A.** O build-alvo é o cliente **7662**,
identificado por versão e **SHA-256 completos** medidos em `wyd-client/registro-do-cliente.md` §4; outro
build é não suportado. A decisão fecha `LPRT-09` como escolha de alvo, dá referência à ficha de captura e
ao `game.session.client_version` e remove o bloqueio de build que `LNET-02` citava. A política de versão
foi decidida logo depois, na mesma data, por **`Q-NET-2` = A**: a sessão impõe esse build no handshake,
com erro tipado para build não suportado, e `LNET-02` fechou. A decisão de alvo não substitui a leitura
que confirma a versão declarada pelo binário. O que continua não medido é o delta entre builds, que é leitura datada (§5 de
`goldens/como-capturar.md`) — `H`, não decisão pendente. Com isso o **alvo** do fio está decidido: peer da opção A, `ECAP` e CLI foram implementados (`P0`–`P5` e gerador versionado, 111 testes); resta a captura A1 real e o golden, com `LPRT-03`/`LPRT-06` fechadas como decisão de escopo/registro em 2026-12-16.

**A ordem em que esses bloqueios saem é a de §6**, que é o dono dela; esta seção só nomeia o bloqueio e o
ID. `LNET-03` não aparece na tabela acima porque não bloqueia ligação: a regra de uma sessão por conta já
existe e o que falta é o transporte implementá-la — por isso ela entra na fila de §6, não na lista de
bloqueios.

### 7.6 Mapa de testes por sistema

Nível mais alto que cada sistema precisa provar. “Contrato” = fronteira com outro sistema;
“sistema” = o sistema inteiro em processo; “E2E” = fluxo de usuário ou de fio. Regra de cobertura
mínima de 85% e proibição de `SKIP` silencioso são de `AGENTS.md` §8; a pirâmide detalhada é de
`wyd-db/docs/guia-teste/piramide-e-alvos.md`. **Medido em 2026-12-17 (`V`), com `wyd-bots` e `wyd-client/tools` remedidos em 2026-12-18 após o endurecimento dos clientes HTTP e CPSock e do controle TCP e `wyd-launcher` remedido em 2026-12-19 após a revisão de supervisão de processo:** `wyd-protocol` tem 3 alvos (`contrato`, `integracao`, `propriedade`), 28 layouts, 40 `.rs` em `src/` e 111 testes verdes (68 lib, 34 contrato, 6 integração, 3 propriedade), com gerador versionado e sem golden de captura; `wyd-core` tem 8 arquivos de teste e 68 testes verdes (20 lib + 48 unidade); `wyd-sim` tem 4 alvos e 70 testes verdes (34 lib, 4 aplicação, 1 cenário, 30 contrato, 1 propriedade); `wyd-net` tem 78 testes verdes em 6 alvos + guarda; `wyd-server` tem 281 testes sem `pg` e 295 com `--features pg`; `wyd-bots` tem 79 testes verdes; `wyd-launcher` tem 161 testes + 58 da UI; `wyd-admin` tem 125 `.rs` e 29 arquivos de teste; `wyd-client/tools` tem 51 testes verdes. O número de casos executados é o do CI; a contagem estática acima não é relatório de execução.

| Sistema | Unitário prova | Contrato prova | Sistema prova | E2E prova | Alvo de hoje |
|---|---|---|---|---|---|
| `wyd-protocol` | round-trip, cabeçalho, erro tipado | bytes dourados sintéticos (`pacotes`) | — | fluxo real via `bots` | 3 alvos (`contrato`, `integracao`, `propriedade`), 28 layouts, 111 testes verdes, gerador versionado; captura real/golden pendentes |
| `wyd-net` | buffer por conexão, classificação de erro e limites | codec falso + porta falsa | duas conexões sem vazamento de estado; flood contido | `bots` conectando | 6 alvos + guarda, 78 testes verdes; limites medidos (`LNET-01` fechada, 2026-12-17); handshake real provado no e2e do `wyd-server` |
| `wyd-core` | regra isolada com semente fixa | repositório falso, sem banco | tick completo determinístico | `bots` em fluxo | 8 arquivos de teste (20 lib + 48 unidade = 68 testes verdes); `C0`–`C4`, `C6` e `Q-CORE-5`; guardas em `tests/qualidade/guardas.rs` |
| `wyd-sim` | vetor de entrada e saída por fórmula | fixture `tests/fixtures/cenario/cenario.json` (paridade) e guarda `tests/qualidade/guardas.rs` (IO/teto 300) | — | — | 4 alvos (`aplicacao`, `cenario`, `contrato`, `propriedade`), 11 `.rs` de teste (1083 linhas), 70 testes verdes; 5 fórmulas, 39 vetores |
| `wyd-db` | função de migration, provision | Postgres real, não mock | aplicar do zero e reverter | `admin`/`portal` contra banco migrado | 149 `.rs`, 43 migrations, 111 tabelas, 7 seeds, `SCHEMA_VERSION = 43`; 77 testes de sistema em PG17 (13 cenários `CoreRepository`); 3 bloqueadas externas |
| `wyd-server` | configuração, ciclo de vida e controle | HTTP do controle: `200` com ack, `401`/`403` sem escrita | dois canais isolados | `bots` por canal | 194 `.rs`; 422 testes listados sem `pg`/442 com `pg` (20 de sistema, executados em PG17 descartável em 2026-12-23); login CPSock, seleção/entrada em cena, movimento (`LSIM-09`) e spawn pela última cidade (D1–D5) implementados; `Restart` com `Action Effect=1`; `tests/e2e/login_com_dsn.rs` |
| `wyd-admin` | regra de custódia e permissão | HTTP de C4, 14 rotas | fluxo de staff | Playwright (obrigatório, `AGENTS.md` §8) | 125 `.rs` (12.967 linhas), 29 arquivos de teste, 0 chamadas `sqlx` em `src/`; `P0`–`P6` |
| `wyd-portal` | cálculo de preço/filtro e regras de conta | HTTP das 23 rotas de API e leitura por view | fluxo de armaria e mercado | E2E Node contra PostgreSQL real (não Playwright) | `P0`–`P7`; 129 arquivos em `src/`, 22 em `tests/` (13 E2E), 19 páginas, 23 rotas; 19 testes unitários em 3 arquivos (2026-12-18); carga de 10 mil anúncios não medida |
| `wyd-launcher` | verificação de hash/assinatura e lista de canais | manifesto assinado + lista contra fixture | patch aplicado em árvore de teste | nativo, script de fumaça | 71 `.rs`, 23 arquivos de teste, 171 verdes (77 de `src/`; `adaptador/processo/{mod,apoio,testes}.rs`) + 66 da UI (13 `.rs`); `U5` e `LLCH-04` pendentes; distribuição de conteúdo segue congelada por decisão do dono |
| `wyd-client` | parsing do registro medido | captura aceita contra ficha | — | Playwright no site que publica o registro | CLI `wyd-captura` com 51 testes verdes; captura A1 real não executada |
| `wyd-bots` | gerador de cenário e perfil | codec real em modo cliente | — | **é o próprio E2E** | 37 `.rs`, 6 `.rs` de teste e 79 testes verdes (33 lib, 11 contrato, 12 cpsock, 5 jogo, 18 sistema); clientes HTTP e CPSock com prazos e teto de corpo desde 2026-12-18; `LBOT-05` `H`; escada de jogo `LBOT-03` pendente |
| `wyd-docs` | — | — | — | build + `verificação automática` + contagens | verificação ativo (é o teste do sistema) |
| `wyd-ops` | validação de workflow e compose | build de imagem no CI | `compose up` do site | deploy publicado | suíte Python de 29 arquivos (remedida em 2026-12-11) e testes Node (`notificacao`), o segundo arquivo sendo a guarda de CI do harness `e2e-fronteira`; contrato, integração e sistema sem arquivo; pipeline escrito, 0 execução |

**Verificação de teste do projeto:** nenhuma frente fecha issue sem o alvo da sua linha existindo e verde; o
E2E de `portal` e `client` é Playwright, o resto é Rust. Carga só entra depois do E2E de fio verde.

### 7.7 Ordem de execução (ondas)

| Onda | Conteúdo | Pré-requisito | Verificação de saída |
|---|---|---|---|
| **A — fio e dado** | `protocol` `0.1.0` (quadro + DTO), `db` `SCHEMA_VERSION` 43 | nenhum | round-trip verde; migrations aplicam do zero e revertem (medido 2026-12-23: 40/40 aplicadas, 111 tabelas, 7 seeds, ledger 40 e reaplicação sem duplicar) |
| **B — cálculo** | `sim` com as fórmulas da `0.1.0` e vetores | lista decidida (`LSIM-01`); versão da fórmula decidida (`LSIM-02` = A); formato/local dos vetores decidido (`LSIM-03` = A); **medido 2026-12-17:** dano, acerto, drop, economia e deslocamento implementados com fixture golden (8+7+9+7+8 = 39 vetores) e `cargo test -p wyd-sim` = 70 testes verdes; `LSIM-08` segue provisória e `LSIM-09` fechada com a expressão A | determinismo provado por vetor para as cinco fórmulas |
| **C — loop jogável** | `net` + `core` + `server`, um canal; desde 2026-12-27 inclui as frentes 1–5 do `GAP_INVENTORY.md` §Revisão de 2026-12-27 (cidade viva/NPCs+lojas, combate/progressão, personagem completo, classes/linhagens/transformações e quest Campo de Treinamento) | login/seleção/entrada em cena e movimento implementados (`LPRT-03`/`LPRT-06` fechadas como escopo/registro; `LPRT-09` decidido); captura A1/golden pendentes | login e movimento em dois canais; `503` do controle testado; aceite final: cliente 7662 completa o Campo de Treinamento |
| **D — web** | `admin` e `portal` contra o banco migrado | onda A | 15 `RF-ADM` e 33 `RF-POR` cobertos; Playwright verde |
| **E — cliente e distribuição** | `client` (captura aceita), `launcher` (manifesto), `bots` (carga) | onda C | captura com ficha aceita; patch aplicado; cenário de carga medido |
| **F — operação** | `ops`: imagem, deploy, observabilidade | ondas C e D | `compose up` do servidor; dashboard com métrica real |

A fatia mínima da onda C — login, entrada no mundo e um passo, com as 7 mensagens, os cenários/6
capturas e os
critérios C1–C7 — está detalhada em `wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md` (`P`,
2026-11-23). Ela serve à verificação desta tabela e não o altera.

A ordem não é cronograma: é **dependência**. `docs` atravessa todas as ondas porque publica o
planejamento de cada uma, e por isso a verificação editorial (`AGENTS.md` §4) roda em toda entrega.

### 7.8 O que este mapa não decide

- Não atribui data, sprint nem responsável nominal a nenhuma onda — isso é `wyd-ops`/produto.
- Não fecha lacuna: cada ID fecha no `lacunas.md` do seu dono.
- Não declara cobertura funcional: sem catálogo, a cobertura segue “não medido” (§1.5).
- Não transforma proposta em decisão: `proposto` continua `proposto` até o dono aprovar.

---

## 8. Layout do repositório e dono de cada artefato (revisto em 2026-11-23)

> Esta é a seção **dona do layout físico** do repositório: onde cada tipo de artefato mora, qual
> sistema responde por ele e por que aquele lugar. Ela nasceu de uma dúvida concreta — “o Dockerfile
> mora em `wyd-ops/` ou na raiz?” — respondida de duas formas diferentes em 2026-11-22. As outras
> páginas **citam** esta seção em vez de repetir a tabela. A árvore foi medida em 2026-11-22 e o
> Compose/override foram rechecados em 2026-11-23; pasta que só tem `.gitkeep` está marcada como
> reservada, não como implementada.

### 8.1 A regra em uma frase

`planejamento-0.1.0/` é **só documentação** (`AGENTS.md` §5, item 6). Artefato executável mora na pasta real do
projeto, na raiz: `crates/<sistema>/` para Rust, `wyd-portal/` para o Next.js, `wyd-docs/` para o
site e `wyd-ops/` para imagem, Compose e CI. Os arquivos que ficam na raiz porque a **ferramenta** os
procura ali estão em §8.3 e na página autoritativa (`wyd-ops/docs/estrutura-de-pastas-e-modulos.md`
§2.4), não porque a raiz seja a casa natural deles.

### 8.2 Artefato, lugar e dono

| Artefato | Onde mora | Dono | Estado (2026-11-22; Compose/CI em 2026-11-26) |
|---|---|---|---|
| plano do sistema: dashboard, `lacunas.md`, `docs/` | `planejamento-0.1.0/<sistema>/` | o próprio sistema | 13 pastas; os oito planos de camadas foram aceitos em 2026-12-15 e executados (pendências em `GAP_INVENTORY.md`) |
| Dockerfile da imagem do site | `wyd-ops/wyd-docs.Dockerfile` | `wyd-ops` | escrito; build medido em 2026-11-23; publicado no GHCR em 2026-11-26 (run `45827609542`) |
| `docker-compose.yml` | raiz | `wyd-ops` | base com todos os serviços (`docs`, `verificação`, `db`, `db-test`, `db-init`, canais, `gateway`, `portal`), **sem `build:`**; porta, volume, rede `wyd` e perfil declarados uma vez, e todo valor de ambiente vindo do `.env` (2026-12-09) |
| Dockerfiles dos serviços em esqueleto | `wyd-ops/wyd-server.Dockerfile`, `wyd-ops/wyd-admin.Dockerfile`, `wyd-ops/wyd-portal.Dockerfile` | `wyd-ops` | escritos em 2026-11-26; imagem do `server` construída e sondada em loopback |
| `docker-compose.override.yml` | raiz | `wyd-ops` | carregado automaticamente; **só sobrescreve** o que é de dev: `build:` de cada Dockerfile, tag `:dev`, `pull_policy: build` e `restart: "no"` (2026-12-09) |
| `docker-compose.monitoring.yml` | raiz | `wyd-ops` | **opt-in** (`-f`) e perfil `monitoring`: Prometheus, Loki, Alloy e Grafana na rede `wyd`, portas em loopback (2026-12-09) |
| `.dockerignore` | raiz | `wyd-ops` | escrito; tira `wyd-client/` (567 MB), `referência do jogo` e artefatos de build (`target`, `.next` e `node_modules` do portal) do contexto |
| workflow de CI | `.github/workflows/` | `wyd-ops` | 6: `ci.yml` (checks por estágio), `pages.yml`, `code-stable.yml`, `images.yml`, `release.yml` e `issue-status.yml` (2026-11-28) |
| action composta | `.github/actions/<nome>/action.yml` | `wyd-ops` | 7: `docs-check`, `verificação-agregado`, `imagem`, `resultado`, `setup-rust`, `testes-pg` e `testes-rust` (2026-11-28) |
| crate Rust | `crates/<sistema>/` | o sistema | membros do workspace único da raiz (`ADR-OPS-0001`, 2026-12-04); 11 membros (10 crates + `wyd-client/tools`) com comportamento em 2026-12-17 |
| site Zensical: montagem, configuração, verificação | `wyd-docs/` | `wyd-docs` | implementado, build estrito e verificação verdes |
| portal Next.js | `wyd-portal/` | `wyd-portal` | app Next.js 16 com `P0`–`P7` concluídos (19 páginas, 23 rotas, 129 arquivos em `src/`, 22 em `tests/`; 2026-12-18), imagem em `wyd-ops/wyd-portal.Dockerfile`; clientes HTTP de saída com prazos/teto configuráveis (`WYD_HTTP_*`); `G-18` (cash shop) externo |
| binários do cliente real | `wyd-client/files/` | `wyd-client` | existem, ignorados pelo git; patch versionado ainda não existe |
| ferramenta de captura do cliente | `wyd-client/tools/` | `wyd-client` | CLI `wyd-captura` implementada (51 testes; duas sessões ECAP simultâneas desde 2026-12-17); `ECAP`/peer implementados no `wyd-server`; capturas reais executadas em 2026-12-20/21 (A1 completa em 2026-12-21; 6 completas, 0 aceitas) |
| peer de captura A1 | `docs/specs/endpoint-de-captura.md` | `wyd-server` + `wyd-protocol` | peer A1 implementado no `wyd-server` (opção A; `LSRV-05`); condição C reprovada em 2026-11-23; capturas reais executadas em 2026-12-20/21 (A1 completa em 2026-12-21; 0 aceitas; sem segunda leitura independente) |
| migration SQL | `crates/wyd-db/migrations/` | `wyd-db` | **43** `.sql` (`0001`–`0043`, sem os sete seeds, que ficam em `crates/wyd-db/seeds/`), aplicados do zero pelo runner (`SCHEMA_VERSION = 43`, ledger 43, 111 tabelas; recontado em 2026-12-31); as páginas continuam em `planejamento-0.1.0/wyd-db/migrations/*.md` |
| segredo local | `.env` na raiz, ignorado | quem opera | existe; nunca lido nem versionado |
| referência | `referência do jogo`, ignorado pelo git | ninguém — é nível 4, referência | existe; nunca é fonte |
| skills de agente | `.agents/skills/` | o time | existe, com comuns em `comuns/` e de sistema em `wyd-<sistema>/`; roteador em `.agents/skills/README.md`; memória no MCP `freebuff-memory`, sem arquivo no repositório |

Não existe `crates/wyd-client`, `crates/wyd-docs`, `crates/wyd-ops` nem `crates/wyd-portal`: esses
quatro sistemas não são crate Rust — o cliente é artefato binário, o site é Python/Zensical, o portal é
Next.js e o `wyd-ops` é Dockerfile, Compose e CI.

### 8.3 Arquivos de raiz exigidos ou descobertos automaticamente pelas ferramentas
**Sem arquivo no repositório:** `compose.yaml` — caminho planejado (ou nome de referência citado como referência); nenhum desses arquivos está versionado hoje.

| Arquivo | Por que fica na raiz | O que quebraria se mudasse |
|---|---|---|
| `docker-compose.yml` | `docker compose` procura `compose.yaml` ou `docker-compose.yml` no diretório de trabalho | todo comando viraria `docker compose -f wyd-ops/docker-compose.yml …` (caminho **hipotético**, que não existe hoje); o caminho usado na operação e na documentação deixaria de existir |
| `.dockerignore` | o Docker lê o arquivo na **raiz do contexto**, e o contexto é a raiz do repositório (a montagem, `make doc-build`, lê `planejamento-0.1.0/`) | `wyd-client/` (567 MB) e `referência do jogo` entrariam no contexto; build mais lento e imagem maior |
| `.github/workflows/` | caminho fixo do GitHub Actions | workflow não é encontrado; não existe alternativa de caminho |
| `docker-compose.override.yml` | o Compose carrega automaticamente o nome convencional de override ao rodar com o arquivo base na raiz; é o que mantém o `verificação` disponível sem `-f` | se for movido ou renomeado, deixa de ser mesclado; `docker compose  run` passaria a exigir invocação explícita |

`wyd-ops` continua dono do Compose compartilhado, do `.dockerignore` e dos workflows. O override é
ferramenta local — o `verificação` — e não transfere a responsabilidade do Compose base. `wyd-ops/` continua sendo a pasta de implementação do sistema, enquanto estes caminhos
de raiz são exceções por exigência ou convenção de descoberta da ferramenta.

**Caminho padrão e caminho de desenvolvimento (`V`, 2026-12-09):** o Compose base consome a imagem
publicada — `docker compose -f docker-compose.yml pull docs` e `up -d docs` — e **não tem
`build:`**. O build da árvore de trabalho mora no **override**, carregado automaticamente: troca a
tag para `:dev`, adiciona `build:` e `pull_policy: build` e fixa `restart: "no"`. `make docs-up` e
`make rollback` usam só o base, porque `pull` de uma tag `:dev` não existe no GHCR. O `pull` real foi
provado em 2026-11-26 com as tags `f271caa` e `0c4a612`; o histórico de medição local está em
`planejamento-0.1.0/wyd-ops/plano-imagem-e-compose-do-site.md` §5.1.

| Ajuste do override | Efeito |
|---|---|
| `image: …wyd-docs:dev` | o build local não usa a tag `:latest`, então não se confunde com a imagem publicada no GHCR |
| `pull_policy: build` | `up` constrói da árvore de trabalho em vez de puxar imagem antiga |
| `restart: "no"` | o serviço de desenvolvimento não reinicia sozinho depois de `down` ou de falha |

Porta (`${WYD_DOCS_PORT:-8000}:8000`), contexto e rede continuam vindo do Compose base — nenhum
dos três arquivos duplica o Dockerfile. Medido: `docker compose config` sem
perfil lista só `docs` e a imagem `:latest`; o dev file produz `:dev` com `pull_policy: build`, sobe
em HTTP 200 e `down` sai 0. Decisão do dono em 2026-11-23: **produção não roda na máquina de
desenvolvimento**.

**Verificação de documentação:** o site é montado e validado por `make doc-build` (Zensical `--strict`).

```bash
make doc-build
```

O build do site é nativo do Zensical na árvore de trabalho: `make doc-build` valida links e âncoras com `--strict`. O runtime da imagem publica apenas `site/` e não executa verificação documental.

**Estado real do CI (`V`, 2026-11-26):** o job de imagem (então `docs-image`, hoje `imagem-docs` no `ci.yml`) foi integrado em `develop` pelo PR
[#205](https://github.com/lucascantarelli/wyd/pull/205) (squash `0c4a612`) e a execução
[`45827609542`](https://github.com/lucascantarelli/wyd/actions/runs/45827609542) publicou no GHCR
`:0c4a612…`, `:develop` e `:latest`, com SBOM SPDX, provenance SLSA v1 e smoke HTTP 200. O Compose
puxa a imagem sem construir. O rollback foi exercitado com as tags publicadas `f271caa` e
`0c4a612`, ambas servindo HTTP 200 sem build local. O histórico de ensaio local de 2026-11-23
permanece em `planejamento-0.1.0/wyd-ops/plano-imagem-e-compose-do-site.md` §5.1; a prova de
publicação e rollback está em §5.2.

### 8.4 O que existe só como lugar reservado

| Pasta | Conteúdo | Significado |
|---|---|---|
| `planejamento-0.1.0/<sistema>/src/` | `.gitkeep` | árvore de código planejada; o código real mora em `crates/<sistema>/` ou na pasta do sistema (2026-11-26) |
| `planejamento-0.1.0/wyd-admin/src/` | `.gitkeep` | árvore de código planejada e vazia |
| `wyd-client/tools/` | crate CLI `wyd-captura` | implementado (51 testes verdes; duas sessões ECAP simultâneas desde 2026-12-17); `ECAP`/peer no `wyd-server`; captura A1 não executada |
| `planejamento-0.1.0/wyd-db/{prompts,skills}/` | vazias no disco | reservadas; sem arquivo, não são versionadas. As páginas de teste moram em `wyd-db/specs/` (2026-12-07) |
| 10 dos 13 sistemas | `docs/` + dashboard | `src/`, `prompts/` e `skills/` só são criadas onde o dono abriu uma pergunta própria |
| `planejamento-0.1.0/wyd-ops/` | `docs/` + `lacunas.md` + `plano-imagem-e-compose-do-site.md` | tem `lacunas.md` e plano diretor (7 `RF-OPS` + 5 `RNF-OPS`, 6 fatias); implementação de CLI/verificação e dashboard seguem parciais (`GAP_INVENTORY.md`) |

`planejamento-0.1.0/wyd-db/src/` tem `dsn.md`, `migrate/` e `provision/`: são páginas que descrevem
módulos, não implementação. A regra de §8.1 vale por conteúdo, não por nome de pasta.

### 8.5 O que não existe e não deve ser criado por analogia

- **Pasta top-level `docker/`.** É o layout de referência (`referência do jogo`), não do
  planejamento novo. O Dockerfile do projeto mora no `wyd-ops/`; a pasta `docker/` foi removida em
  2026-11-22 depois de a imagem ter sido construída nela por engano.
- **Pasta top-level `tools/`.** Foi citada por versão anterior de AGENTS.md, nunca existiu e não é
  necessária: ferramenta nasce na pasta do sistema dono (`make doc-build` é o exemplo).
  `wyd-client/tools/` é um caminho específico aprovado em LCLI-04 e listado em §8.2/§8.4; isso não
  autoriza criar uma pasta compartilhada na raiz.
- **`crates/wyd-{client,docs,ops,portal}`.** Ver §8.2: esses sistemas não são crate.

Referências a `referência do jogo` em páginas de planejamento são legítimas e apontam para a
árvore ignorada de referência; não são referência a uma pasta `docker/` do projeto novo.

### 8.6 Como verificar

> A verificação operacional é `make layout` (página autoritativa:
> `wyd-ops/docs/estrutura-de-pastas-e-modulos.md` §6). Ela confere a árvore inteira, não só os
> exemplos abaixo.

```bash
# 1. nenhum artefato executável dentro do planejamento (saída vazia)
find planejamento-0.1.0 -type f \( -name '*.rs' -o -name '*.sql' -o -name '*.ts' \
  -o -name '*.py' -o -name '*.sh' \)

# 2. Dockerfiles do projeto novo: todos em wyd-ops/ (docs, server, admin e portal)
find. -name '*Dockerfile*' -not -path './acervo de referência do jogo' -not -path './.git/*'

# 3. layout completo, com a lista de desvios
make layout

# 3. nenhuma referência a pasta top-level docker/ (só acervo de referência do jogo pode aparecer)
grep -rn 'docker/' --include='*.md' --include='*.yml' --include='*.yaml'. \
  | grep -v 'acervo de referência do jogo' | grep -v '\.build/'
```

### 8.7 Organização de código, testes e operação por sistema (aprovada, 2026-11-25)

> **Estado: aprovada em D-04 = A em 2026-11-25.** Esta subseção define o alvo verificável de
> organização para os 13 sistemas e o checklist de D-04 = A. Ela **não cria pasta, código ou teste**;
> a árvore de cada sistema só nasce depois da página `aceita` e da aprovação do dono (`AGENTS.md` §5,
> item 1). A auditoria por sistema está em `wyd-ops/auditoria-de-organizacao.md`: na medição de
> 2026-11-24, **2 de 13** passaram (`wyd-db` e `wyd-admin`) e **11** ainda não; a segunda passada de
> 2026-11-25 fechou **13 de 13**. Naquela medição, `crates/wyd-db` era o único crate com código e os
> outros 8 `crates/*` tinham apenas `.gitkeep`, **10** sistemas não tinham `RF` numerado e `wyd-ops` não
> tinha plano diretor; em 2026-11-26 os 10 crates já têm esqueleto (`Cargo.toml`, `Cargo.lock`,
> `src/lib.rs` e módulos reservados), sem comportamento de domínio, e `wyd-admin` tem `src/` e `tests/`
> reservados. **D-05 = A foi aprovada em 2026-11-25**; o
> plano de migração para o workspace, toolchain, Makefile e digests está em
> `wyd-ops/plano-migracao-d-05.md` e ainda não foi executado.

#### Princípios que valem para todos

1. **Dependência aponta para dentro.** Regra de negócio não importa banco, HTTP, filesystem, relógio ou
   rede. A borda (binário, handler, adapter) conhece o interior; o interior não conhece a borda.
2. **Contrato antes de implementação.** Cada sistema declara o que consome e o que fornece, com dono
   nomeado. Tipo compartilhado mora no sistema dono do contrato — não em uma pasta “comum”.
3. **SOLID com problema nomeado.** Interface (porta) nasce quando há mais de uma implementação real ou
   quando o teste precisa isolar I/O; não se cria abstração para uma única chamada. `utils`, `helpers`,
   `common` e “base” sem dono são proibidos.
4. **Clean Architecture sem cerimônia.** Camadas existem para isolar dependência, não para duplicar tipo.
   Sistema puro (`protocol`, `sim`) não ganha `adapter/`; sistema com I/O (`db`, `net`, `core`,
   `server`, `admin`) separa domínio, aplicação e adaptador.
5. **Teste é parte do desenho.** Cada alvo declara o que prova, o dado que precisa e o comando; teste
   não é pasta criada depois do código.
6. **Operação é um sistema.** Imagem, Compose, workflow, segredo, ambiente e rollback têm lugar e dono
   antes do primeiro deploy.

#### Rust: um crate por sistema

`crates/<sistema>/` é a fronteira do crate. O alvo, quando o sistema tiver I/O:

```text
crates/<sistema>/
├── Cargo.toml                 # membro do workspace (D-05 = A aprovada), edição e lints declarados
├── src/
│   ├── lib.rs                 # API pública; nada de regra ou I/O por conveniência
│   ├── domain/                # tipos, invariantes e regras puras; sem sqlx/http/tokio/fs
│   ├── application/           # casos de uso e portas (traits); sem adaptador concreto
│   ├── adapter/               # PostgreSQL, HTTP, filesystem, relógio; implementa as portas
│   └── bin/<sistema>.rs       # composição: lê config, monta adapter e chama aplicação
├── tests/
│   ├── contract_<alvo>.rs     # contrato entre sistemas, com dublê/fixture
│   ├── system_<alvo>.rs       # sistema + PostgreSQL/HTTP reais, isolado
│   └── fixtures/              # dado versionado e legível; sem segredo
└── migrations/                # só wyd-db; SQL é artefato do sistema, não do planejamento
```

- Sistema **puro** (`wyd-protocol`, `wyd-sim`): `src/` com módulos por responsabilidade e testes
  unitários inline; `tests/contract_*` quando houver contrato; **não** cria `adapter/` vazio.
- `wyd-db` já tem `src/dsn.rs`, `src/migrate/` e `src/provision/` planejados; o padrão vale para o
  código novo e não obriga renomear página `aceita`. `dsn` é utilitário de configuração, não domínio.
- `wyd-client/tools/` é a exceção aprovada para a CLI de captura (`LCLI-04`); o crate continua em
  `crates/` quando a ferramenta virar crate, não em `tools/` na raiz.
- Nenhum crate nasce com `unsafe`; `unsafe_code = "forbid"` é o padrão do `wyd-db` e deve ser repetido
  salvo decisão registrada.

#### Portal Next.js

```text
wyd-portal/
├── src/app/                   # rotas e Server Components; sem SQL direto na página
├── src/<módulo>/              # auth, banco, bff, admin, cache, monitoramento, observabilidade
├── tests/                     # contrato, integração, e2e e acessibilidade
└── public/                    # assets estáticos
```

O BFF é a única borda que fala com `wyd-db`/`wyd-admin`; a página não recebe DSN nem credencial. O
portal não importa crate Rust: consome contrato HTTP/JSON documentado no sistema dono.

#### Site, operação e cliente

| Sistema | Árvore alvo | Regra |
|---|---|---|
| `wyd-docs` | `docs/`, `zensical.toml`, `redirects.tsv` e `tests/`; o CLI e a montagem em `make doc-build/`; site gerado fora do git | script de documento mora no `wyd-docs`; nada de `.py` em `planejamento-0.1.0/` |
| `wyd-ops` | `wyd-ops/wyd-docs.Dockerfile`, `wyd-ops/wyd-server.Dockerfile`, `wyd-ops/wyd-admin.Dockerfile`, `wyd-ops/wyd-portal.Dockerfile`, `scripts/`, `tests/smoke/`; workflows em `.github/` | quatro Dockerfiles; Compose na raiz por descoberta da ferramenta (§8.3); imagem por digest (D-05 = A aprovada) |
| `wyd-client` | `wyd-client/tools/` (CLI), `files/` ignorado, `tests/` da CLI | binário do cliente nunca é versionado; patch e manifesto têm hash |
| `wyd-admin` | `crates/wyd-admin/` quando virar Rust; HTTP/JSON interno | mesma separação domínio/aplicação/adaptador; auditoria não mora no handler |
| `wyd-launcher` | `crates/wyd-launcher/` (Tauri/Rust) + `tests/` | assinatura e updater testados antes de publicar |

`crates/wyd-client`, `crates/wyd-docs`, `crates/wyd-ops` e `crates/wyd-portal` não existem e não devem
ser criados por analogia (§8.5).

#### Testes: alvo, prova e comando

| Tipo | Onde | O que prova | Comando |
|---|---|---|---|
| unitário | inline `#[cfg(test)]` no módulo | regra pura, erro tipado, borda de cálculo | `cargo test --lib` |
| contrato | `tests/contract_<alvo>.rs` | forma e erro do contrato entre dois sistemas | `cargo test --test contract_<alvo>` |
| sistema | `tests/system_<alvo>.rs` | adapter + PostgreSQL/HTTP reais, isolamento | `cargo test --test system_<alvo> -- --test-threads=1` |
| E2E | `tests/e2e/` do portal/cliente | fluxo de jogador no navegador/cliente | Playwright, uma suíte por fluxo |
| fumaça de ops | pipeline de imagens | imagem sobe, healthcheck responde, rollback para | comando do `wyd-ops` |

Regras: dado de teste tem factory; `sleep` não sincroniza; estado global não vaza entre testes; `SKIP`
silencioso reprova; cobertura de **85%** é medida na verificação do sistema, não no job `cobertura` do `ci.yml`
(D-02 = B). Teste que depende de segredo usa variável de ambiente e falha de forma legível quando ela
falta.

#### Operação e versões

- Workspace Rust na raiz, `rust-toolchain.toml`, `Makefile` e **um** `Cargo.lock` por D-05 = A
  (aprovada em 2026-11-25; execução em `wyd-ops/plano-migracao-d-05.md`). Enquanto o plano não for
  executado, o crate existente continua com o lock próprio e o CI o referencia explicitamente.
- Imagem de CI e de runtime fixada por **digest** por D-05 = A (aprovada em 2026-11-25); o plano
  `wyd-ops/plano-migracao-d-05.md` resolve os digests. As cinco bases externas — `postgres:17`,
  `python:3.15-slim`, `rust:1.100-slim-bookworm`, `debian:bookworm-slim` e `node:26-alpine` — entram
  por tag **e** digest no Dockerfile, no Compose e no `ci.yml` (`V`, 2026-11-29); a dívida de pin
  fechou, e a tabela que registra cada digest e a política de retenção é
  `wyd-ops/docs/devops/index.md` §5.1.
- Workflow com permissão mínima, action por SHA e segredo só em secret; nenhum segredo em documento,
  log ou artefato.
- Toda imagem tem healthcheck; todo deploy tem rollback; nenhum ambiente de produção em free tier
  (`AGENTS.md` §9).

#### Checklist para declarar “organização definida” (D-04 = A)

Um sistema só recebe o carimbo depois de mostrar, no documento dono:

1. fronteira em uma página: o que faz, o que não faz e quem é dono de cada exclusão;
2. contratos com forma, direção, erro, timeout e dono;
3. árvore de `src/`, `specs/` e operação (ou ausência justificada de operação própria);
4. requisitos com ID e critério de aceitação verificável;
5. plano de teste com alvos, dados, isolamento e comando;
6. roadmap com DoD executável por issue;
7. dashboard que mede páginas, requisitos, issues e verificação;
8. comando de verificação que falha de verdade.

`wyd-ops` acrescenta runbook, ambientes e rollback; `wyd-portal` acrescenta a fronteira do BFF;
`wyd-client` acrescenta direitos, hash e segunda leitura. **Nenhum sistema é declarado organizado por
simetria:** os **13** passam pelo checklist, um a um, e a ausência de `RF` ou de plano diretor reprova.
A auditoria de 2026-11-25 declarou **2 de 13** organizados (`wyd-db` e `wyd-admin`); os **11** restantes
e a lacuna exata de cada um estão em `wyd-ops/auditoria-de-organizacao.md` §2–§3.

#### O que não fazer

- Criar pasta vazia “para simetria”, `docker/` ou `tools/` na raiz (§8.5).
- Colocar `.rs`, `.sql`, `.ts`, `.py` ou script executável em `planejamento-0.1.0/` (`AGENTS.md` §5,
  item 6).
- Criar crate compartilhado, `utils` ou “core comum” sem sistema dono e contrato.
- Implementar antes de a página que descreve o arquivo estar `aceita`.
- Tratar cobertura de linha como prova de capacidade: a verificação funcional é do sistema.

#### Como verificar

```bash
# 1. um crate por sistema, sem manifesto órfão
find crates -maxdepth 2 -name Cargo.toml | sort

# 2. nenhum executável dentro do planejamento (saída vazia)
find planejamento-0.1.0 -type f \( -name '*.rs' -o -name '*.sql' -o -name '*.ts' -o -name '*.py' -o -name '*.sh' \)

# 3. o padrão de cada crate: API pública, domínio e teste declarados
cargo metadata --manifest-path crates/wyd-db/Cargo.toml --no-deps --format-version 1 >/dev/null

# 4. verificação do sistema (documentação) e do código
make doc-build
cargo test --manifest-path crates/wyd-db/Cargo.toml --lib
```
