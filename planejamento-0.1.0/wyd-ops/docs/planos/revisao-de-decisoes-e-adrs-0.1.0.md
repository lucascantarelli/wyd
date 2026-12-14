# Revisão de decisões e ADRs — `deprecated` × OpenWYD × 0.1.0

> Pergunta: "quais decisões já tomadas no `deprecated` e no OpenWYD continuam válidas na `0.1.0`, quais se perderam no caminho e quais precisam de decisão do dono?"
> Público: arquitetura, donos dos 13 sistemas, produto e agentes
> Dono: `wyd-ops` (processo e registro); cada decisão citada é do sistema dono, e o índice global de ADR é de `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Base: `AGENTS.md` §3–§5; `planejamento-0.1.0/wyd-0.1.0.md` §1 e §2; `deprecated/docs/arquitetura/adr/`; OpenWYD (`Jean1dev/w2pp-OpenWYD`, `main`); índice global de ADRs; árvore de `crates/` e `planejamento-0.1.0/` em 2026-12-05
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-05) — revisão de leitura, sem decisão nova. Ela **não** aprova ADR, **não**
fecha lacuna e **não** altera código. As propostas da §8 esperam o "sim" do dono (`AGENTS.md` §5, item 8).

**Níveis de afirmação nesta página**

| Nível | Fonte local |
|---|---|
| `V` | comando, arquivo ou árvore, com caminho e data de 2026-12-05 |
| `H` | item do `deprecated` ou do OpenWYD que a `0.1.0` ainda não reverificou; a lacuna que o fecha é citada |
| `P` | planejado na `0.1.0`, sem código |

Material do `deprecated` e do OpenWYD é **referência** (`AGENTS.md` §3, nível 4): inspira, não decide. Toda
linha marcada `H` continua hipótese até existir captura, teste ou decisão registrada na árvore nova.

---

## 1. Método e fontes medidas

| Fonte | O que foi lido | Data |
|---|---|---|
| `deprecated/docs/arquitetura/adr/` | **31 ADRs** (`0001`–`0031`; `0031` é `proposta`, as demais `aceita`) e o `README` do índice | 2026-12-05 |
| `deprecated/docs/audit/` | `00-executive-summary.md`, `05-feature-parity-matrix.md`, `14-rust-architecture-audit.md`, `16-test-strategy.md` | 2026-12-05 |
| `deprecated/docs/rust/` | `08-checklist-funcionalidades.md`, `09-duplicidades.md` | 2026-12-05 |
| OpenWYD (`Jean1dev/w2pp-OpenWYD`, `main`, commit `f0f79bf7`) | `README.md`, `CLAUDE.md`, `docs/game.md`, `docs/migration/` (árvore), `docs/agents/`, `development-guidelines/` (2 guias, ~68 KB), `.agents/skills/openspec-*` | 2026-12-05 |
| Projeto novo | índice global de ADRs (**25 aceitos**), `planejamento-0.1.0/` (408 `.md`; **387** cabeçalhos `> Pergunta:`, já contando esta revisão), `crates/` (10 crates) | 2026-12-05 |

**Medição da árvore nova** (`V`, 2026-12-05):

| Grandeza | Valor | Comando |
|---|---:|---|
| Sistemas | 13 | `find planejamento-0.1.0 -maxdepth 1 -type d` |
| `RF-*` distintos | 147 | `grep -rhoE 'RF-[A-Z]+-[0-9]+' planejamento-0.1.0/<sistema> --include='*.md' \| sort -u \| wc -l` |
| `RNF-*` distintos | 88 | idem para `RNF-` |
| Crates com `src/` | 10 | `find crates -maxdepth 1 -type d` |
| Linhas em `crates/*/src` | 33.569 | `find <crate>/src -name '*.rs' -exec cat {} + \| wc -l` |
| Blocos `#[test]`/`#[tokio::test]` | 762 | `grep -rho '#\[\(tokio::\)\?test\]' <crate>/src <crate>/tests \| wc -l` |
| ADRs aceitos na `0.1.0` | 25 | índice global, §2 |
| ADRs no `deprecated` | 31 | `ls deprecated/docs/arquitetura/adr/*.md` |

Nenhum número desta página é tratado como cobertura funcional: a medida oficial de cobertura continua
sendo `planejamento-0.1.0/wyd-0.1.0.md` §1.5, e ela segue **não medida**.

---

## 2. Verificação das ferramentas da sessão

Toda a análise foi feita com as ferramentas exigidas pela §7 do `AGENTS.md`. O resultado é registro de
execução, não promessa.

| Ferramenta | Teste | Resultado |
|---|---|---|
| MCP `server-memory` | `search_nodes("WYD")` e `read_graph` | a **primeira** chamada devolveu `Connection cancelled`; a segunda respondeu com o grafo (232 observações em `projeto:WYD`). Repetir uma vez antes de declarar falha continua valendo (`mcp:falha-leitura`) |
| MCP `sequential-thinking` | 1 passo, `nextThoughtNeeded=false` | respondeu `isError:false` |
| Integração GitHub | árvore e conteúdo de `Jean1dev/w2pp-OpenWYD` (`GITHUB_GET_A_TREE`, `GITHUB_GET_REPOSITORY_CONTENT`) | respondeu; `main` = `f0f79bf7`; a árvore recursiva vem truncada e precisa de leitura por diretório |
| Integração Slack | `SLACK_SEARCH_MESSAGES` por `WYD` | respondeu 5 de 401 mensagens; canal `wyd-notificações` e `wyd-ci` acessíveis |
| Skills do repositório | `auditar-planejamento`, `manter-adr`, `revisar-entrega`, `atualizar-manifesto` lidas inteiras | contrato de `SKILL.md` presente (frontmatter e seções) |
| Cloud skill | `writing-plans` | carregada |
| Gate local | não executado nesta revisão (leitura) | `make gate-fast` é a verificação obrigatória de quem for aceitar esta página |

Limite declarado: a árvore do OpenWYD foi lida por amostragem dirigida (README, `CLAUDE.md`, `docs/game.md`,
índice de `docs/migration/`, guias de desenvolvimento, skills OpenSpec). Nada do código Go foi executado.

---

## 3. O que cada referência entrega

### 3.1 `deprecated`

| Fato | Medida | Fonte (`V`, 2026-12-05) |
|---|---|---|
| Crates | 9 + `apps/launcher-ui` | `deprecated/docs/audit/00-executive-summary.md` §2 |
| Arquivos `.rs` | 269 em `crates/` | idem |
| Testes | 810 (`#[test]`/`#[tokio::test]`) | idem |
| Migrations | 51 (`0001`–`0050` + README) | idem |
| Opcodes no catálogo | 198, dos quais **103** comparados pelo build 7662 | `planejamento-0.1.0/wyd-ops/docs/planos/planejamento-do-projeto.md` §2.4 |
| Handlers no C++ legado | 63 `case` / 58 arquivos `_MSG_*.cpp` | `deprecated/docs/audit/05-feature-parity-matrix.md` |
| ADRs | 31 (`0001`–`0031`) | `ls deprecated/docs/arquitetura/adr` |

O que o `deprecated` tem e a `0.1.0` **não** tem como artefato: a **matriz de paridade P0–P5** (229
linhas), o **checklist de 94 funcionalidades com prova por linha**, o **inventário de duplicidades** e a
**estratégia de teste com níveis e anti-padrões**. Esses quatro são a base do §4 e do catálogo de gaps.

### 3.2 OpenWYD

| Fato | Valor | Fonte (`V`, 2026-12-05) |
|---|---|---|
| Linguagem e serviços | Go 1.26; `tmServer` (8281 jogo + 80 status), `dbServer` (7514), `binServer` (3000), `webServer` (7600) | `CLAUDE.md` §Architecture |
| Links internos | gRPC com mTLS opcional (`docker-compose.mtls.yaml`) | idem |
| Invariante central | **um único goroutine dono de todo o estado de mundo**, sem lock | `CLAUDE.md` §The single-owner game loop |
| RNG | `rand()` do MSVC reimplementado para paridade byte a byte | idem |
| Layout | offsets explícitos, `STRUCT_MOB` = 816 B, alinhamento natural nos saves | idem |
| Checksum | não rejeitante por padrão; `-reject-checksum` desligado | idem |
| Escrita web | a web **nunca** escreve estado vivo; `delivery_queue` drenada pelo `tmServer` | idem |
| Migrations | embutidas no binário (`*.up.sql`/`*.down.sql`), aplicadas por quem sobe primeiro | idem |
| Documentação de migração | ~40 documentos (`migration-plan`, `game-rules`, `data-formats`, `domain-model`, `flows`, `handler/*`, planos de sistema) | `docs/migration/` |
| Guias de desenvolvimento | `Go-development-guidelines.md` (35 KB) + `guidelines-generate.md` (34 KB) | `development-guidelines/` |
| Fluxo de mudança | OpenSpec (`propose` → `apply` → `archive` → `sync-specs`) em `.agents/skills/` e `.claude/commands/opsx/` | árvore |

O que o OpenWYD tem e a `0.1.0` não tem: **regras de jogo com evidência de linha do C++**, **RNG de
paridade**, **contrato de topologia interna** e um **fluxo de proposta de mudança com spec antes do código**.

---

## 4. Cruzamento dos 31 ADRs do `deprecated`

Legenda de cobertura na `0.1.0`:

- **ADR** — existe ADR aceito no índice global.
- **Código** — a decisão está implementada e a árvore mostra o módulo, mas não há ADR.
- **Parcial** — parte existe, parte está em lacuna aberta.
- **Ausente** — nenhum artefato novo registra a decisão.
- **Divergente** — a `0.1.0` decidiu diferente (ou implementou diferente) sem registrar a troca.
- **Superado** — o próprio legado já substituiu a decisão.
- **Regressão** — a `0.1.0` voltou ao problema que o ADR do legado tinha resolvido.

| ADR `deprecated` | Assunto | Cobertura na `0.1.0` | Evidência nova (`V`, 2026-12-05) |
|---|---|---|---|
| `0001` | Hot Path monolítico por nó | Código | `crates/wyd-server/src/{lifecycle,composition}`; tick em `crates/wyd-core/src/tick`; **sem ADR** |
| `0002` | Estrutura em módulos | Código | árvore por domínio em `wyd-core`, `wyd-server`, `wyd-admin`, `wyd-net`; **sem ADR** |
| `0003` | Patch do cliente e manifesto | ADR | `ADR-LCH-0001`; `crates/wyd-launcher/src/{manifest,canon,signature,verify,patch}.rs` |
| `0004` | ECS manual diferido | Código | `crates/wyd-core/src/{entities,tick}` |
| `0005` | Serialização manual diferida | Código | `crates/wyd-protocol/src/payload/*` com offsets explícitos |
| `0006` | Async diferido | Superado | o legado substituiu por `0021`; a `0.1.0` usa Tokio |
| `0007` | GUI do launcher em Tauri v2 | Código | `crates/wyd-launcher-ui/{tauri.conf.json,src}`; **sem ADR** |
| `0008` | Cold path HTTP/JSON | ADR | `ADR-ADM-0001`; `crates/wyd-admin/src/http/*` |
| `0009` | Conteúdo estático validado no boot | Ausente | nenhum documento novo valida catálogo no boot; seeds `#192`–`#197` bloqueados (`wyd-db`) |
| `0010` | IA de NPC e bots | Código | `crates/wyd-core/src/ai`, `crates/wyd-bots/src/*` |
| `0011` | Estrutura matemática da simulação | ADR | `ADR-SIM-0001` (bps, arredondamento único); `crates/wyd-sim/src/arithmetic` |
| `0012` | Gema no inventário | Ausente | nenhuma ocorrência de regra de gema em `crates/*/src` |
| `0013` | Down seletivo de seed | ADR | `ADR-DB-0002`; alvo `reversibilidade_pg` |
| `0014` | Autoridade server-side | Parcial | contratos de `wyd-net`/`wyd-server`; sem ADR e sem fio provado (`LPRT-03`) |
| `0015` | Inventário autoritativo | Ausente | `wyd-core` sem inventário (`mapa-de-gaps.md` §2) |
| `0016` | IA de NPC determinística | Código | `crates/wyd-core/src/ai`; blocos de teste no crate |
| `0017` | Release e imagem mínima | ADR | `ADR-OPS-0002`, `ADR-OPS-0007`; 4 imagens no CI |
| `0018` | Telemetria e tracing | Parcial | `metrics`/`observability` em `server`, `net`, `admin`, `core`; contrato O2 só na forma (`OPS-03.2`) |
| `0019` | Sancrate e painel do jogador | Parcial | `crates/wyd-admin/src/acoes/economia.rs`; portal sem sancrate |
| `0020` | Versão de cliente no login | Ausente | `client_build` existe no manifesto; gate de versão no login não existe (`EPROD` ausente) |
| `0021` | Tokio + sqlx | Código | `sqlx`/`tokio` em `wyd-db` e `wyd-admin` |
| `0022` | Binários de serviço | Código | `crates/wyd-server/src/bin/{ecap,peer-a1}.rs` |
| `0023` | Moderação, auditoria e economia | ADR | `ADR-ADM-0001`; 11 rotas de ação em `crates/wyd-admin/src/acoes` |
| `0024` | Migrations no boot | Divergente — ADR aceito | `ADR-DB-0003` (aceito, 2026-12-06); runner em `crates/wyd-db/src/migrate/`, sem chamada no boot de `wyd-server`/`wyd-admin` |
| `0025` | Pacotes de cena no payload | Código | `crates/wyd-protocol/src/payload/scene.rs` |
| `0026` | Árvore por domínio no `wyd-server` | Código | `crates/wyd-server/src/{auth,capture,channel,control,health,lifecycle,login,metrics,peer}` |
| `0027` | Árvore por domínio no `wyd-bots` | Código | `coexistence_bot/`, `load_bot/`, `qa_bot/`, `scenario_runner/`, `reporting/` |
| `0028` | Ferramentas em `apps/` e artefatos | Divergente — sem ADR (proposta rejeitada) | `ADR-OPS-0013` (rejeitado em 2026-12-06); sem `apps/`; CLI `wyd-captura` em `wyd-client/tools`, membro do workspace |
| `0029` | `core` consome a matemática de `wyd-sim` | **Regressão** | `crates/wyd-core/Cargo.toml` sem dependência de `wyd-sim`; **4 funções duplicadas**: `attack_power`, `effective_defense`, `damage_after_absorb`, `damage_chain` em `crates/wyd-core/src/combat/mod.rs` e `crates/wyd-sim/src/damage/mod.rs` |
| `0030` | Grupo `wyd-launcher/{core,ui}` | Divergente — ADR aceito | `ADR-LCH-0002` (aceito, 2026-12-06); dois crates irmãos, janela Tauri fora de `default-members` |
| `0031` | Compatibilidade `lvdif` 2/3 | Ausente | nenhuma regra de `lvdif` no planejamento novo (era `proposta` no legado) |

**Contagem (`V`, 2026-12-05):** 6 ADR · 12 Código · 3 Parcial · 5 Ausente · 3 Divergente · 1 Superado ·
**1 Regressão** = 31.

Leitura: **18 de 31** decisões antigas estão efetivamente cobertas (ADR ou código), **9** não têm artefato
novo equivalente e **4** foram trocadas ou perdidas sem registro (3 divergências + 1 regressão). As duas de
maior risco não são as ausentes: são a **regressão de `0029`** (duas fontes da mesma fórmula) e a
**divergência de `0024`** (runner × boot), porque ambas criam dependência silenciosa entre sistemas.

---

## 5. Decisões do OpenWYD que a `0.1.0` não registra

| # | Decisão no OpenWYD | Estado na `0.1.0` | Risco | Dono proposto |
|---|---|---|---|---|
| OW-1 | Um único dono do estado de mundo; nenhum lock; I/O só fora do laço | `wyd-server` tem `lifecycle`/`composition` e `wyd-core` tem `tick`; **nenhum ADR** fixa a regra | I/O de banco no tick ou segundo escritor do mundo | `wyd-server` |
| OW-2 | RNG de paridade (`rand()` MSVC) preservando a ordem de chamadas | `crates/wyd-sim` não tem módulo de RNG de paridade | drop/refino/crítico divergirem do cliente sem gate | `wyd-sim` |
| OW-3 | Layout por offset explícito e alinhamento natural nos saves | código com offsets; `STRUCT_MOB` ainda não provado | layout adivinhado duplicar item | `wyd-protocol` |
| OW-4 | Checksum **não rejeitante** por padrão | `codec/checksum.rs` existe; política de rejeição não registrada | rejeitar checksum quebrar o cliente 7662 | `wyd-protocol` |
| OW-5 | mTLS/gRPC no link interno | a `0.1.0` usa HTTP interno com token (`ADR-ADM-0001`) | divergência de topologia não decidida | `wyd-ops` + `wyd-admin` |
| OW-6 | A web nunca escreve estado vivo; `delivery_queue` drenada pelo jogo | portal lê banco direto; escrita de estado vivo não está proibida em documento novo | lost update e duplicação de item | `wyd-portal` + `wyd-server` |
| OW-7 | Migrations embutidas aplicadas no primeiro boot | runner próprio (`ADR-DB-0002`) | operação com dois caminhos de schema | `wyd-db` |

`OW-3`, `OW-4` já têm decisão equivalente em `ADR-PRT-0001` (build-alvo 7662) na parte de alvo, mas não na
parte de política. `OW-1`, `OW-2`, `OW-5`, `OW-6` não têm ADR e são candidatos nomeados, não decisão tomada.

---

## 6. Gaps de qualidade, SOLID e teste medidos

| # | Achado | Evidência (`V`, 2026-12-05) | Consequência |
|---|---|---|---|
| Q-1 | Fórmula de dano duplicada em dois crates | 4 funções idênticas em `crates/wyd-core/src/combat/mod.rs` e `crates/wyd-sim/src/damage/mod.rs`; `wyd-core` não depende de `wyd-sim` — **corrigido em 2026-12-05** (`LCORE-05`, opção A) | mudar o balanceamento em um lado não derruba o teste do outro — exatamente o defeito que `ADR-0029` do legado fechou |
| Q-2 | Piso de cobertura só no launcher | `status-planejamento.md` §2 item 13: cobertura bloqueante no `wyd-launcher`; `wyd-admin` mede 87,78%; `wyd-client/tools` 86,41%; `core`, `sim`, `net`, `protocol` sem piso | regra de domínio sem gate de cobertura |
| Q-3 | `#![deny(missing_docs)]` desigual | presente em 7 crates (`admin`, `bots`, `core`, `db`, `net`, `server`, `sim`); ausente em `protocol`, `launcher` e `launcher-ui` | padrão de documentação de API não é uniforme |
| Q-4 | Módulos reserva com 1 linha | `wyd-core/src/{events,persistence}` segundo `mapa-de-gaps.md` §2 | contrato anunciado sem comportamento |
| Q-5 | Portal sem teste de navegador | `mapa-de-gaps.md` §3: E2E F1–F11 sem Playwright e sem `npm test` com cobertura | tela não provada, só rota |
| Q-6 | Sem medição de complexidade ou carga | `status-planejamento.md` §2 item 17 declara "Parcial" | "baixa complexidade" continua afirmação sem número |
| Q-7 | Regra de negócio sem fonte única entre `core` e `sim` | mesmo que Q-1: `skills`/`quests`/`combat` no core e fórmulas no sim, sem dependência declarada — o `combat` passou a consumir o `sim` em 2026-12-05; `skills`/`quests` seguem sem dependência declarada | duas fontes por construção (`AGENTS.md` §5, item 5) |

O `deprecated` pagou por Q-1 uma vez (mutação em `wyd-sim` não derrubava o teste do core). A `0.1.0`
repetiu a estrutura antes de ter o teste que denunciaria.

---

## 7. Achados de limpeza da documentação de planejamento

Só entra aqui o que foi conferido contra outra página ou contra a árvore. Divergência de **definição** de
métrica não é erro: é ambiguidade a declarar.

| # | Severidade | Arquivo | O que diz | Evidência contrária | Ação mínima |
|---|---|---|---|---|---|
| L-1 | alta | `planejamento-0.1.0/wyd-launcher/wyd-launcher-0.1.0.md` §"Estado" | "Os **8 `RF-LCH`** … com `RF-LCH-009` e `RF-LCH-010` acrescentados" | `docs/specs/requisitos.md` tem `RF-LCH-001`–`010` = **10** (`V`) | **corrigido em 2026-12-05** |
| L-2 | alta | `planejamento-0.1.0/status-planejamento.md` §2 item 10 e item 11 | cita `wyd-ops-signer` como crate com comportamento e "testes" | crate removido em 2026-12-04 (`mapa-de-gaps.md` §2; `crates/` sem a pasta) | **corrigido em 2026-12-05** (citações removidas) |
| L-3 | média | `planejamento-0.1.0/status-planejamento.md` §3 | `wyd-launcher` "10 RF" está correto; `wyd-db` "(piloto)" não informa contagem | requisitos medem 10 (`V`) | padronizar a coluna com data de medição |
| L-4 | média | `planejamento-0.1.0/wyd-0.1.0.md` §1.1.1 | `wyd-launcher` "8 `RF-LCH`" | 10 (`V`) | **corrigido em 2026-12-05** |
| L-5 | média | várias páginas | "arquivos" do launcher aparecem como 19, 43 e 5 em páginas diferentes | as três medições usam escopos distintos (código, árvore sem `target`, `src`) | declarar o escopo em cada linha, ou citar uma só medição dona |
| L-6 | baixa | `planejamento-0.1.0/wyd-docs/docs/planos/mapa-de-gaps.md` §2 | `wyd-launcher` "5 `.rs` em `src`" | `find crates/wyd-launcher/src -name '*.rs'` = **12** (`V`) | **corrigido em 2026-12-05** (12 `.rs`) |
| L-7 | baixa | `planejamento-0.1.0/wyd-ops/docs/planos/metricas.md` §2 | "9 páginas em `docs/planos/`" | `find` = **13** com as duas páginas novas (`V`, 2026-12-05) | remedir ao aceitar esta revisão |

Duplicidade estrutural que **não** deve ser "corrigida" por reescrita: `mapa-de-gaps.md` (plano × código),
`lacunas.md` por sistema (bloqueios) e `metricas.md` por sistema (números) têm donos distintos e papéis
distintos. A limpeza é remover **repetição de número** e **referência a artefato que não existe mais**, não
fundir as três.

---

## 8. Propostas priorizadas — todas decididas em 2026-12-06

### P0 — antes da próxima fatia de código

| ID | Proposta | Alternativas | Por que agora | Como verificar |
|---|---|---|---|---|
| `P0-1` **executado** em 2026-12-05 (opção A aprovada pelo dono) | `wyd-core` depende de `wyd-sim` e a fórmula de dano mora só no `sim`, como no `ADR-0029` do legado | (a) core depende de sim; (b) sim depende de core; (c) crate `wyd-formula` novo | Q-1/Q-7: duas fontes da mesma regra divergem sem gate | teste de mutação: alterar `wyd-sim` derruba teste do `core`; `grep` sem as 4 funções duplicadas |
| `P0-2` **executado** em 2026-12-06 (`ADR-SRV-0003`) | Registrar `ADR-SRV-0002` (dono único do estado de mundo; I/O fora do tick) | (a) ADR no `wyd-server`; (b) contrato em `componentes.md` | OW-1 é a invariante que sustenta tudo; hoje é prática, não decisão | ADR no índice + teste que falha com I/O no tick |
| `P0-3` **executado** em 2026-12-06 (`ADR-POR-0002`) | Registrar `ADR-POR-0002`/`ADR-SRV-0003`: a web não escreve estado vivo; escrita passa por fila drenada pelo servidor | (a) fila de entrega; (b) API de comando com autorização; (c) manter leitura direta e documentar o risco | OW-6 é risco de duplicação de item, o P0 do legado | teste de concorrência e revisão do `wyd-portal/src/bff` sem `UPDATE` em tabela de jogo |

### P1 — decisões e gates

| ID | Proposta | Verificação |
|---|---|---|
| `P1-1` **decidido** em 2026-12-06 | Registrar as 3 divergências (`0024` runner × boot, `0028` `tools` × `apps`, `0030` grupo do launcher) como ADR de adoção, com o motivo da troca | `ADR-DB-0003` e `ADR-LCH-0002` aceitos; `ADR-OPS-0013` rejeitado em `adr/index.md` §2.1 |
| `P1-2` **decidido** em 2026-12-06 (`ADR-PRT-0002`) | Decidir política de checksum (OW-4) e de versão de cliente no login (`0020`) antes de `EPROD` | ADR + teste de recusa |
| `P1-3` | Estender piso de cobertura a `core`, `sim`, `net` e `protocol`, com o limiar da estratégia de testes | job de cobertura no CI por crate |
| `P1-4` | Uniformizar `#![deny(missing_docs)]` nos 10 crates | `cargo doc` com warning como erro |
| `P1-5` **decidido** em 2026-12-14 (opção A) | Fechar `Q-4`: `events` e `persistence` viram porta com adaptador em memória; `observability` e `validation` saem do `wyd-core` | decisão na §8.1 do plano do `wyd-core`; execução na `C0` |

### P2 — documentação e referência

| ID | Proposta | Verificação |
|---|---|---|
| `P2-1` | Aplicar as correções `L-1`, `L-2`, `L-4` e remedir `L-6`/`L-7` na mesma entrega | `make gate-fast` e `gate-docs` verdes |
| `P2-2` | Manter o catálogo de gaps de referência (`gaps-de-referencia-openwyd-e-deprecated.md`) como página viva, alimentada por captura | revisão por fatia |
| `P2-3` | Traduzir a matriz P0–P5 do `deprecated` para o vocabulário da `0.1.0` (não copiar linhas) | catálogo com prova nova por linha |

`P0-1` foi **executado em 2026-12-05** com o "sim" do dono, pela página `aceita`
`planejamento-0.1.0/wyd-core/docs/planos/duplicacao-da-formula-de-dano.md` (opção A, lacuna `LCORE-05`);
a página está `aceito (2026-12-05)`. `P0-2` fechou por `ADR-SRV-0003` e `P0-3` por `ADR-POR-0002`, ambos
`aceito (2026-12-06)`; nenhum dos três espera decisão. `P1-2` também fechou, por `ADR-PRT-0002`
(2026-12-06). O mapa está em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md`.

---

## 9. Decisões da revisão — fechadas em 2026-12-06 (histórico com recomendação)

| # | Pergunta | Alternativas | Recomendação | Dono |
|---|---|---|---|---|
| D-1 | A fórmula de dano passa a morar só no `wyd-sim`? | (a) sim, espelhando `ADR-0029`; (b) manter no core e apagar do sim; (c) crate novo | **A** — o sim é puro, sem dependência interna, e já é a crate de matemática determinística | arquitetura + `wyd-core` + `wyd-sim` |
| D-2 | A escrita de estado vivo pelo portal é proibida por contrato? | (a) proibir e usar fila; (b) permitir com autorização; (c) proibir só em produção | **A** — é o P0 de economia do legado | arquitetura + `wyd-portal` |
| D-3 | O checksum rejeita por padrão? | (a) não rejeitar, como o OpenWYD; (b) rejeitar só com captura que confirme; (c) rejeitar sempre | **A** com override — rejeitar quebra o alvo `7662` | `wyd-protocol` |
| D-4 | `lvdif` 2/3 entra na `0.1.0`? | (a) ruleset legado isolado com fallback para banda 1; (b) fora de escopo; (c) ler memória adjacente (recusado) | **A** ou **B**; nunca **C** | `wyd-sim` + `wyd-db` |
| D-5 | O launcher vira grupo `{core,ui}`? | (a) manter dois crates irmãos e registrar; (b) agrupar como `ADR-0030`; (c) um crate só | **A** (registrar) — mudar árvore agora custa mais que o ganho | `wyd-launcher` |

**Estado (2026-12-06):** nenhuma das cinco segue aberta — `D-1` executada (P0-1); `D-2` fechada por
`ADR-POR-0002`; `D-3` por `ADR-PRT-0002`; `D-4` por `ADR-SIM-0002`; `D-5` por `ADR-LCH-0002`.

---

## 9.1 Review completo — achados priorizados

Formato de `.agents/prompts/review-completo.md`, aplicado ao planejamento e às decisões (não a um PR). Cada
linha aponta a seção dona do detalhe; nenhuma foi corrigida sem decisão de dono.

| Severidade | Arquivo:linha | Achado | Norma | Correção mínima | Prova |
|---|---|---|---|---|---|
| ~~bloqueia~~ resolvido 2026-12-05 | `crates/wyd-core/src/combat/mod.rs` × `crates/wyd-sim/src/damage/mod.rs` | 4 funções de dano duplicadas; `wyd-core` sem dependência de `wyd-sim` | `AGENTS.md` §5.5; `ADR-0029` legado | feito: `pub use` de `wyd_sim` (`LCORE-05`) | teste de mutação reprovando o `core`; `grep` sem duplicata |
| ~~bloqueia~~ resolvido 2026-12-06 | `planejamento-0.1.0/wyd-portal/docs/` | nenhum contrato proíbe o portal de escrever estado vivo | P0 de economia do legado | feito: `ADR-POR-0002` (`§8 P0-3`) | revisão do BFF sem `UPDATE` em tabela de jogo |
| corrige antes do merge | `planejamento-0.1.0/wyd-ops/.../§6 Q-2` | piso de cobertura só no launcher | `estrategia-de-testes.md` §6 | estender piso (`§8 P1-3`) | job de cobertura por crate |
| corrige antes do merge | `planejamento-0.1.0/wyd-ops/.../§4` | 5 decisões antigas sem artefato novo | `AGENTS.md` §5.3 | abrir lacuna por grupo (`gaps §6`) | linha em `lacunas.md` com dono |
| ~~corrige antes do merge~~ proposto 2026-12-05 | `planejamento-0.1.0/wyd-ops/.../§4` | 3 divergências (`0024`, `0028`, `0030`) sem registro | `AGENTS.md` §5.3 | feito como proposta: `ADR-DB-0003`, `ADR-OPS-0013`, `ADR-LCH-0002` | 3 linhas em `adr/index.md` §2.1; aceite decidido em 2026-12-06 (2 aceitos, 1 rejeitado) |
| corrige antes do merge | `planejamento-0.1.0/status-planejamento.md` §2 | citava crate removido | dono único do fato | feito em 2026-12-05 | gate-fast PASS |
| aprova com observações | `planejamento-0.1.0/wyd-ops/.../§5` | 4 práticas do OpenWYD sem decisão (`OW-1`, `OW-2`, `OW-5`, `OW-6`) | `AGENTS.md` §5.8 | registrar como candidatas | ADR ou lacuna |
| aprova com observações | `planejamento-0.1.0/wyd-ops/.../§7` | definições de “arquivos” divergem entre páginas | `AGENTS.md` §5.5 | declarar escopo por linha | `L-5` |

**Veredito:** `P0-1` e `P0-3` foram corrigidos (2026-12-05 e 2026-12-06); o restante **aprova com
observações**.
**Não verificado:** nenhuma execução de teste ou build nesta revisão; paridade com o cliente 7662 continua
sem captura.

## 10. Veredito e limites

**Veredito:** a `0.1.0` **não** perdeu o essencial do `deprecated` (18 de 31 decisões cobertas); teve
**uma regressão real** (`P0-1`, fórmula duplicada, corrigida em 2026-12-05), **uma divergência de alto
risco** (`OW-6`, escrita da web) e **9 decisões antigas sem artefato novo**. O planejamento está mais organizado que o legado em
governança (evidência, dono, gate, ADR), e mais frágil em **paridade de comportamento** (RNG, layout,
checksum, conteúdo no boot).

**Verificado (`V`, 2026-12-05):** lista e contagem dos 31 ADRs do `deprecated`; índice com 25 ADRs aceitos;
árvore de `crates/` (10 crates, 33.569 linhas, blocos de teste); 147 `RF` e 88 `RNF`; 4 funções
duplicadas; 7 lacunas bloqueadas e 16 issues abertas (medido em 2026-12-04); OpenWYD `main` `f0f79bf7`
(README, `CLAUDE.md`, `docs/game.md`, índices de `docs/migration/`, guias); MCP e integrações da §2.

**Não verificado:** nenhum teste, `make gate-fast`, `cargo test` ou build foi executado nesta revisão; a
árvore do OpenWYD não foi compilada; nenhum comportamento de jogo foi observado no cliente; nenhuma captura
de fio existe (`LPRT-03`/`LPRT-06`); a cobertura funcional do jogo continua **não medida**
(`wyd-0.1.0.md` §1.5).

**Risco residual:** mesmo com `P0-1` corrigido, a paridade com o WYD2 continua dependendo de captura do
cliente 7662. Decisão de arquitetura tomada sem essa captura é hipótese, não paridade.

**Pendências abertas (2026-12-06):** `GOV-01`–`GOV-07` na pauta canônica
(`planejamento-0.1.0/wyd-ops/docs/pauta-de-decisoes-pendentes.md` §3).
