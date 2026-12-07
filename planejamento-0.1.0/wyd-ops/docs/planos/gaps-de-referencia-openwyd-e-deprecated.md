# Gaps de referência — funcionalidades do WYD2 sem dono na `0.1.0`

> Pergunta: "quais funcionalidades existem no WYD2 (cliente 7662, `deprecated`, OpenWYD) e ainda não têm requisito, dono, teste ou decisão na `0.1.0`?"
> Público: produto, arquitetura, donos dos sistemas e agentes
> Dono: `wyd-ops` (catálogo e método); o requisito e o código de cada área são do sistema citado, e a cobertura funcional agregada é de `planejamento-0.1.0/wyd-0.1.0.md` §1.5
> Base: `deprecated/docs/rust/08-checklist-funcionalidades.md`; `deprecated/docs/audit/05-feature-parity-matrix.md`; `deprecated/docs/wyd/sistemas/*`; OpenWYD `docs/game.md` e `docs/migration/game-rules.md`; `wyd-core/docs/specs/catalogo-funcional.md`; `wyd-docs/docs/planos/mapa-de-gaps.md`; árvore de `crates/` em 2026-12-05
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-05). Este é o **mapa do que falta definir**, não o mapa do que falta codar:
o plano × código é de `mapa-de-gaps.md`; o bloqueio é de cada `lacunas.md`. Aqui a unidade é a
**funcionalidade do jogo** que existe nas referências e não tem artefato novo.

**Níveis de afirmação**

| Nível | Fonte local |
|---|---|
| `V` | árvore, requisito ou código medido em 2026-12-05 |
| `H` | comportamento descrito no `deprecated` ou no OpenWYD, sem reverificação na fonte nova; a lacuna que fecha é citada |
| `P` | planejado, sem código |

Cada linha `H` **não** é ordem de implementação. Antes de virar requisito, precisa de captura ou leitura do
cliente e de página `aceita` no sistema dono (`AGENTS.md` §5, itens 1 e 2).

---

## 1. Como o catálogo foi montado

1. Inventário das áreas de jogo nas três fontes: 94 linhas numeradas do checklist do `deprecated`, 229
   linhas da matriz de paridade, 12 páginas `deprecated/docs/wyd/sistemas/` e o `docs/game.md` do OpenWYD.
2. Cruzamento com o que a `0.1.0` tem: 147 `RF-*` (medidos por `grep` em `planejamento-0.1.0/`), módulos de
   `crates/*/src` e páginas de `planejamento-0.1.0/<sistema>/docs/specs/`.
3. Classificação por área: **definida** (requisito + dono + código ou fatia), **parcial** (parte com
   requisito/código), **ausente** (nenhum artefato novo) e **bloqueada** (existe intenção, falta captura ou
   decisão).

A contagem por área é doze. Ela **não** é percentual de conclusão do jogo: `wyd-0.1.0.md` §1.5 continua
sendo o dono do número agregado, e ele segue "não medido" enquanto não houver catálogo `aceito` linha a linha.

---

## 2. Painel por área (`V` para o estado novo, `H` para a referência)

| # | Área | Referência que a define (`H`) | Artefato na `0.1.0` (`V`) | Estado | Dono proposto |
|---|---|---|---|---|---|
| 1 | Entrada, conta, PIN e sessão | checklist §1 (1.1–1.17) do `deprecated` | 7 `RF-CLI`, `RF-SRV`, `RF-NET`; `crates/wyd-server/src/login`, `auth`; 78 blocos de teste no server | **parcial** — sem handshake provado (`LPRT-03`) | `wyd-protocol`/`wyd-net` |
| 2 | Personagem: criação, seleção, atributos, aparência | checklist §2 (2.1–2.7) | `RF-CORE`, `RF-POR`, `RF-DB`; `wyd-protocol/src/payload/character.rs` | **parcial** — aparência, rename e `ApplyBonus` ausentes | `wyd-core` |
| 3 | Mundo: movimento, colisão, teleporte, clima | checklist §3; OpenWYD `docs/game.md` (comandos de teleporte) | `wyd-core/src/scene`; `payload/movement.rs` | **ausente** em colisão, teleporte e clima; movimento parcial | `wyd-core` |
| 4 | NPC, loja e diálogo | checklist 3.5; OpenWYD `npc-*-plan.md` | `crates/wyd-core/src/ai`; nenhum arquivo de loja em `crates/*/src` (`V`) | **parcial** | `wyd-core` |
| 5 | Combate, dano, crítico, morte | checklist §4; `game-rules.md` | `crates/wyd-core/src/combat`; `wyd-sim/src/{damage,accuracy}` | **parcial** — fórmula duplicada (ver revisão §6) | `wyd-sim` |
| 6 | Progressão, EXP, níveis, tier | checklist 2.7; OpenWYD `celestial-system-plan.md` | `crates/wyd-sim/src/xp`; `crates/wyd-core/src/classes` | **parcial** — curves sem coeficiente provado | `wyd-sim` |
| 7 | Skills, magias, buffs/debuffs | checklist §5; OpenWYD `/buffs`, affects | `wyd-core/src/skills`; `payload/combat.rs`; nenhum `affect` no fio | **parcial** — buffs ausentes | `wyd-core` |
| 8 | Inventário, equipamento, baú, durabilidade | checklist §6, `PAR-INV-01`–`06` | `payload/inventory.rs`; nenhum `bau`/durabilidade em `crates/*/src` (`V`) | **parcial** — baú, durabilidade e caixa no chão ausentes | `wyd-core` |
| 9 | Itens, refino, gema, crafting | checklist §7; `deprecated/docs/wyd/sistemas/refino.md` | `payload/commerce.rs`; nenhuma regra de gema/forja em `crates/*/src` (`V`) | **ausente** em gema, forja e crafting | `wyd-core`/`wyd-sim` |
| 10 | Economia: loja, mercado, leilão, impostos | checklist §8; OpenWYD `donate-shop-frontend.md` | `wyd-admin/src/{acoes,banco}/economia.rs`, `mercado/*`; 22 rotas no portal | **parcial** — sem leilão (`V`) | `wyd-portal`/`wyd-admin` |
| 11 | Guildas, guerra, castelo, PvP/chaos | checklist §9; `deprecated/docs/wyd/sistemas/{guerras,familiares}.md`; OpenWYD `/guild` | nenhum módulo de guilda/guerra em `crates/*/src` (`V`); `wyd-core/src/events` é reserva | **ausente** | `wyd-core` |
| 12 | Quests, eventos, Battle Royale, fadas, montaria | checklist §10; `deprecated/docs/wyd/sistemas/{quests,eventos,battle-royale,fadas}.md` | `crates/wyd-core/src/quests`; `payload/quest.rs`; sem evento/montaria no código (`V`) | **parcial** — só quest básica | `wyd-core` |
| 13 | Chat, comércio entre jogadores, party | checklist §11; `PAR-*` de chat/trade | nenhum módulo de chat/trade em `crates/*/src` (`V`) | **ausente** | `wyd-net`/`wyd-core` |
| 14 | Interface do cliente e arquivos binários | `deprecated/docs/audit/19-client-visual-generations.md`; checklist §12 | `RF-CLI`; `wyd-client/tools` (10 `.rs`), 32 testes | **parcial** — 23 layouts, 0 provados por captura | `wyd-client` |
| 15 | Launcher: patch, configuração, termos, atalho | `ADR-0003`/`0007`/`0030` do legado; `LLCH-06` | 10 `RF-LCH`; 12 `.rs` em `crates/wyd-launcher/src`; janela Tauri | **parcial** — instalador e termos/atalho pendentes | `wyd-launcher` |
| 16 | Operação: status, canais, manutenção, kick/broadcast | checklist 1.14; OpenWYD `:80` + `/gm` | `/serv00.htm`, sonda UDP, `POST /internal/v1/control` | **definida** | `wyd-server` |
| 17 | Staff: moderação, ban, economia, auditoria | `deprecated` ADR `0023`; OpenWYD `/gm` | 11 rotas de ação em `wyd-admin`, 184 blocos de teste | **definida** | `wyd-admin` |
| 18 | Portal: conta, personagem, ranking, cash, loja web | OpenWYD `web-platform-plan` | 33 `RF-POR`; 19 páginas, 22 rotas, E2E F1–F11 | **definida** | `wyd-portal` |

**Contagem:** 3 definidas · 10 parciais · 5 ausentes = 18 áreas. Considerando só as **12 áreas de jogo**
(linhas 1–12 mais 13), o recorte é **0 definidas · 8 parciais · 4 ausentes** — e é esse recorte que explica
por que "todos os sistemas planejados" não significa "jogo completo".

---

## 3. Funcionalidades sem nenhum artefato novo

Lista fechada do que a `0.1.0` **não** define hoje. Cada linha é `H` na referência e `V` na ausência
(medida por busca em `crates/*/src` e em `planejamento-0.1.0/`). Nenhuma vira requisito sem decisão do dono.

| # | Funcionalidade | Referência | Ausência medida | Lacuna |
|---|---|---|---|---|
| G-01 | Guilda: criação, cargos, fama, `/sair` | `deprecated/wyd/sistemas`, OpenWYD `/guild` | sem `guilda` em `crates/*/src` | `LCORE-06` |
| G-02 | Guerra entre reinos e guerra de castelo | checklist §9 | sem `guerra`/`castelo` | `LCORE-07` |
| G-03 | PK, chaos e penalidade de morte | checklist, `PAR-CBT-06` | só menção em `session`; sem regra | `LCORE-08` |
| G-04 | Party/grupo no fio | checklist §11 | sem módulo de party | `LCORE-09` |
| G-05 | Chat (canal, sussurro, grito, `/gm`) | OpenWYD `docs/game.md` | sem módulo de chat | `LCORE-10` |
| G-06 | Trade entre jogadores | `deprecated` `MSG_Trade` | `payload` recusa `Trade` como `Unported` (`V`, teste do protocolo) | `LCORE-11` |
| G-07 | Baú/armazém | `PAR-INV-05` | sem `bau` | `LCORE-12` |
| G-08 | Loja de NPC e diálogo no fio | checklist 3.5 | sem arquivo de loja | `LCORE-13` |
| G-09 | Teleporte e portais | checklist 3.3; OpenWYD comandos | sem módulo de teleporte | `LCORE-14` |
| G-10 | Colisão de jogador e pathfinding | `PAR-MOV-02` | só rota de NPC | `LCORE-15` |
| G-11 | Clima e ciclo dia/noite | `PAR-MOV-07` | sem módulo | `LCORE-16` |
| G-12 | Buffs/debuffs/affects | `PAR-CBT-07` | sem `affect` | `LCORE-17` |
| G-13 | Montaria | checklist 2.6; OpenWYD `/montaria` | sem `montaria` | `LCORE-18` |
| G-14 | Fadas e familiares | `deprecated/wyd/sistemas/fadas.md` | sem `fada`/`familiar` | `LCORE-19` |
| G-15 | Eventos sazonais (Kefra, invasão, BR) | `deprecated/wyd/sistemas/{eventos,battle-royale}.md` | `events` é reserva | `LCORE-20` |
| G-16 | Forja/crafting | checklist §7 | sem `forja`/`craft` | `LSIM-05` |
| G-17 | Gema e refino no inventário | ADR `0012`/`0011` do legado | sem regra de gema | `LSIM-06` |
| G-18 | Ranking e cash shop | OpenWYD `web-platform-plan` | portal tem páginas; sem requisito de cash/ranking | `LAC-POR-10` |
| G-19 | Aceite de termos, atalho e bloqueio com cliente aberto | `LLCH-06` | lacuna bloqueada | `LLCH-06` |
| G-20 | RNG de paridade (`rand()` MSVC) | OpenWYD `CLAUDE.md` | `wyd-sim` sem RNG de paridade | `LSIM-07` |

**Os 20 grupos têm lacuna registrada** (2026-12-05): `G-01`–`G-15` em `LCORE-06`–`LCORE-20`, `G-16` e
`G-17` em `LSIM-05`/`LSIM-06`, `G-20` em `LSIM-07`, `G-18` em `LAC-POR-10` e `G-19` no já existente
`LLCH-06`. Todas estão **bloqueadas** em decisão do dono: nenhuma página de requisito, tabela ou linha de
código foi criada, e o critério de pronto de cada uma está na linha do `lacunas.md` do sistema dono.

---

## 4. O que já está definido e não deve ser reaberto aqui

| Área | Prova | Onde |
|---|---|---|
| Operação de canal e status | `/serv00.htm`, sonda UDP, `/health`, `/ready` | `wyd-server` |
| Moderação, economia e auditoria de staff | 11 rotas, 184 blocos de teste | `wyd-admin` |
| Portal de conta e personagem | 33 `RF-POR`, 19 páginas, 22 rotas, E2E verde | `wyd-portal` |
| Patch, manifesto e integridade | 10 `RF-LCH`, `ADR-LCH-0001`, 126 blocos de teste | `wyd-launcher` |
| Schema, migrations e catálogo | 35 migrations, 109 tabelas, 10 alvos | `wyd-db` |
| Fórmulas puras determinísticas | `ADR-SIM-0001`, 12 módulos | `wyd-sim` |

---

## 5. Percentuais (com a fórmula declarada)

Nenhum percentual desta página é cobertura do jogo. As três medidas que existem:

| Medida | Fórmula | Valor (`V`, 2026-12-05) |
|---|---|---:|
| Áreas com artefato novo (definida ou parcial) | (definidas + parciais) / 18 | **13/18 = 72,2%** |
| Áreas de jogo com artefato novo | (definidas + parciais) / 12 | **8/12 = 66,7%** |
| Sistemas técnicos com código e teste | 13 sistemas com crate ou automação / 13 | **13/13 = 100%** |

A distância entre a terceira linha e a segunda é o achado: **o projeto tem os 13 sistemas técnicos e dois
terços das áreas de jogo encostadas; o que falta é funcionalidade de jogo, não estrutura de projeto.**
Cobertura funcional `aceita` continua **não medida** (`wyd-0.1.0.md` §1.5).

---

## 6. Próximo passo, por ganho ÷ esforço

| Ordem | Ação | Ganho | Custo | Dono |
|---:|---|---|---|---|
| 1 | ~~Abrir lacuna para as áreas~~ **feito em 2026-12-05**: `G-01`–`G-20` com ID em `lacunas.md` (§3) | cada área deixou de ser invisível | 19 lacunas novas, zero código | arquitetura + donos |
| 2 | Decidir `G-06` com captura (`MSG_Trade`) | destrava comércio | captura A1 | `wyd-client` |
| 3 | Definir `G-20` antes de calibrar drop | evita retrabalho de balanceamento | decisão + 1 módulo | `wyd-sim` |
| 4 | Fechar `G-19` | janela do launcher fica completa ou declarada | decisão do dono | produto + `wyd-launcher` |

Nada foi aberto nesta revisão: criar lacuna, issue ou label exige pedido explícito (`AGENTS.md` §5, item 9).
