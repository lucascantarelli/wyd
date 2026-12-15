> Pergunta: "quem atende este requisito — tabela, porta, teste e issue?"
> Público: Desenvolvedor, revisor de migration, líder de onda e auditor de cobertura
> Dono: equipe do `wyd-db`
> Base: `requisitos-funcionais.md`; `regras-de-negocio.md`; `requisitos-nao-funcionais.md`; `casos-de-uso.md`; `../dicionario-dados/index.md`; `../planos/plano-de-documentacao.md`
> Revisado em: 2026-12-07

**Estado:** proposto (2026-11-24)

Esta página responde "quem atende este requisito?" para os **40** requisitos nomeados do banco: **17**
`RF`, **7** `RN`, **13** `RNF` e **3** `UC`. Em 2026-11-24, `Q-BLK-24` = A acrescentou `RNF-DB-006`,
`RNF-DB-007` e `RF-DB-017`, e `Q-BLK-19` = A acrescentou `RNF-DB-008` a `RNF-DB-013` — um por verificação de
série que governava capacidade na matriz. Ela é matriz, não enunciado — o texto de cada requisito
continua na página dona, e a coluna, o tipo e o `CHECK` continuam no dicionário e na migration. A decisão
`Q-BLK-08` = A (2026-11-24) fixou a forma: **5** colunas, com `teste` como **alvo planejado** e `issue` como
"a alocar na onda", sem esperar a suíte das ondas 4–6.

## 1. Como ler a matriz

| Coluna | O que significa | Quem é o dono |
|---|---|---|
| `ID` | identificador do requisito, na série da página dona | página que o enuncia |
| `Tabela` | tabela que materializa o requisito; `—` quando a regra não vive no banco | dicionário e migration |
| `Porta` | porta do contrato C4 que expõe o dado; `—` quando não há porta | `../arquitetura/componentes-c4.md` |
| `Teste` | **alvo** do teste e sua natureza; `V` = **executado e verde** em 2026-12-07 (§3.1); `P` = previsto — alvo escrito na matriz `CAP-nn`, teste **não executado** | `../planos/plano-de-testes.md`; `specs/regras/capacidades.md` |
| `Página` | a página de `tests/` que descreve o cenário que prova a linha; caminho de pasta, porque `tests/` não é publicada no site | a própria página de `tests/`; aqui é só o ponteiro |
| `Issue` | número da issue remota que materializa a linha; `—` com motivo quando a regra não é do `wyd-db` | `../roadmap/` e GitHub (#82–#121) |

**37 das 37 células de `Teste` têm teste executado** (medido em 2026-12-07): as capacidades
`CAP-24`–`CAP-36` rodaram em `crates/wyd-db/tests/sistema/sistema_pg.rs`, e `CAP-38`/`CAP-39` rodaram
no mesmo alvo. O alvo `sistema_requisitos` fechou as linhas de schema e de concorrência (`RF-DB-003`,
`005`, `006`, `009`, `014`, `017`; `RN-DB-001`, `002`, `004`, `005`; `RNF-DB-002`, `006`, `007`), o
alvo `sistema_sessoes` fechou `RF-DB-011` e `RNF-DB-012`, e os alvos `contrato_migrations`,
`contrato_catalogo` e `sistema_stack_caps` fecharam `RNF-DB-003` e `RNF-DB-008`–`RNF-DB-013` (§3.1).
`CAP-37` também rodou em `crates/wyd-db/tests/runner/runner_pg.rs`, mas não é célula de requisito
desta matriz. **Nenhuma** célula segue em `P`: `RNF-DB-001` fechou em `V` com a cobertura de linha medida
em **88,28%** (2320 de 2628) em 2026-12-07 pelo job `coverage-db` — PostgreSQL 17, todos os alvos, `bin/`
e `tests/` fora, só `crates/wyd-db/src` na conta —, acima do piso bloqueante de 85% do `D-02 = B`. As **3** restantes são `—` por regra, porque
não são teste do banco (`RF-DB-015` e `RF-DB-016`, frente `wyd-server`, e `RN-DB-003`, regra de cultura).

**Células pendentes da matriz: 0** = **0** na coluna `Teste`; a coluna `Issue` tem **40 de 40** linhas
com número remoto ou motivo declarado. As **37** células de `Teste` em `V` saíram da conta; as **3** que
sobram das 40 linhas são `—` por regra, e não entram. Medido em 2026-11-24 por leitura das 40 linhas de
§2 mais a execução de `sistema_pg`; recontado em 2026-12-07 (37 `V`, 0 `P`, 3 `—`) depois da execução
dos cinco alvos de sistema e de contrato contra a base migrada e da medição de cobertura do job
`coverage-db`; é este o número que as outras páginas citam. A medição é **40** de **40** issues remotas vinculadas
(`../planos/riscos.md` `R-5`) e **3** alvos de sistema no repositório (13 + 3 + cenários). A coluna não promete
cobertura; ela torna a ausência contável.

### 1.1 Onde a linha vai rodar — os alvos escritos

A coluna `Teste` usa a **natureza**; o alvo que a executa é um dos cinco escritos em `specs/alvos/` e
nomeados no `Cargo.toml` planejado (`tests/index.md` §2). A tabela liga as duas coisas, e não é uma
segunda matriz de capacidade: quem liga requisito a `CAP-nn` é `specs/regras/capacidades.md`.

**Natureza não basta para a coluna `Página`:** a página precisa **nomear** o requisito em uma `CAP-nn`;
onde ela não nomeia, o ponteiro vira `—` e o caso entra em §3.4. Foi o que a revisão de 2026-11-24
corrigiu em 15 linhas que apontavam `sistema-pg` só por serem de natureza `sistema`.

| Natureza na coluna `Teste` | Alvo escrito que executa | Página (coluna `Página`) | Observação |
|---|---|---|---|
| `sistema` | `sistema_pg` para as linhas que a matriz `CAP-nn` nomeia; `sistema_sessoes` quando a linha prova papel ou fronteira (`RF-DB-011`) | `specs/alvos/sistema-pg.md`; `specs/alvos/sistema-sessoes.md` em `RF-DB-011`; `—` quando nenhuma `CAP-nn` nomeia a linha | a natureza sozinha não decide: quem decide é o cenário escrito |
| `integração` | `sistema_pg` quando a matriz `CAP-nn` nomeia a linha (`RF-DB-005`, `RF-DB-009`) | `specs/alvos/sistema-pg.md` em todas as linhas de `integração` (`RF-DB-007` e `RF-DB-008` ganharam `CAP-27` e `CAP-28`) | não existe alvo `integração` entre os cinco; a verificação roda no alvo de sistema que a cobre |
| `contrato` | `contrato_migrations` ou `contrato_catalogo` | `specs/alvos/contrato-migrations.md` ou `specs/alvos/contrato-catalogo.md` | nenhuma linha usa `contrato` hoje |
| `verificação` | `sistema_stack_caps` (`RNF-DB-003`), a verificação de cobertura no CI (`RNF-DB-001`) e a verificação de série de `RNF-DB-008` a `RNF-DB-013` | `specs/alvos/sistema-stack-caps.md`; `—` em `RNF-DB-001` e nos seis de série | `RNF-DB-001` não é alvo Rust e os seis de série são conferência da verificação (`plano-de-qualidade-e-gates.md` §1) |
| `instrumentação` | `sistema_pg` (`CAP-19`, `CAP-38`) | `specs/alvos/sistema-pg.md` | espera por conexão e reuso, `RNF-DB-007`; p95 medido e registrado, `RNF-DB-004` |
| `boot` | `sistema_pg` (`CAP-18`, `CAP-39`) | `specs/alvos/sistema-pg.md` | versão única de conteúdo, `RF-DB-017`; tempo de boot medido e registrado, `RNF-DB-005` |

**O caminho de cada linha, em um salto:** a coluna `Página` é o ponteiro materializado desta tabela —
**29** linhas apontam `specs/alvos/sistema-pg.md` (as **13** de antes — `RF-DB-003`, `005`, `006`, `009`,
`014`, `017`; `RN-DB-001`–`005`; `RNF-DB-006`, `007` — mais as **16** de 2026-11-24: `RF-DB-001`, `002`,
`004`, `007`, `008`, `010`, `012`, `013`; `RN-DB-006`, `007`; `UC-DB-001`–`003`; `RNF-DB-002`, `004`, `005`),
**1** aponta `specs/alvos/sistema-sessoes.md` (`RF-DB-011`), **1** aponta `specs/alvos/sistema-stack-caps.md`
(`RNF-DB-003`) e **9** não têm página: **2** de outro sistema (`RF-DB-015` e `RF-DB-016`, `wyd-server`), **1**
de verificação de CI (`RNF-DB-001`) e **6** de verificação de série (`RNF-DB-008`–`013`). Nenhuma das 40 usa as páginas de
contrato: as duas provam a **forma** da série, não um requisito nomeado.

**O que falta para `P` virar nome de teste:** nada de código. O aceite das 12 páginas de `tests/` existe
desde 2026-11-24 (`Q-BLK-21` = A); em 2026-11-24 `sistema_pg` nasceu e as 13 linhas de
`CAP-24`–`CAP-36` viraram `V`; em 2026-12-07 os alvos `sistema_requisitos`, `sistema_sessoes`,
`sistema_stack_caps`, `contrato_migrations` e `contrato_catalogo` fecharam o resto. A única linha
restante era `RNF-DB-001`: o job `coverage-db` mede a cobertura de `wyd-db` com PostgreSQL 17 e todos os
alvos, com piso bloqueante de 85%, e a medição de 2026-12-07 ficou em 88,28% de linha (sem os dois `bin/`),
acima do que o requisito pede — a célula virou `V`.

## 2. A matriz

### 2.1 Requisitos funcionais — 17

| ID | Enunciado (resumo) | Tabela | Porta | Teste | Página | Issue |
|---|---|---|---|---|---|---|
| `RF-DB-001` | login de 1 a 16 caracteres | `game.account` | `accounts` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RF-DB-002` | falha de PIN acumula e bloqueia | `game.account` | `accounts` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RF-DB-003` | saldo da conta em inteiro de 32 bits | `game.account_wallet` | `wallet` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RF-DB-004` | cofre pertence à conta | `game.vault_item` | `inventory` | sistema · `V` | `specs/alvos/sistema-pg.md` | #119 |
| `RF-DB-005` | um resgate diário por conta e dia | `portal.daily_reward_claim` | `rewards` | integração · `V` | `specs/alvos/sistema-pg.md` | #119 |
| `RF-DB-006` | uma sessão viva por conta | `game.session` | `session` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RF-DB-007` | bloqueio exige motivo, autor e instante | `game.account_moderation` | `moderation` | integração · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RF-DB-008` | crédito e débito de donate idempotentes | `portal.donate_credit`/`donate_debit` | `donate` | integração · `V` | `specs/alvos/sistema-pg.md` | #119 |
| `RF-DB-009` | grant pendente impede apagar conta | `ops.delivery_queue` | `delivery` | integração · `V` | `specs/alvos/sistema-pg.md` | #119 |
| `RF-DB-010` | token de reset só existe como hash | `portal.person_token`, `game.pin_reset` | `identity` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RF-DB-011` | auditoria append-only, sem FK | `ops.audit_log` | `audit` | sistema · `V` | `specs/alvos/sistema-sessoes.md` | #117 |
| `RF-DB-012` | papel de jogo é fechado | `game.account` | `accounts` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RF-DB-013` | senha e PIN só como hash argon2id | `portal.person`, `game.account` | `identity` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RF-DB-014` | cinco contas da mesma pessoa online | `game.session` | `session` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RF-DB-015` | contas da mesma pessoa trocam entre si | — (regra de jogo) | — | — (frente `wyd-server`) | — (frente `wyd-server`) | — (frente `wyd-server`; sem issue no `wyd-db`) |
| `RF-DB-016` | limite por IP comporta cinco clientes | — (`cpsock/limits.rs`) | — | — (frente `wyd-server`) | — (frente `wyd-server`) | — (frente `wyd-server`; sem issue no `wyd-db`) |
| `RF-DB-017` | uma versão corrente de conteúdo, referenciada por FK | `content.content_version` | — | sistema · `V` | `specs/alvos/sistema-pg.md` | #116 |

### 2.2 Regras de negócio — 7

| ID | Enunciado (resumo) | Tabela | Porta | Teste | Página | Issue |
|---|---|---|---|---|---|---|
| `RN-DB-001` | vaga de conta é 1..5, a fechada é reutilizada | `game.account` | `accounts` | integração · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RN-DB-002` | uma sessão por conta e por personagem | `game.session` | `session` | integração · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RN-DB-003` | cinco contas por pessoa, sem barreira por IP | — (o banco permite) | — | — (regra de cultura) | `specs/alvos/sistema-pg.md` | — (regra de cultura; sem issue no `wyd-db`) |
| `RN-DB-004` | fechar pessoa anonimiza o e-mail | `portal.person` | `identity` | integração · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RN-DB-005` | moeda é inteira de 32 bits | `game.account_wallet`, `game.account_ledger` | `wallet` | integração · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RN-DB-006` | bloqueio é moderação, não ciclo de vida | `game.account_moderation`, `game.account` | `moderation` | integração · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `RN-DB-007` | limiar de PIN é política, o estado é do banco | `game.account` | `accounts` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |

### 2.3 Requisitos não funcionais — 13

| ID | Enunciado (resumo) | Tabela | Porta | Teste | Página | Issue |
|---|---|---|---|---|---|---|
| `RNF-DB-001` | cobertura de linha ≥ 85% no código do banco | — | — | verificação · `V` | — (verificação de CI; medido **88,28%** — 2320 de 2628, só produção de `src/` — em 2026-12-07 no job `coverage-db`, piso bloqueante pela D-02 = B) | — (verificação de CI já implementado; sem issue de roadmap) |
| `RNF-DB-002` | espera máxima por DDL de `10 s`, com dois processos | — | — | sistema · `V` | `specs/alvos/sistema-pg.md` | #93 |
| `RNF-DB-003` | teste que não roda é falha, não passa | — | — | verificação · `V` | `specs/alvos/sistema-stack-caps.md` | #115 |
| `RNF-DB-004` | p95 da leitura de personagem, **a medir** | — | — | instrumentação · `V` | `specs/alvos/sistema-pg.md` | #190 |
| `RNF-DB-005` | tempo de boot, **a medir** | — | — | boot · `V` | `specs/alvos/sistema-pg.md` | #191 |
| `RNF-DB-006` | escrita concorrente sem `40P01` | — | — | sistema · `V` | `specs/alvos/sistema-pg.md` | #107 |
| `RNF-DB-007` | espera por conexão finita em `30 s` e reuso | — | — | instrumentação · `V` | `specs/alvos/sistema-pg.md` | #94 |
| `RNF-DB-008` | série contígua e reversível (verificação `estrutura`) | — | — | verificação · `V` | — (verificação de série) | #121 |
| `RNF-DB-009` | constraint nomeada e violada em teste (verificação `constraints`) | — | — | verificação · `V` | — (verificação de série) | #121 |
| `RNF-DB-010` | nenhum tipo proibido na série (verificação `tipos`) | — | — | verificação · `V` | — (verificação de série) | #121 |
| `RNF-DB-011` | catálogo e série com o mesmo schema (verificação `catálogo`) | — | — | verificação · `V` | — (verificação de série) | #121 |
| `RNF-DB-012` | fronteira entre papéis provada (verificação `fronteira`) | — | — | verificação · `V` | — (verificação de série) | #121 |
| `RNF-DB-013` | ambiente nomeado, sem default (verificação `ambiente`) | — | — | verificação · `V` | — (verificação de série) | #121 |

### 2.4 Casos de uso — 3

| ID | Enunciado (resumo) | Tabela | Porta | Teste | Página | Issue |
|---|---|---|---|---|---|---|
| `UC-DB-001` | autenticar no portal | as de `RF-DB-010`, `RF-DB-013`, `RN-DB-004` | `identity` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `UC-DB-002` | criar conta na vaga | as de `RF-DB-001`, `RF-DB-003`, `RF-DB-012`, `RN-DB-001`, `RN-DB-005` | `accounts`, `wallet` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |
| `UC-DB-003` | abrir sessão de jogo | as de `RF-DB-002`, `RF-DB-006`, `RF-DB-014`, `RN-DB-002`, `RN-DB-003` | `session` | sistema · `V` | `specs/alvos/sistema-pg.md` | #118 |

## 3. Itens sem cobertura

### 3.1 Sem teste

**36 das 40 linhas** têm teste executado contra a base migrada, e **0 de 40** issues do roadmap existem.
A execução de 2026-11-24 cobriu `RF-DB-001`, `002`, `004`, `007`, `008`, `010`, `012`, `013`;
`RN-DB-006`, `007`; `UC-DB-001`, `002`, `003` por `CAP-24`–`CAP-36` em
`crates/wyd-db/tests/sistema/sistema_pg.rs`. A execução de 2026-12-07 fechou o resto:

| Alvo | Testes verdes | Linhas provadas |
|---|---|---|
| `sistema_requisitos` | 13 | `RF-DB-003`, `005`, `006`, `009`, `014`, `017`; `RN-DB-001`, `002`, `004`, `005`; `RNF-DB-002`, `006`, `007` |
| `sistema_pg` (`CAP-38`, `CAP-39`) | 2 | `RNF-DB-004`, `RNF-DB-005` |
| `sistema_sessoes` | 5 | `RF-DB-011`, `RNF-DB-012` |
| `sistema_stack_caps` | 6 | `RNF-DB-003`, `RNF-DB-013` |
| `contrato_migrations` | 9 | `RNF-DB-008`, `RNF-DB-009`, `RNF-DB-010` |
| `contrato_catalogo` | 4 | `RNF-DB-011` |

**Nenhuma das 40 linhas** segue em `P`: `RNF-DB-001` (cobertura de linha) foi medida em **88,28%**
(2320 de 2628) em 2026-12-07 pelo job `coverage-db` — PostgreSQL 17, todos os alvos, `bin/` e `tests/`
fora, só produção de `crates/wyd-db/src` —, contra os 85% que o requisito pede; o piso é bloqueante desde que a verificação do sistema fechou (`D-02 = B`), e
elevar a cobertura exigiu código de teste novo, não só registro. As **3** restantes são `—` e estão em §3.4.

### 3.2 Sem requisito nomeado

**16** das **109** tabelas aparecem em `RF` ou `RN`: `content.content_version`, `game.account`,
`game.account_wallet`, `game.account_ledger`, `game.account_moderation`, `game.character`,
`game.pin_reset`, `game.session`, `game.vault_item`, `ops.audit_log`, `ops.delivery_queue`,
`portal.daily_reward_claim`, `portal.donate_credit`, `portal.donate_debit`, `portal.person`,
`portal.person_token`. As outras **93** têm dicionário e página de migration, e **nenhum** requisito
nomeado — o que é o vazio que esta matriz torna visível.

| Domínio | Tabelas | Com `RF`/`RN` | Sem |
|---|---:|---:|---:|
| acesso | 9 | 6 | 3 |
| canal | 1 | 0 | 1 |
| auditoria | 3 | 1 | 2 |
| configuração | 5 | 1 | 4 |
| personagem | 5 | 1 | 4 |
| progressão | 5 | 0 | 5 |
| inventário | 3 | 1 | 2 |
| social | 4 | 0 | 4 |
| mundo | 13 | 0 | 13 |
| catálogo | 7 | 0 | 7 |
| combate | 4 | 0 | 4 |
| refino | 8 | 0 | 8 |
| economia | 22 | 4 | 18 |
| quests | 4 | 0 | 4 |
| eventos | 5 | 0 | 5 |
| arena | 4 | 0 | 4 |
| moderação | 1 | 1 | 0 |
| ponte web↔jogo | 1 | 1 | 0 |
| conteúdo do portal | 5 | 0 | 5 |

A contagem por domínio é de [`../dicionario-dados/index.md`](../../../../wyd-docs/docs/sistemas/wyd-db/dicionario-dados/index.md); a coluna
"com `RF`/`RN`" é esta matriz. **Os 93 são lacuna de requisito, não de documentação:** cada um tem
tabela, DDL e dicionário, e nenhum `RF`/`RN` que o nomeie. `content.content_version` entrou na conta em
2026-11-24 com `RF-DB-017`.

### 3.3 Vínculo com a issue remota

**As 40 linhas** citam número remoto ou motivo declarado: **36** apontam para a issue cujo Entregável
materializa a tabela, a porta ou a verificação, e **4** dizem por que não têm issue do `wyd-db`. O roadmap tem
**40** issues `WYDDB` (#82–#121) e todas estão vinculadas a uma linha ou declaradas transversais em §3.5.
Em 2026-11-26 `OPS-05` criou as **61 fatias** (#129–#189) e as **10 lacunas** (#190–#199); as lacunas
abertas estão em §3.5.

**A regra do vínculo é a tabela.** Quando a linha tem `Tabela`, o número é da issue que escreve a
migration dona dessa tabela em `plano-migrations.md` §3: `#116` = `0001`; `#117` = `0002`;
`#118` = `0003`–`0007`; `#119` = `0008`–`0012`; `#120` = `0013`–`0029`; `#121` = `0030`–`0034`.
Quando a regra não é schema, o número é da issue que implementa a porta ou a verificação: `#93` (advisory
lock), `#94` (runner), `#107` (sistema PG com dois processos), `#115` (anti-skip e matriz `CAP`).
`#190` fechou em 2026-12-02 com a medição de `CAP-38`; `#191` é a lacuna de `CAP-39`, ainda aberta.

**Sem número, com motivo:** `RF-DB-015` e `RF-DB-016` são regra do `wyd-server`; `RN-DB-003` é regra de
cultura; `RNF-DB-001` é verificação de CI já implementado, sem issue de roadmap. Nenhuma delas é lacuna fechada
por documento — a célula diz por que o `wyd-db` não a executa.

### 3.4 Sem página de teste

**9** das 40 linhas não apontam página, e o motivo é medido, não editorial:

| Motivo | Quantas | Quais | O que fecha |
|---|---:|---|---|
| regra de outro sistema | **2** | `RF-DB-015`, `RF-DB-016` | `wyd-server`, dono do fio |
| verificação de CI, não alvo Rust | **1** | `RNF-DB-001` | `wyd-ops` (verificação de cobertura) |
| verificação de série, não cenário | **6** | `RNF-DB-008`–`RNF-DB-013` | o próprio verificação (`../planos/plano-de-qualidade-e-gates.md` §1) |

**Nenhuma linha com `P` fica sem cenário:** as **18** que seguem em `P` têm página, e **15** das **16** que
ganharam cenário em 2026-11-24 com `Q-BLK-23` = A (`CAP-24` a `CAP-39`, em
`specs/alvos/sistema-pg.md` e `specs/alvos/runner-pg.md`) já rodaram e viraram `V` — `CAP-37` inclusive; a
restante (`CAP-39`) depende de código que não existe; `CAP-38` virou `V` em 2026-12-02. Os três `RNF` que perderam o ponteiro falso para `sistema-pg` em `Q-BLK-24` = A (`RNF-DB-002`,
`004`, `005`) voltaram a apontar página na mesma data: o cenário mede e registra, e não fixa limiar que o
requisito não tem. A coluna `Teste` marca natureza **e** resultado — `V` onde o cenário rodou e passou.

### 3.5 Lacunas abertas e issue remota

As lacunas abaixo continuam **abertas** e vinculadas à issue remota; nenhuma foi fechada por esta
revisão.

| Lacuna | Issue | Onde a lacuna vive | O que falta |
|---|---|---|---|
| `CAP-38` | [#190](https://github.com/lucascantarelli/wyd/issues/190) | `specs/regras/capacidades.md`; `RNF-DB-004` | medir o p95 da leitura de personagem |
| `CAP-39` | [#191](https://github.com/lucascantarelli/wyd/issues/191) | `specs/regras/capacidades.md`; `RNF-DB-005` | medir o tempo de boot |
| `0016` | [#192](https://github.com/lucascantarelli/wyd/issues/192) | `migrations-checklist.md` §3 | seed de taxonomia sem fonte reconferida |
| `0017` | [#193](https://github.com/lucascantarelli/wyd/issues/193) | `migrations-checklist.md` §3 | seed de catálogo de itens sem fonte reconferida |
| `0018` | [#194](https://github.com/lucascantarelli/wyd/issues/194) | `migrations-checklist.md` §3 | seed de catálogo de skills sem curadoria |
| `0020` | [#195](https://github.com/lucascantarelli/wyd/issues/195) | `migrations-checklist.md` §3 | seed de mundo sem contagens verificadas |
| `0023` | [#196](https://github.com/lucascantarelli/wyd/issues/196) | `migrations-checklist.md` §3 | seed de regras sem valores verificados |
| `0027` | [#197](https://github.com/lucascantarelli/wyd/issues/197) | `migrations-checklist.md` §3 | seed de quests e eventos sem fonte |
| `OPS-04` | [#198](https://github.com/lucascantarelli/wyd/issues/198) | `wyd-ops/docs/lacunas.md` | provedor, backup e RPO/RTO adiados pelo dono |
| `LCLI-05` | [#199](https://github.com/lucascantarelli/wyd/issues/199) | `wyd-client/lacunas.md` | evidência do titular para distribuir o cliente |

## 4. Regra de atualização

| Quando muda | O que esta página exige na mesma entrega |
|---|---|
| requisito nasce, muda ou é retirado | a linha correspondente nasce, muda ou desaparece; a página dona é atualizada antes |
| tabela entra, muda de nome ou é retirada | a coluna `Tabela` acompanha `../dicionario-dados/` e a migration |
| porta do contrato muda | a coluna `Porta` acompanha `../arquitetura/componentes-c4.md` |
| teste é escrito | `P` vira o nome do teste e o `CAP-nn` da matriz, ou `P` desaparece quando o alvo não existe mais |
| cenário é executado e passa | `Teste` troca `P` por `V`, com o `CAP-nn`, o alvo e a data; execução sem verde não muda a célula |
| alvo de teste nasce ou muda de nome | §1.1 acompanha `tests/index.md` §2 e o `Cargo.toml`; a natureza da linha continua a mesma |
| issue é criada | a coluna `Issue` recebe o número; a onda deixa de ser a única informação |

Atualizar a matriz **não** cria requisito nem muda limiar: quem faz isso é a página dona, pela regra de
[`index.md`](index.md) §"Como um requisito nasce, muda e é retirado".

## 5. O que esta página não decide

- **Não enuncia requisito:** repete só o resumo; o texto, o limiar e o critério de aceitação ficam na
  página dona.
- **Não cria issue nem escolhe onda:** a alocação é do roadmap e da fila de §4 de
  `lacunas.md`, na raiz do sistema.
- **Não mede cobertura de código:** percentual de linha é da verificação; aqui o que se conta é requisito sem
  teste e tabela sem requisito.
- **Não declara requisito coberto:** `P` é alvo previsto; cobertura só existe com teste executado.
- **Não decide o que fazer com os 94:** o vazio é registrado aqui; transformá-lo em requisito é trabalho
  de quem enuncia, e lacuna se registra em `lacunas.md`, dono único, na raiz do sistema.
