> Pergunta: "qual é o foco efetivo daqui por diante e, para cada decisão aberta de foco, verificação de código, escopo das `migrations/`, critério de organização e dependências, qual opção resolve mais bloqueios, o que ela adia e o que só o dono pode decidir?"
> Público: dono do produto, arquitetura, `wyd-ops` e quem coordena as frentes
> Dono: arquitetura publica; **foco e escopo são decisão do dono do produto; verificação e dependências são de `wyd-ops` + arquitetura**
> Base: `planejamento-0.1.0/wyd-0.1.0.md` §1 e §6; `planejamento-0.1.0/wyd-db/lacunas.md` §6.6.22–§6.6.24; `planejamento-0.1.0/wyd-db/specs/regras/capacidades.md`; `planejamento-0.1.0/wyd-db/docs/specs/rastreabilidade.md` §1.1–§3.4; `AGENTS.md` §8 e §9; `docs/devops/index.md`; `proposta-versoes-e-cobertura-funcional.md`
> Revisado em: 2026-12-02

**Estado:** proposto (2026-11-24) — **quadro canônico de foco e decisões**; recomendação publicada. **Nota do dono (2026-12-06):** o caminho executivo passa a ser **wire-first** (GOV-06 = B); o quadro §0.1 permanece como histórico da decisão D-01, e a execução ativa é a épica #416 (wire-first) com as issues #397–#415. A frente A foi iniciada em 2026-11-26, com `WYDDB-001` e `WYDNET-F0` aceitas; esta página continua `proposto`. A fase de mTLS do controle (`ADR-OPS-0022`, **aceito em 2026-12-07**, obrigatório sem flag) fica **fora** do #416, na fatia `planejamento-0.1.0/wyd-ops/docs/planos/fatia-002-mtls-admin-server.md`, e entra antes do primeiro deploy fora de loopback — não desbloqueia captura, schema ou `EPROD`.

**Atualização de 2026-11-29 (`V`) — decisões tomadas depois da revisão de 2026-11-24.** `D-05` foi
aprovada em 2026-11-25: a toolchain e o pin por digest das cinco bases estão aplicados, e o workspace
Cargo único com lock na raiz **não** foi executado (`AGENTS.md` §4: a raiz continua sem `Cargo.toml` de
workspace). `OPS-05` fechou em 2026-11-26 com 121 itens no board; `Q-SKILL-1` (skills no cloud) e
`OPS-06` (seis formas de citação fora do escopo) fecharam em 2026-11-29. Nenhuma delas troca o foco:
**A (finalizar o `wyd-db`) continua a decisão do dono de 2026-11-24 (`D-01` = A)**. O placar medido nesta
data é 55 páginas `aceito` / 462 `proposto` (514 no censo de documentação: 271 publicadas + 243 de planejamento, 1 fora), 121 lacunas (110 fechadas + 11
bloqueadas), 27 de 39 capacidades e 122 issues (117 abertas, 5 fechadas, com a #230 fora do board); o
dono desses números é
`checklist-aceite-donos.md`. Repriorizar sistemas, trocar a ordem das frentes ou importar a #230 no board
não é decisão desta página: fica na lista de decisões do dono em §0.1 e na
`checklist-aceite-donos.md`.

**Esta é a página canônica.** As páginas que medem frentes citam este quadro e não publicam uma segunda recomendação. O `foco-e-sequencia.md` continua dono da medição interna do `wyd-db` e das perguntas de seed; o dossiê histórico foi absorvido pela pauta em `checklist-aceite-donos.md` e pelos `lacunas.md` dos sistemas. Nenhum dos dois substitui a ordem e as escolhas registradas aqui.

**Atualização de 2026-12-17 (`V`):** a fila ativa fechou a `N3`, a `N4` e a `N5` do `wyd-net` (adaptador Tokio consumido pelo listener CPSock; guarda de importação/300 linhas em `tests/guardas.rs` + `tests/guardas/regras.rs`; revisão da `N4` em 2026-12-18 corrigiu o prazo total do handshake, adicionou testes de handshake lento e de serialização de escritores concorrentes, ajustou o listener CPSock, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`; a revisão da escrita em 2026-12-18 fechou a isenção da escrita crua com porta só em `escrever_com_timeout`, primitivo único `escrever_na_metade_com_prazo`, `ConexaoTokio::escritor` interno e `SessaoDeRede::escrever` por fase; 78 testes verdes no estado atual (68 na `N5`), cobertura de 2026-12-17 em 89,03% linhas/89,77% regiões não remedida após as revisões e loopback na §4.6.4 de `medicoes-lnet-01-lbot-03.md`), a `P3`–`P5` do `wyd-protocol`, o gerador versionado `LPRT-16` entregue em 2026-12-17 (item 54 da fila) e a `Q-CORE-5` (`LCORE-22`) do `wyd-core`; os planos de camadas (`N0`–`N5`, `P0`–`P5`, `C0`–`C4`/`C6`, `S0`–`S5`, `R0`–`R7`, `B0`–`B6`, `W0`–`W5`/`B0`–`B5`, `L0`–`L6`/`U1`–`U4`/`U6`, `P0`–`P6`, `P0`–`P7`) estão concluídos e não há próximo item executável desbloqueado na fila. A captura A1/golden e o golden seguem pendentes de operação; os itens externos (`A11`, `A20`, `M21`, `G-18`) seguem bloqueados.

## 0.0 Decisão vigente (2026-12-06)

**GOV-06 = B — wire-first.** A frente ativa é o fio; `LCLI-03`, `LPRT-03` e `LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro e `LNET-01` foi medida e fechada em 2026-12-17; `A11` segue externa. O fluxo CPSock de login, seleção/entrada em cena e movimento e o `ECAP`/peer/CLI já estão implementados (`V`, 2026-12-17), restando a captura A1/golden e a cena jogável com catálogo de mapas. O quadro §0.1 e a recomendação de A abaixo são **histórico da decisão D-01 (2026-11-24)** e não a ordem vigente.

## 0. A recomendação

**Foco aprovado em 2026-11-24 (D-01 = A): frente A — finalizar o `wyd-db`. A leva `migrations/` executou 28 `.sql` do zero, cenários verdes e teve as 27 páginas aceitas (D-03 = A).**

O `wyd-db` tem **1** célula pendente (`Teste`; as 40 `Issue` estão vinculadas) em `rastreabilidade.md` §1, **12** das **39**
capacidades sem execução (`capacidades.md` §7) e **108** atos de aceite, **102** em `docs/` e **6** em `migrations/` (`pendencias` §1):
as **27** páginas de `migrations/` foram aceitas em 2026-11-24, e a pasta está com **28 de 28**. Já rodaram
**27** capacidades (`CAP-24`–`CAP-39` em `sistema_pg`/`runner_pg`, `CAP-01`–`CAP-07` em `contrato_migrations`,
`CAP-20`–`CAP-21` em `sistema_sessoes` e `CAP-22`–`CAP-23` em `sistema_stack_caps`, 2026-12-03) e a matriz
está **27 de 39**.

Por que A: os **108** atos não esperam terceiro — são revisão e aceite; os **7** itens travados por terceiro
(**6** seeds e `CAP-08`) ficam fora deles, e as **2** `Q-BLK` (`20`, `22`) foram respondidas em A em 2026-11-24. B fecha
**0** bloqueio do piloto e libera **48** `RF` (`admin` 15 + `portal` 33) e **1** plano diretor; C fecha **3**
células e **0** das **9** linhas sem página; D fecha **1** página e **1** harness, ambos dentro do caminho de A
(§3). A pergunta de foco está em §0.1 (D-01).

**Recomendação única: manter A.** É a única frente que fecha item do piloto sem terceiro: **1** célula pendente
e **108** atos, com **40** issues vinculadas. O **ato 2** (`migrations/serie-e-regras.md`) e o **ato 3**
(runner `src/migrate` + `MigrateConfig`, com **D-02** respondida em B) foram **concluídos em 2026-11-25**
no escopo de lib/fakes; a próxima fatia é o **ato 4**, hoje só `CAP-39` (cobertura **26 de 39**),
depois o **ato 5** (**40** issues + **136** atos de `docs/`); o **ato 6** (seeds/captura) espera terceiro.
`Q-SERIE-1` = B está implementada: 28 `down` provados como SQL em PG17 via `psql` (`wyd-db/migrations/serie-e-regras.md` §9.2). `Q-SEP-1` = A′ também foi aplicada — os 28 nomes agora usam `_` e parseiam — e `CAP-37` foi fechada por `runner_pg` (7/7 em PG17, 2026-11-27). O que ainda impede o runner de aplicar a série real são as seis versões ausentes. `CAP-38`/`CAP-39` seguem abertas. B não fecha item do piloto, C fecha **3 de 24** células e D já foi absorvida pelo ato 2 concluído (§3–§5).

Esta página é o **único lugar publicado** que ranqueia as frentes do projeto. Ela não substitui o plano
de fases (`wyd-0.1.0.md` §6), nem o registro de pendências (`lacunas.md` §6.6), nem a
medição interna do piloto (`wyd-db/foco-e-sequencia.md`): ela usa os números deles e diz qual vem agora.

**Por que ela mora aqui:** o dono convencional do ranking é `wyd-0.1.0.md` §6.2, que **não é publicado**;
o `docs/` do `wyd-db` está no teto de **144** páginas; e `wyd-ops` é o sistema de processo, com `docs/`
publicado e sem teto. Não existe convenção para “página de ranking do projeto”, então esta é a opção mais
próxima já usada — e a única que fica navegável no site.

## 0.1 Quadro canônico de decisões (vigente em 2026-11-25)

Cada decisão traz o que está bloqueado hoje, as opções reais, a recomendação, o motivo medido e o que
deixa de ser possível na opção não escolhida. **D-01, D-03, D-04 e D-05 foram aprovadas em A e D-02 em B, em
2026-11-24 (D-04 em 2026-11-25)**; a execução de D-01/D-03 está em §0.2 e a política de D-02, em §0.1
e no plano de CI. **D-05 foi aprovada em A em 2026-11-25**; o dossiê está em
`../dossie-d-05.md` e o plano de migração, em `../plano-migracao-d-05.md`; a auditoria de D-04 está
em `../auditoria-de-organizacao.md`. **D-06 = A foi decidida em 2026-11-25** (§0.1, D-06): a frente é
finalizar o `wyd-db`; D-05 permanece aprovada e não é reaberta. **Ato 2 e ato 3 concluídos em 2026-11-25**
(`migrations/serie-e-regras.md` em `aceito` e runner em lib/fakes — testes verdes; ver
`../../wyd-db/migrations/serie-e-regras.md` §8); a próxima fatia é o **ato 4** (`CAP-39`), com
`CAP-37` já fechada por `runner_pg`.
**`Q-SERIE-1` = B está implementada** (§9.2 do dono): os 28 arquivos têm `down` e o ciclo SQL passou em PG17. **`Q-SEP-1` = A′ também foi aplicada:** os nomes com `_` parseiam. A série ainda não é carregável apenas pela contiguidade (seis versões ausentes).

### D-01 — Qual frente recebe o foco?

**Aprovada em 2026-11-24 (A):** o foco é finalizar o `wyd-db`; a ordem dos atos está em §0.2.

**Bloqueado hoje:** **108** atos de aceite, **24** células `teste` pendentes (as **40** `issue` estão vinculadas), **35**
`WYDDB` abertas (5 fechadas: #82, #83, #84, #86 e #111) e **19** capacidades sem execução (**20 de 39**); as **2**
`Q-BLK` (`20`, `22`) foram respondidas em A em 2026-11-24. A alternativa B tem **48** `RF` (15 `admin` + 33 `portal`), **10** sistemas sem
`RF`, **12** planos e **1** plano diretor ausente (`wyd-ops`); a C tem **3** células `teste`, **9** linhas
sem página e **4** sem `CAP-nn`.

| Opção | O que fecha/entrega | O que adia | Custo | Disponível hoje |
|---|---|---|---|---|
| **A — finalizar o `wyd-db`** | **24** células + **136** atos + **40** issues vinculadas + **19** capacidades; **0** `Q-BLK` | as **48** `RF`, **12** planos e **1** diretor de B; as **3** células de C | 27 aceites (feitos) + `serie-e-regras` + runner + cenários + 138 atos + 40 issues | **sim**: 0 item de A espera terceiro |
| **B — expandir os outros sistemas** | **48** `RF`, **12** planos e **1** plano diretor (`wyd-ops`); **0** bloqueio do piloto | **24** células, **19** capacidades e **40** issues de A; as **3** células de C | 10 sistemas a numerar + 12 planos + 1 diretor | parcial: 10 sistemas andam sem terceiro; `protocol` e `client` não |
| **C — fechar lacunas transversais** (rastreabilidade + regras) | **3** células `teste` (`RF-DB-003`, `006`, `014`) + 1 verificação de cobertura; **1** página + **1** harness | **21** células, **19** capacidades e **40** issues de A; **48** `RF` e **12** planos de B | 3 `CAP` + 1 verificação + 1 página + `tests/common/` | **sim**, mas o retorno é **3 de 24** células; **0** das 9 linhas sem página |

**Recomendação: A.** É a única frente cujos fechamentos estão disponíveis hoje e cujo produto é
verificável (schema, teste, DDL). B não fecha bloqueio do piloto e C fecha **3 de 24** células; as **9**
linhas sem página não são fecháveis por cenário (2 de outro sistema, 1 verificação de CI e 6 verificação de série).
Regras e padrões (**D** na leitura antiga) não são uma quarta opção: são o passo 2 de A.

**Se B for escolhida:** as **24** células, **19** capacidades e **40** issues de A ficam paradas; o DDL
de `portal`/`admin` segue proposta e a implementação deles continua esperando A. **Se C for escolhida:**
A fica com **21** células e **19** capacidades sem execução, e B continua sem o DDL aceito. **Se A:**
B pode numerar os **48** `RF` em paralelo, mas a implementação de `portal`/`admin` espera o DDL de A.

### D-02 — Política da verificação de código: cobertura e segurança

**Aprovada em 2026-11-24 (B).**

**Bloqueado hoje:** o `ci.yml` cobre fmt/clippy/unitários e publica cobertura informativa; os jobs `pg` e
`gate-db` rodam os cenários de schema em matriz PG17; `audit e deny` roda `cargo audit`/`cargo deny`. A matriz tem
**24** células (tipo `teste`) pendentes e **19** capacidades sem execução. O `AGENTS.md` §8 exige **85%**
por sistema, medido na verificação.

**O que travava:** o **ato 3** (runner) esperava esta política; respondida em B, ele deixa de ter essa
dependência. O **ato 2** (`serie-e-regras`) nunca dependeu dela.

| Opção | Cobertura | Segurança | Efeito imediato |
|---|---|---|---|
| **A — bloquear 85% agora** | `--fail-under-lines 85` no `ci.yml` desde já | `cargo audit` + `cargo deny` bloqueantes | pode reprovar PR por cobertura de linha do `dsn`, sem provar as **19** capacidades; força teste do que ainda não tem alvo |
| **B — 85% na verificação do sistema; informativo no `ci.yml`** | **bloqueante** quando o sistema declarar a verificação fechado; **informativo** no incremental até lá | `cargo audit` + `cargo deny` **bloqueantes agora** | mantém o invariante de release sem transformar cobertura de linha em prova de capacidade; segurança entra já |
| **C — tudo informativo até a 0.1.0** | sem bloqueio até a release | sem bloqueio até a release | adia a dívida e deixa vulnerabilidade entrar; não recomendado |

**Recomendação: B.** O invariante é **85% por sistema na verificação**, não “85% de qualquer linha no PR”;
os testes atuais não cobriam as células pendentes de então, então um bloqueio agora mediria o `dsn`,
não a capacidade. `cargo audit`/`deny` são baratos hoje (o crate não tem dependência) e devem ser
obrigatórios; a dependência Python do site (Zensical) fica fora do `cargo audit` e exige
`pip-audit`/hash em item separado.

**Se A:** PRs podem ficar vermelhos por uma métrica que não prova capacidade e o time pode ser levado a
escrever teste de linha em vez de teste de contrato. **Se C:** vulnerabilidade e regressão de cobertura
entram sem barreira. **B** preserva a barreira onde ela é exigível e não finge que o slice atual já é o
verificação do sistema.

**Executado em 2026-12-07:** com a verificação do sistema fechado, o job `coverage-db` passou a medir `wyd-db` com PostgreSQL 17 e todos os alvos por estado de banco, com `--fail-under-lines 85`; a medição ficou em **61,90%** de linha (1535 de 2480, sem os dois `bin/`) e o check ficaria vermelho até a cobertura subir — o piso é real, não reescrito. **Fechado no mesmo dia:** com o alvo `unidade` e o caso de recusa de grant em `sistema_pg`, a cobertura do mesmo recorte subiu para **88,28%** (2320 de 2628, remedido com as seeds aplicadas) e o piso passou; `RNF-DB-001` está `V` em `rastreabilidade.md`.

**O que a aprovação em B vale a partir de agora:** a cobertura de **85%** continua **bloqueante na verificação do
sistema**, não no PR — no `ci.yml` ela é **informativa** até o sistema declarar a verificação fechado; `cargo audit`
e `cargo deny` são **bloqueantes**. **Passo 8a executado em 2026-11-24:** o job `audit e deny` do `ci.yml`
roda os dois com `wyd-ops/deny.toml`, o job `cobertura` publica cobertura sem `--fail-under`, e a falha aparece como
job vermelho (advisory: exit 1; licença: exit 4; `Cargo.toml` sem lock: `::error::`). O `pip-audit`/hash do
site (Zensical) continua item separado, e D-05 foi aprovada em A para toolchain e versões (dossiê em `../dossie-d-05.md`).

### D-03 — Escopo das 27 páginas de `migrations/` e das 2 `Q-BLK`

**Aprovada em 2026-11-24 (A), com `Q-BLK-20` = A e `Q-BLK-22` = A, e executada no mesmo dia.**

**Bloqueado hoje:** nada na assinatura das páginas — as **27** foram aceitas em 2026-11-24 e a pasta está
com **28 de 28** `aceito`. A leva tem **28** `.sql` aplicados e **cenários verdes. Restam **141** atos,
todos de `docs/`, **40** issues e **6** seeds; `Q-BLK-20` e `Q-BLK-22` foram respondidas em A.

| Opção | Migrations | `Q-BLK-20` (catálogo) | `Q-BLK-22` (teto) | Efeito |
|---|---|---|---|---|
| **A — aceitar as 27 agora** | **168 → 141** atos; runner liberado | **A**: catálogo pós-`0.1.0`; `CAP-08` declarada não executável | **A**: as 12 páginas de `tests/` não contam no teto de **144** | fecha a leva, libera os passos 2–4 e mantém os **6** seeds fora (terceiro) |
| **B — aceitar só depois do runner** | 27 atos e runner adiados | **B**: catálogo entra e **1** capacidade passa a segurar **28** `.sql` | **B**: teto vai a **156** | amarra o aceite à prova, mas o runner nasce sobre página `proposto` |
| **C — manter `proposto` até a release** | **168** atos permanecem | decisão adiada | decisão adiada | a leva não fecha e o runner nasce sob página não assinada |

**Recomendação: A**, com `Q-BLK-20 = A` e `Q-BLK-22 = A`. O que já foi provado é a série: **28** `.sql`
aplicaram do zero e **cenários rodaram; o que falta é a assinatura editorial, não uma nova prova. A
opção B inverte a ordem e transforma **1** capacidade (catálogo) em bloqueio de **28** `.sql`; a C mantém
os **168** atos e o runner sobre página não assinada. Os **6** seeds não entram em nenhuma das opções:
eles dependem de dado e continuam **6** até a curadoria.

**Se B:** os **27** atos e o runner esperam; `Q-BLK-20 = B` impede a leva de fechar sem o catálogo e
`Q-BLK-22 = B` muda o critério de release de **144** para **156**. **Se C:** os **168** atos e as **2**
decisões ficam em aberto no fechamento. **Se A:** o runner nasce sob página assinada e `CAP-08` fica
declarada não executável, sem esconder a lacuna.

### D-04 — Critério para declarar “organização definida” nos sistemas sem código

**Aprovada em 2026-11-25 (A).** A auditoria por sistema está em
`../auditoria-de-organizacao.md`: na medição de 2026-11-24, **2 de 13** sistemas foram declarados
organizados (`wyd-db` e `wyd-admin`) e **11** ainda não; a segunda passada de 2026-11-25 fechou os 13
(ver “Resultado da auditoria” abaixo).

**Estado medido antes da aprovação:** a afirmação “todos os sistemas têm organização definida” não é verdadeira. São **13**
sistemas; **12** não têm código de produto (o `wyd-docs` tem implementação Python de documentação), **8**
dos **9** diretórios de crate estão vazios, **10** sistemas não têm `RF` numerado e **1** (`wyd-ops`) não
tem plano diretor. Só há **2** manifestos de dependência reais (`crates/wyd-db/Cargo.toml` e
`wyd-docs/requirements.txt`, hoje `wyd-ops/pyproject.toml`; `wyd-ops/deny.toml` é política).

**O que travava:** a declaração dos **12** sistemas, não a sequência de A (§0.2).

| Opção | O que conta como “organizado” | O que permite afirmar | O que deixa de fora |
|---|---|---|---|
| **A — planejamento completo, sem código** | fronteira + contratos com dono + árvore `src/`, `tests/` e `ops/` + requisitos com ID + plano de teste + roadmap com DoD + dashboard com verificação | **12** sistemas podem ser auditados e declarados **um a um**; código continua proibido antes do aceite | sistemas que não passarem no checklist; na medição de 2026-11-24, **10** sem `RF` e **1** sem plano |
| **B — código mínimo** | só conta quando houver crate/manifesto, build e teste | na medição de 2026-11-24, apenas `wyd-db` (e o site); **12** esperavam | contradiz “planejar antes de codar” e adia a declaração de **12** sistemas |
| **C — abertura atual basta** | fronteira + contratos + lacunas nomeadas | qualquer sistema aberto vira “organizado” | ignora **10** sem `RF`, **1** sem plano e **8** crates vazios; a afirmação fica falsa |

**Recomendação: A.** “Organização definida” é um estado de **planejamento verificável**, não de código;
mas não é o estado “aberto”. Um sistema só recebe o carimbo depois de mostrar a árvore de código/testes/ops,
os requisitos, o plano de teste, o roadmap com DoD e a verificação. **Implementável** é um estado posterior:
páginas aceitas + manifesto + verificação de código. A recomendação não declara os **12** de uma vez: ela obriga a
auditar cada um e a aceitar a ausência justificada de `ops/` quando não houver operação própria. O
checklist e a árvore alvo estão em `wyd-0.1.0.md` §8.7 (aprovada em 2026-11-25); D-04 = A aprovada é
o que os torna exigíveis. Na medição de 2026-11-24, **1** crate tem código, **8** crates têm só
`.gitkeep`, **10** sistemas não têm `RF` e `wyd-ops` não tem plano diretor: a afirmação “todos
organizados” ainda era **falsa**. **Recontado em 2026-11-29:** 3 crates com comportamento (`wyd-db`,
`wyd-launcher`, `wyd-ops-signer`), 7 com esqueleto e os 13 sistemas com `RF`/`RNF` e roadmap com DoD.

**Se B:** os **12** sistemas sem código ficam sem declaração até existir crate, o que inverte a ordem do
projeto. **Se C:** “organizado” passa a significar “aberto” e os **10** sem `RF`/`1` sem plano ficam
escondidos. **Se A:** a declaração é seletiva e verificável; nenhum sistema ganha o carimbo por simetria.

**Resultado da auditoria (2026-11-25, segunda passada):** **13 de 13** sistemas passam no checklist de
organização; os contratos O1–O5 do `wyd-ops` estão aprovados e O4/O5 formalizados. O que falta agora não é
organização: é aceite editorial, captura, medição, implementação ou decisão humana. A lista por sistema
está em `../auditoria-de-organizacao.md` §3 e as perguntas consolidadas em `lacunas.md` §4.

### D-05 — Política de dependências e versões

**Aprovada em 2026-11-25 (A).** Adotar o workspace Cargo único na raiz, com `rust-toolchain.toml`,
`Makefile`, **um** `Cargo.lock`, ações por SHA e imagens por digest. O dossiê completo está em
`../dossie-d-05.md`; a execução, com passos, DoD e rollback, está em `../plano-migracao-d-05.md` e
**ainda não foi executada**.

**O que destrava:** o segundo crate Rust sem repetir lock/toolchain. O passo 2 do `wyd-db` e a verificação
de documentação **não** esperam D-05. **O que D-05 não fecha:** as **6** lacunas abertas + **1** proposta,
que dependem de captura, direitos ou medição.

### D-06 — Qual frente executa primeiro depois de D-05?

**DECIDIDA EM 2026-11-25: A — finalizar o `wyd-db`.** D-05 continua aprovada com plano de migração
pronto e não executado; D-06 escolhe a **ordem de execução**, não reabre D-05. A referência anterior a
“aberta” fica substituída por esta linha. D-06 escolhe a **ordem de execução**; não reabre D-05, não aceita
página e não autoriza código. O **ato 2** e o **ato 3** de A já foram concluídos no escopo de lib/fakes;
**`Q-SERIE-1`** (B implementada) e **`Q-SEP-1` = A′** (aplicada) são decisões internas de A, registradas em `../../wyd-db/migrations/serie-e-regras.md` §9–§9.1.

| Opção | O que destrava/fecha hoje | Depende de | O que fica parado sem ela |
|---|---|---|---|
| **A — D-01 / `wyd-db`** — runner em lib/fakes → prova PgAdapter/CAPs → 40 issues + 137 atos | **138 atos** (139 `docs/` + 1 `migrations/`), **64 células** (24 `teste` + 40 `issue`) e **40 issues** (#82–#121) (§2 e §3); ato 2 (`down` por psql) e ato 3 concluídos; `CAP-37` fechada por `runner_pg`, `CAP-38`–`CAP-39` = **2 células `teste`**; passo 5 = **40 issues + 137 atos** (§0.2) | série ainda não é carregável por seis versões ausentes; 6 seeds e `CAP-08` dependem de dado externo | 138 atos, 64 células e 40 issues continuam parados; `portal`/`admin`/`server` seguem sem o DDL aceito |
| **B — Executar a migração D-05** | **10 crates** (todos com `Cargo.toml` e `src/`; medido em 2026-11-29), **6 comandos `--manifest-path`** e **2 imagens externas/6 referências sem digest**; **0 atos, 0 issues, 0 células**; destrava o segundo crate e um único lock/toolchain (`dossie-d-05.md` §2; `plano-migracao-d-05.md`) | Nenhuma externa; D-05 já aprovada | Os 8 crates vazios e o segundo crate ficam sem padrão; o CI continua repetindo o manifesto do `wyd-db` |
| **C — A1 / `wyd-protocol`** — captura, peer e segunda leitura | **6 `RF` + 6 `RNF`**, árvore, teste e roadmap na segunda passada; **2 lacunas de captura** (`LPRT-03`, `LPRT-06`); **0 atos/issues** | A1 autorizada em 2026-11-23; captura externa pendente; código também espera D-05 e página `aceita` | O codec e o fio continuam sem captura; `net`, `core` e `bots` não começam a integração |
| **D — `wyd-server`/`wyd-net`** — esqueleto de ponta a ponta e medição | **7 `RF` + 6 `RNF`** no server, **8 `RF` + 6 `RNF`** no net; árvore, teste e roadmap na segunda passada; **`LNET-01` medida em 2026-12-17; `N3`, `N4` e `N5` fechadas em 2026-12-17; plano `N0`–`N5` concluído e sem item executável desbloqueado** | A1 e a fatia do server; a medição em loopback fechou `LNET-01`, a `N3` aplicou os tetos no CPSock com recusa tipada, a `N4` levou TCP/tasks/timeouts para `adaptador/tokio` e a `N5` fechou a guarda de importação/300 linhas (78 testes verdes no estado atual após as revisões de 2026-12-18, com timeout de escrita pelo prazo ocioso, EOF prematuro em `ler_exato`, primitivo único de escrita, `ConexaoTokio::escritor` interno e revisão da escrita por fase) | Sem o esqueleto não há E2E; os itens restantes dependem do dono/captura A1 |

**Recomendação: A — D-01 / `wyd-db`.** É a única opção que fecha itens já mapeados **hoje**: 138 atos,
64 células e 40 issues; B, C e D fecham **0** atos/issues no curto prazo. D-05 já está aprovada e o
plano pode esperar a vez sem perder a decisão; C depende de captura externa; D depende de A1 para o fio
de jogo, e a medição `LNET-01` já fechou em loopback no Compose em 2026-12-17.

**doneWhen do caminho A:**

1. `migrations/serie-e-regras.md` em `aceito` — **1 ato** — **concluído em 2026-11-25**.
2. Runner `src/migrate` + `MigrateConfig` com o alvo `contrato_migrations` verde — **1 alvo** —
   **concluído em lib/fakes** (testes; o PG17 de sistema ainda não rodou).
3. **`Q-SERIE-1` = B implementada e `Q-SEP-1` = A′ aplicada:** 28 `down`, ciclo SQL PG17 e 28 nomes
   com `_` parseáveis; o `PgAdapter` ainda não carrega a série real só pelas seis versões ausentes.
4. `CAP-39` verde — **1 célula `teste`**; `CAP-37` fechou em `runner_pg` (7/7) e `CAP-38` mediu em 2026-12-02, com a cobertura em **26 de 39**.
5. **40 issues** vinculadas e **138 atos** de `docs/` aceitos; verificação do `wyd-db` verde. Os **6 seeds** e
   `CAP-08` continuam fora por dado/terceiro.

**Resposta registrada em 2026-11-25: A** (D-01/`wyd-db`), pelo volume de 142 atos e 64 células contra 0 nas
demais. B, C e D seguem possíveis depois; D-06 não reabre D-05.
**Decisão interna que acompanha A:** `Q-SERIE-1` = B foi implementada e provada como SQL (§9.2);
`Q-SEP-1` = A′ foi aplicada e os 28 nomes parseiam (§9.1).

## 0.2 Ordem recomendada e impacto em bloqueios

A ordem abaixo é a de **execução**, não a de implementação: nenhum passo de código é executado neste
turno. Os passos 1–3 estão concluídos (o 3 em lib/fakes); os passos 4–5 são a frente A; o passo 6 é terceiro.

| # | Passo | Resolve/fecha | Desbloqueia | Depende de |
|---:|---|---|---|---|
| **0** | Decisões do dono | **6** decisões fechadas (D-01–D-06); `Q-SERIE-1` implementada; `Q-SEP-1` = A′ e `Q-ALVO-1`–`03` decididas e aplicadas | **40** issues, **12** sistemas e a verificação de código; a auditoria de D-04 saiu e os **27** aceites de `migrations/` já saíram | arquitetura + `wyd-db` |
| **1** | Aceitar as **27** páginas de `migrations/` | **feito em 2026-11-24** (D-03 = A): **27** atos, **168 → 141** | runner (passos 2–4); leva de `migrations/` fechada | — (concluído em 2026-11-24) |
| **2** | `migrations/serie-e-regras.md` | **feito em 2026-11-25**: **1** página/ato `aceito` | contrato do ledger para o runner | passo 1 (concluído) |
| **3** | Runner `src/migrate` + `MigrateConfig` | **feito em 2026-11-25** em lib/fakes: **1** alvo (`contrato_migrations`), testes | **3** `CAP` e a verificação de código do banco (PG17 ainda não) | passos 1–2; D-02 = B (2026-11-24) |
| **4** | `CAP-39` (`CAP-37` e `CAP-38` fechadas) | **1** capacidade / **1** célula `teste`; **27 de 39** | **1** célula; restam os demais `teste` para os outros alvos | passo 3; as seis lacunas de versão para a série real |
| **5** | **40** issues + **136** atos de `docs/` | **40** células `issue` vinculadas + **136** atos de `docs/`; **21** `teste` seguem para código | **40** issues autorizadas; fecha os **136** atos de `docs/` restantes | passos 1 e 4; `Q-SERIE-1` não bloqueia o aceite |
| **6** | Seeds/captura | **6** seeds + **6** lacunas abertas + **1** proposta | **0** hoje; só quando o terceiro entregar | terceiro/dado |

**Por que o passo 1 vem antes do passo 5, que fecha mais itens:** o passo 5 depende de o DDL estar
assinado e o runner existir; o passo 1 é o primeiro ato de **27** itens que não espera código; os **136** atos de `docs/` são a maior
carga de revisão e entram depois para não abrir 137 páginas antes do runner. A ordem por
“resolve mais bloqueios primeiro” é: **1** (27 atos da leva `migrations/`, custo de aceite), **5** (108 atos + 40 issues, custo
de revisão), **4** (3 células, custo de código), **2–3** (1 página + 1 alvo, habilitam o runner). O passo
0 não fecha item, mas sem ele nenhum dos outros começa. **Os passos 1–4 estão parcialmente feitos** — 1–3
concluídos e `CAP-37` fechada —; o próximo é concluir o passo 4 com `CAP-39`, condicionado à
contiguidade apenas na parte que usa a série real.

**O que a ordem não resolve:** os **6** seeds, as **6** lacunas abertas e a **1** proposta não entram em
nenhum passo porque dependem de terceiro; `CAP-08` já está declarada não executável (`Q-BLK-20` = A), mas
segue **0 coberta**.

## 0.3 Sequência depois de D-05

D-04, D-05 e **D-06 = A** estão aprovadas; a frente em execução é **D-01 /
`wyd-db`**, porque é a única candidata que fecha itens já mapeados hoje. Cada linha abaixo traz o
pré-requisito e o que **não** resolve.

| Ordem | Frente | Pré-requisito que a destrava | O que resolve | O que não resolve |
|---:|---|---|---|---|
| **0** | **D-06** — escolher A/B/C/D | resposta do dono; dossiê §0.1 | **A:** 108 atos/64 células/40 issues; **B:** 9 crates/6 manifestos; **C:** 33 `RF`/10 `RNF`; **D:** 5/131 páginas | não executa nenhuma frente por si só |
| **1** | **D-01 / `wyd-db`** — ato 2/3 concluídos → prova pelo runner/CAPs → 40 issues + 108 atos | **D-06 = A**; ato 2/3 feitos; `Q-SERIE-1` implementada; `Q-SEP-1` aplicada; série ainda bloqueada por seis versões ausentes | `CAP-37` + 40 issues e 108 atos ao fim | 6 seeds e `CAP-08` dependem de dado/terceiro |
| **2** | **D-05 = A** — executar o plano de migração | **D-06 = B**; D-05 já aprovada | workspace, 1 lock, toolchain, Makefile, 6 comandos e digests; segundo crate destravado | **0** atos/issues; não fecha lacunas de captura |
| **3** | **D-04 / `wyd-portal`** — árvore `src/`/`tests/` + plano de teste | **D-06 = C**; D-04 aprovada, sem D-05 | fecha o checklist do portal; 33 `RF`/10 `RNF` já existem | **0** atos/issues; não implementa o portal |
| **4** | **D-04 / `wyd-protocol`** — `RF`, árvore, teste e roadmap | **D-06 = D**; captura `LPRT-03`/`LPRT-06`; código também espera D-05 e página `aceita` | planejamento do codec; depois destrava `net`/`core` | 5/131 páginas; 2 lacunas de captura |
| **5** | **runtime `net`/`core`/`server`** | contratos do protocol + D-05 = A + páginas `aceitas` | implementação em cadeia | captura e dados externos |
| **6** | **`sim`/`launcher`/`client`/`bots`** | decisões próprias + D-05 quando Rust + captura | fórmulas, assinatura, direitos e carga | lacunas de terceiro |
| **7** | **`docs`/`ops`** | depois do runtime; D-04 para o carimbo | `RF-DOC`/`RF-OPS` e checks | não bloqueia a onda jogável |

**Regra de leitura:** D-05 está aprovada, mas é a opção **B** de D-06; o plano pode esperar sem perder
a decisão. **O ato 4 do `wyd-db` é a próxima execução de D-06 = A**, com `CAP-37` já fechada e a
nomenclatura resolvida; resta `CAP-39` e a contiguidade da série real. O `wyd-portal` é a organização mais barata e
não depende de D-05, porque é Next.js. As **6 lacunas abertas + 1 proposta** ficam no passo 6 do
`wyd-db`/captura, não em D-06.

## 0.4 Ordem recomendada das decisões abertas

A ordem abaixo é a de **resposta do dono**, não a de execução; as opções e consequências estão na tabela
§7 e nas notas indicadas, sem exigir abrir outro documento para decidir.

| Ordem | Decisão | Recomendação | O que libera | Por que nesta posição |
|---:|---|---|---|---|
| **1** | **`D-06`** — frente depois de D-05 | **A** D-01/`wyd-db` | **108 atos**, **64 células** e **40 issues**; o DDL deixa de ser proposta para `portal`/`admin`/`server` | É a única opção que fecha itens já mapeados sem terceiro; B, C e D fecham **0 atos/issues** no curto prazo, então as demais decisões só fazem sentido depois desta. |
| **2** | **`Q-SEP-1`** — nomes das migrations | **A′** renomear os 28 para `_`, **decidida e aplicada em 2026-11-25** | os nomes parseiam; ainda faltam seis versões para a contiguidade | nada pendente: nenhum ledger fora do teste foi observado |
| **3** | **`CAP-37` pelo `PgAdapter`** — lock e espera real no runner | **implementada em 2026-11-25:** `runner_pg` com fixture contígua, porta em `127.0.0.1` e `wyd_migrator` de teste | `CAP-37` fechada (7/7 em PG17, 2026-11-27) | a série materializada segue bloqueada por seis versões ausentes; a fixture prova o runner, não os checksums reais |

**Leitura:** `D-06 = A`, `Q-SERIE-1 = B`, `Q-SEP-1 = A′` e `Q-ALVO-1`–`03` estão decididas e aplicadas. Não
há pergunta aberta na série; o que falta é a contiguidade das seis versões e `CAP-39`.

## 1. O critério, declarado antes do número

O dono nomeou três perguntas: **quantos itens bloqueantes e lacunas a frente fecha**, **quantos
planejamentos de outras frentes ela desbloqueia** e **por unidade de trabalho**. Há uma quarta coluna que
o critério exige quando existe terceiro na cadeia: **o que está disponível hoje**. Fechar sete lacunas que
dependem de captura externa vale **zero** enquanto a captura não chega — contar a intenção como fechamento
seria inflar o ranking.

## 2. O que existia em 2026-11-24 (histórico) e o que existe em 2026-11-29

| Medida | Número | Fonte |
|---|---:|---|
| páginas de `tests/` escritas | **13 de 13** `aceito` (2026-11-29) | `find tests -name '*.md'` + `grep -l` de `**Estado:** aceito` |
| capacidades na matriz `CAP-nn` | **39** | `specs/regras/capacidades.md` §7 |
| capacidades com página e alvo escritos | **39** | coluna "Onde é provada" da matriz |
| capacidades cobertas por teste executado | **20 de 39** (2026-11-27; dono: `capacidades.md` §7) | `specs/regras/capacidades.md` §7; `sistema_pg` (13) + `runner_pg` (1) em 2026-11-25 |
| capacidades sem requisito numerado (só verificação) | **0** | idem §7 |
| capacidade sem ambiente hoje | **1** (`CAP-08`, declarada não executável na `0.1.0` em 2026-11-24) | `specs/alvos/contrato-catalogo.md` §3 |
| linhas da matriz de rastreabilidade com página que **nomeia** o requisito | **31 de 40** (29 em `sistema-pg`, 1 em `sistema-sessoes`, 1 em `sistema-stack-caps`); **9** sem página e **4** sem `CAP-nn` na coluna `Teste` (`RF-DB-003`, `006`, `014` e `RNF-DB-001`); **3** células são `—` por regra | `docs/specs/rastreabilidade.md` §1, §1.1 e §3.4 |
| páginas de `tests/` assinadas pelo dono | **13 de 13** `aceito` (2026-11-29); **0** `proposto` | `wyd-db/revisao-de-q-blk-21.md` §5 |
| páginas de `migrations/` `aceito` | **29** (28 migrations + `0020-seed-world`), 2026-11-29 | `grep -l '^\*\*Estado:\*\* aceito' planejamento-0.1.0/wyd-db/migrations/*.md`; `pendencias` §6.6.31 |
| atos de aceite pendentes no `wyd-db` | **108** (102 `docs/` + **0** `src/` + **6** `migrations/` + **0** `tests/`) | `lacunas.md` §6.6.22.1, §6.6.27 e §6.6.31 |

## 3. As quatro frentes, com número e fonte

**As três perguntas do critério, uma coluna cada.** "Bloqueios" = item que hoje impede outro de andar;
"lacunas" = célula, ato ou página que sai de pendente para fechado; "planejamentos" = trabalho de outra
frente que deixa de esperar. Cada número cita a fonte; nenhum é estimado.

| Frente | Bloqueios destravados | Lacunas fechadas | Planejamentos liberados | Disponível hoje | Custo | Fonte |
|---|---|---|---|---|---|---|
| **A — Finalizar o `wyd-db`** | **12** capacidades sem execução (**27 de 39** cobertas) + **35** `WYDDB` abertas (5 fechadas: #82, #83, #84, #86 e #111), todas vinculadas + **0** `Q-BLK` abertas | **24** células `Teste` (40 `Issue` vinculadas) e **108** atos (102 `docs/`); **0** lacuna aberta no sistema | o DDL deixa de ser proposta para `portal`/`admin`/`server` (contrato C4); as **40** `WYDDB` viram trabalho autorizado (5 já fechadas); **12** planos de B passam a citar tabela aceita | **sim** — os 108 atos não esperam terceiro | 27 aceites (feitos) + runner + cenários + 40 issues + 108 atos | `rastreabilidade.md` §1; `capacidades.md` §7; `sistema-pg.md` §1.1; `pendencias` §1 e §6.6.31 |
| **B — Expandir os outros sistemas** | **0** do piloto; **48** `RF` a numerar (`admin` 15 + `portal` 33) e **10** dos 12 sistemas sem `RF` | **0** do piloto — as **7** lacunas do projeto são de captura, não de redação | **12** planos, **1** plano diretor (`wyd-ops`) e **51** páginas publicadas de base | **parcial**: 10 sistemas andam sem terceiro; `protocol` e `client` não | 51 páginas + 10 sistemas + 1 plano diretor | §3 desta página; `grep -rhoE 'RF-[A-Z]+-[0-9]{3}'` por sistema; `lacunas.md` de cada sistema |
| **C — Fechar a rastreabilidade** (as **4** linhas sem `CAP-nn` e as **9** sem página) | **3** células `Teste` (`RF-DB-003`, `006` e `014`, as três com página e sem `CAP-nn`); `RNF-DB-001` depende da verificação de cobertura, não de cenário | **3 de 24** células; **0 das 9** linhas sem página (**2** são de `wyd-server`, **1** é verificação de CI e **6** são verificação de série) e **3** células `—` são regra | **0** — nenhum outro sistema depende de `CAP-nn` do banco | **sim** — cenários; as páginas de `tests/` ficam fora do teto de 144 | 3 `CAP` + cenários + 1 verificação de cobertura | `rastreabilidade.md` §1 e §3.4; `capacidades.md` §7.1; `tests/index.md` |
| **D — Definir regras e padrões pendentes** | **1** página (`migrations/serie-e-regras.md`, pré-requisito do ledger do runner) + **1** harness (`tests/common/`) para os **3** alvos sem arquivo | **1** página; `planos/metricas.md` fecha (escrita em 2026-11-29; o volume depende de `M20`) e os **3** `RNF` seguem sem limiar por decisão (`Q-BLK-24` = A), então **0** limiar novo | **0** fora do `wyd-db`; dentro, é a etapa 0 do runner de A | **sim** — 1 página + 1 harness | 1 página + `tests/common/` | `pendencias` §1 (seções de `migrations/` e `metricas`); `tests/index.md`; §6.6.29 (`M20`) |

**O que o quadro diz:** A é a única frente que fecha mais de uma dezena de itens por ato e não espera
terceiro. **C** parece a mais barata, mas fecha **3 de 24** células e **0** das **9** páginas — as 9 não são
fecháveis por cenário: 2 são de outro sistema, 1 é verificação e 6 são verificação de série. **D** não é frente paralela:
1 página e 1 harness, ambos dentro do caminho de A; sozinha, não move capacidade nem libera outro sistema.

## 3.1 O que trava: decisão, terceiro/dado ou só execução

A separação muda o ranking: um item parado por falta de decisão anda com uma resposta; um item parado por
terceiro só anda quando o terceiro entrega; o resto é execução.

| Frente | Abertos (medido) | Travado por **decisão** | Travado por **terceiro/dado** | **Só execução** |
|---|---:|---:|---:|---:|
| **A — `wyd-db`** | **136** atos + **6** seeds + **1** capacidade + **0** `Q-BLK` | **0** — as 2 `Q-BLK` (`20`, `22`) foram respondidas em 2026-11-24 | **7**: **6** seeds (`0016`, `0017`, `0018`, `0020`, `0023`, `0027`) e `CAP-08` (catálogo ausente) | **141** (141 `docs/`) |
| **B — outros sistemas** | **12** planos, **51** páginas de base, **48** `RF` numerados | **0** | **0** — planejar não depende de ninguém | **51** páginas de base + **10** sistemas a numerar + **1** plano diretor (`wyd-ops`) |
| **C — rastreabilidade** | **3** células `Teste` + **1** verificação de cobertura | **0** | **0** — nada externo depende de `CAP-nn` do banco | **cenários + 1 verificação |
| **D — regras e padrões** | **1** página + **1** harness | **0** | **0** — é etapa 0 de A | **2** itens |

Fontes: `pendencias` §6.6.22.1 (108 atos), §6.6.31 (as 2 `Q-BLK`), §6.6.23 e §6.6.28, §6.5.1 (`Q-FOCO-1` = D);
`migrations-checklist.md` §2 (34 linhas: 28 `concluída` + 6 `bloqueada`); `specs/regras/capacidades.md` §3 e §7;
`lacunas.md` §1 de `wyd-protocol`, `wyd-client`, `wyd-net` e `wyd-bots`; `grep -rhoE 'RF-[A-Z]+-[0-9]{3}'`
por sistema.

**O que a tabela diz:** os **108** atos do `wyd-db` não esperam terceiro — esperam revisão e aceite; o que
falta é a revisão das **137** páginas de `docs/`, porque as 27 de `migrations/` e as **2** `Q-BLK` foram
fechadas em 2026-11-24. B tem trabalho, mas não fecha item do
piloto; C tem 3 células executáveis e 7 itens (6 seeds + `CAP-08`) intocáveis; D é pré-requisito de A, não
alternativa.

## 3.2 A cadeia: o que libera o quê

| Passo | Libera | Não libera |
|---|---|---|
| **A, leva 1** — aceitar as 12 de `tests/` | a leva de `migrations/` (27 atos) e as **28** `.sql` de DDL | capacidade coberta pela leva de aceite (só a execução cobre) e código (esperava `Q-BLK-18`, respondida em A) |
| **A, leva 2** — aceitar as 37 de `src/` | o código do crate sob o invariante §5.1: as páginas que descrevem `dsn` e os módulos já estão `aceito` | implementação, teste executado e capacidade coberta |
| **A, leva `migrations/`** — **27 páginas aceitas em 2026-11-24** | as **40** issues como trabalho autorizado e o DDL que `portal` e `admin` já citam; o runner pode nascer sob página assinada; a matriz e o alvo daquele dia estão registrados em `lacunas.md` §6.6.30 (cobertura) e `tests/index.md` §2 (alvos) | as **6** seeds, que esperam curadoria de dado |
| **A, etapa 0 (regras)** | `migrations/serie-e-regras.md` e o `tests/common/` que os **3** alvos sem arquivo usam | capacidade: o runner ainda não existia naquele passo, então a página sozinha não mudava a matriz |
| **B, planejar** | requisitos numerados nos **10** sistemas que não têm `RF`; o plano diretor de `wyd-ops` | nada do `wyd-db`; e a **implementação** de `portal`/`admin` espera o DDL aceito de A |
| **C, rastreabilidade** | **3** células `Teste` (`RF-DB-003`, `006`, `014`); `RNF-DB-001` espera a verificação de cobertura | nada do `wyd-db`: as **9** linhas sem página não viram página (2 de outro sistema, 1 verificação de CI, 6 verificação de série) |
| **Captura (`A1`)** | as **2** lacunas de `protocol`, a de `net`, a de `bots` e o código de `protocol`/`server` | nada do `wyd-db`: página de teste não depende de captura |

**A dependência que decide o ranking:** A é a única ponta que não espera terceiro — as duas respostas
(`Q-BLK-20` e `22`) foram dadas pelo dono em 2026-11-24 e não travavam os atos 1–4. B depende do DDL aceito de A para implementar;
a captura depende de `A1`; C não depende de nenhum dos dois. A ordem não é “A é maior”: é “A é a única que anda
hoje”.

## 4. O ranking

| Pos. | Frente | Itens fechados | Desbloqueio | Ganho por ato | Por que nesta posição |
|---:|---|---:|---|---:|---|
| **1** | **A — Finalizar o `wyd-db`** | **24** células `teste` (40 `issue` vinculadas) + **108** atos | série, `metricas`, crate, 40 issues | **1** aceite por ato; **1 de 5** alvos já executado | é a única frente cujos fechamentos estão **disponíveis hoje**, e a única que libera artefato executável (teste e migration são código, e código espera página `aceita`) |
| **2** | **B — Expandir os outros sistemas** | **0** do piloto; **48** `RF` e **12** planos | 48 `RF`, 12 planos, 1 plano diretor | ~0 por ato do piloto (51 páginas de base) | não fecha bloqueio nenhum e não é pré-requisito de nada do piloto; anda em paralelo, não antes |
| **3** | **C — Fechar a rastreabilidade** | **3 de 24** células | 0 outra frente | 1 célula por `CAP` + cenário | fecha pouco e não toca as **9** linhas sem página; o resto depende de verificação ou de outro dono |
| **4** | **D — Definir regras e padrões** | **1** página + **1** harness | 0 outra frente | 1 página + harness | é etapa 0 de A: executada sozinha, deixa A parado no mesmo lugar |

**A composição do item 1, sem dupla contagem:** **24** = **24** células `teste` (as que seguem em `P`) +
**0** células `issue`; o censo tem dono em `rastreabilidade.md` §1. As **37** células `teste` da matriz não
entram inteiras porque **13** já estão em `V` — executadas em 2026-11-24 —, e `V` não é pendência. As **40**
issues do roadmap estão vinculadas (#82–#121): a alocação delas se registra na
célula `issue` de cada linha (`rastreabilidade.md` §3.3). Os **142**
atos de aceite são contados em `lacunas.md` §6.6.22.1 e não entram nas células.

**A leitura em uma frase:** A ganha por ser o único caminho que converte trabalho em artefato verificável
hoje; C fecha 3 células e para; B abre planejamento alheio sem fechar nada do piloto; D é etapa de A.

## 4.1 O que cada frente não escolhida ganha em seguida

- **B ganha com A:** o DDL deixa de ser proposta e os contratos de `portal`/`admin` passam a citar tabela
  aceita; e B pode numerar os **48** `RF` e os **10** sistemas sem `RF` **em paralelo**, sem competir por atenção.
- **C ganha com A:** **3** células de `Teste` (as três com página e sem `CAP-nn`) podem ser escritas a
  qualquer momento; A não as fecha, mas também não as bloqueia.
- **D ganha com A:** o ato 2 de A (`serie-e-regras`) já foi concluído; restam o `tests/common/` dos **4** alvos e a integração do codec depois dos contratos.
- **B, C e D ganham com o tempo:** cada ato de A fecha de **1** a **27** itens sem depender de ninguém, o que
  compra o intervalo em que `A1` e a curadoria dos seeds podem chegar.

## 5. A trajetória recomendada

**Leva 1 — aceitar as 12 páginas de `tests/` — concluída em 2026-11-24 (`Q-BLK-21` = A).** O que ficou:

1. as **12** páginas estão `**Estado:** aceito (2026-11-24)`, com os **11** itens de §10 conferidos — a
   conferência está em `pendencias` §6.6.25 e as **5** correções de redação, em
   `revisao-de-q-blk-21.md` §4;
2. a matriz continuava em **zero** capacidades cobertas naquele momento — aceitar página não cobre
   capacidade; hoje são **27 de 39** (`capacidades.md` §7);
3. `docs/specs/rastreabilidade.md` tinha as **40** linhas com `P`: **31** com página que nomeia o
   requisito e **9** sem página (§3.4 da matriz); depois da leva `migrations/`, **13** das **37** células
   `Teste` estão em `V` e **24** seguem em `P` (§1 da matriz);
4. **nenhum** arquivo `.rs` nasceu;
5. o aceite **não** cobre o `wyd-db`: os **cenários foram escritos em 2026-11-24 com `Q-BLK-23` = A
   (`pendencias` §6.6.29), e restam **4** linhas sem `CAP-nn` na coluna `Teste` (`RF-DB-003`, `006`, `014` e
   `RNF-DB-001`) — a matriz está em **20 de 39** cobertas (2026-11-27).

**Leva `migrations/` — executada em 2026-11-24.** Os **28** arquivos de `migrations/` aplicaram do zero
num `postgres:17` vazio, como `wyd_migrator`, em ordem e sem erro; `crates/wyd-db/tests/sistema/sistema_pg.rs`
rodou **cenários verdes contra essa base (`CAP-24`–`CAP-36`) e a matriz passou a **13 de 39**. As **27**
páginas de `migrations/` seguiam `proposto` naquele momento; foram aceitas em 2026-11-24 (`pendencias`
§6.6.31), porque a série já nascida não substitui o aceite (`§6.6.30`).

**A sequência dentro de A — cada ato com o critério que o fecha:**

| Ato | O que produz | Critério observável de conclusão | Custo |
|---|---|---|---|
| **1. Aceite das 27 páginas de `migrations/`** — **feito em 2026-11-24** (D-03 = A, `Q-FOCO-4`) | 27 páginas `aceito`; pasta **28 de 28**; 168 → 141 atos | `grep -rl '^\*\*Estado:\*\* aceito' planejamento-0.1.0/wyd-db/migrations/*.md \| wc -l` = **28** e `EXIT_GATE=0` — conferido | 27 aceites |
| **2. `migrations/serie-e-regras.md`** | a regra da série: ordem, ledger `schema_migrations`, idempotência e drift | página com cabeçalho de 5 linhas, verificação verde, e o contrato do ledger nomeado igual em `src/migrate/spec.md` | 1 página |
| **3. Runner `src/migrate` + `MigrateConfig`** | aplicar, reaplicar e detectar drift com ledger e advisory lock | `cargo test -p wyd-db --test contrato` verde; reaplicar na base migrada = **0** objeto novo; drift com código de saída ≠ 0 | código + 1 alvo |
| **4. `CAP-39`** (`CAP-37` fechada; `CAP-38` medido) | boot medido | o alvo próprio roda e a cobertura vai a **27 de 39** | cenário |
| **5. 40 issues e 138 atos** | issues autorizadas e o resto do aceite | `CAP-08` já declarada **não executável** em 2026-11-24; **40** issues existentes vinculadas às linhas e **139** páginas a aceitar | 40 issues + 137 atos |

**O ato 1 foi concluído em 2026-11-24 (D-03 = A):** as 27 páginas estão `aceito` e o runner pode nascer
sob página assinada. **Os atos 2 e 3 também estão concluídos em 2026-11-25** — a nota `migrations/serie-e-regras.md`
está `aceito` e o runner passou testes de lib/fakes; a verificação PG17 ainda não rodou. O próximo é o
**ato 4** (`CAP-39`), com `CAP-37` já fechada e `CAP-38` medido; a contiguidade só condiciona a parte de série real; o
**ato 5** depende dos atos 1 e 4.

**O que fica postergado, e por quê:** **B** (48 `RF` + 12 planos) espera A porque a implementação de
`portal`/`admin` cita o DDL que A aceita; **C** (3 células) espera A porque o ganho é 3 de 24 e não move
nenhuma outra frente; **D** não é postergado — o ato 2 de A já foi concluído e restam os contratos/testes de D; as **6** seeds e a captura `A1` esperam
terceiro/dado e não entram na fila.

## 6. O que não entra agora

- **Código novo**: nada além da série `migrations/` (**28** `.sql` aplicados em 2026-11-24) e do alvo
  `sistema_pg` (**cenários); runner, pool, porta C4 e boot não entram nesta leva.
- **GitHub**: nenhuma issue, label, board, commit ou push — escrita exige pedido explícito.
- **Outros sistemas**: nenhuma página nova em `wyd-protocol`, `wyd-net`, `wyd-core`, `wyd-server`,
  `wyd-sim`, `wyd-admin`, `wyd-portal`, `wyd-launcher`, `wyd-client`, `wyd-bots`.
- **Lacunas de captura**: ficam como estão até a medição do cliente 7662 chegar.
- **Seeds**: os **6** bloqueados continuam bloqueados por dado, não por decisão.
- **Páginas novas no `wyd-db`**: o teto de **144** está fechado (143 escritas + `metricas`); esta leva não
  abre exceção.
- **Promoção de qualquer outra página a `aceito`**: o aceite desta leva não autoriza as demais.
- **A origem dos “59”** de `lacunas.md` §6.6.16 continua **não localizada** após a
  varredura ampliada de 2026-11-24 (árvore viva, `referência do jogo`, `.build/`, não-`.md`, histórico): fica
  registrada nesse estado, não bloqueia frente nenhuma e a busca não se reabre.

## 7. As decisões do dono

O dossiê de cada pergunta já respondida está em `planejamento-0.1.0/wyd-db/lacunas.md`
§6.6.22.5 (`Q-BLK-17`), §6.6.23 (`Q-BLK-21`), §6.6.26 (`Q-BLK-24`), §6.6.28 (`Q-BLK-19`), §6.6.29
(`Q-BLK-23`) e §6.6.31 (`Q-BLK-20`, `Q-BLK-22`, D-01 e D-03). **D-05 foi aprovada em A em
2026-11-25**; o dossiê está em `../dossie-d-05.md` e o plano de migração, em
`../plano-migracao-d-05.md`. **D-06 foi decidida em A em 2026-11-25** (a frente é o `wyd-db`) e está
detalhada em §0.1. **`Q-SERIE-1` = B está implementada e provada como SQL** em PG17; a
**`Q-SEP-1` = A′ foi aplicada** (28 nomes com `_`, todos parseáveis), com o registro em
`../../wyd-db/migrations/serie-e-regras.md` §9.1. D-04 foi aprovada em A em 2026-11-25 e a auditoria está em
`../auditoria-de-organizacao.md`; D-02 foi aprovada em B e o dossiê dela é §0.1; o resumo com opções,
recomendação e consequência está em §10.

**Notas correspondentes:** `D-06` é detalhada em §0.1; `Q-SERIE-1` em
`../../wyd-db/migrations/serie-e-regras.md` §9; `Q-SEP-1` na mesma nota, §9.1. As perguntas de sistema estão na pauta em `checklist-aceite-donos.md` e nos `lacunas.md` dos sistemas e
não são duplicadas aqui; esta tabela
cobre as decisões de foco, execução e contrato que o quadro precisa resolver.

| Pergunta | Opções | Recomendação | Consequência de cada opção |
|---|---|---|---|
| **`D-01`** (aprovada em A em 2026-11-24) — frente do projeto | **A** finalizar o `wyd-db`; **B** expandir os outros sistemas; **C** fechar a rastreabilidade | **A (aprovada)** | **A:** foco em A, com os atos de §0.2; **B/C:** adiariam as **64** células e os **141** atos na medição de então |
| **`D-02`** (aprovada em B em 2026-11-24) — verificação de código: cobertura e segurança | **A** 85% bloqueante já; **B** 85% na verificação do sistema e segurança já; **C** tudo informativo até a 0.1.0 | **B (aprovada)** | **B:** cobertura informativa no `ci.yml` até a verificação do sistema fechar e `cargo audit`/`deny` bloqueantes; **A:** PR reprova por linha sem provar capacidade; **C:** vulnerabilidade e regressão entram sem barreira |
| **`D-03`** (aprovada em A em 2026-11-24) — aceite das 27 e as 2 `Q-BLK` | **A** aceitar agora, com `Q-BLK-20` = A e `Q-BLK-22` = A; **B** esperar o runner; **C** manter `proposto` | **A (aprovada)** | **A:** 168 → 141 atos e runner liberado; **B/C:** leva aberta e runner sob página não assinada |
| **`Q-FOCO-2`** (decidida em A em 2026-11-24) — confirmar `A` como foco e o tamanho da 1ª leva | **A** leva 1 = 12 aceites e parada para verificar; **B** emendar `migrations/` na mesma sessão; **C** trocar o foco para C (captura `A1`) | **A (decidida)** | **A:** 12 atos verificáveis e verificação verde antes de escalar. **B:** as duas levas (12 + 27 atos) sem ponto de verificação intermediário. **C:** o foco passa a depender de terceiro, e o `wyd-db` fica parado com **0** bloqueio |
| **`Q-BLK-23`** (decidida em A em 2026-11-24) — as **16** linhas sem cenário entram na `0.1.0`? | **A** escrever os cenários (uma `CAP-nn` cada) antes de `migrations/`; **B** adiar para depois; **C** declarar fora da `0.1.0` | **A (decidida)** | **A:** os **cenários foram escritos (`CAP-24`–`CAP-39`, `pendencias` §6.6.29) e as **16** linhas que estavam sem `CAP-nn` ganharam cenário. **B:** **13** `CHECK`/FK/índices teriam entrado sem cenário que os recuse. **C:** exigiria rebaixar **16** linhas das páginas donas — decisão de outro dono, recusada |
| **`D-04`** (aprovada em A em 2026-11-25) — organização definida nos sistemas sem código | **A** planejamento completo verificável; **B** só com crate/build/teste; **C** abertura atual basta | **A (aprovada)** | **A:** na medição de 2026-11-24, 2 de 13 organizados (`wyd-db`, `wyd-admin`) e 11 com lacuna nomeada; a segunda passada de 2026-11-25 fechou 13 de 13. **B:** 12 esperavam crate; **C:** 10 sem `RF` e 1 sem plano ficariam escondidos |
| **`D-05`** (aprovada em A em 2026-11-25) — workspace Cargo, toolchain e versões | **A** workspace único + toolchain + Makefile + digests; **B** crates independentes; **C** híbrido | **A (aprovada)** | **A:** 1 lock/1 toolchain, segundo crate destravado; **B:** 1 lock hoje e até 9 se todos os crates nascerem; **C:** local ≠ CI em parte; destrava o segundo crate, não D-01 nem a verificação de documentos |
| **`D-06`** (decidida em A em 2026-11-25) — frente depois de D-05 | **A** D-01/`wyd-db`; **B** executar D-05; **C** `wyd-portal`; **D** `wyd-protocol` | **A (decidida)** | **A:** 137 atos/64 células/40 issues; **B:** 9 crates/6 manifestos, 0 atos; **C:** 33 `RF`/10 `RNF`, 0 atos; **D:** 5/131 páginas, 0 atos |
| **`Q-SERIE-1`** (decidida em B em 2026-11-25, implementada e provada) — política dos 28 arquivos sem `down` | **A** forward-only com marcador explícito; **B** escrever os 28 `down` reais; **C** baseline dos 28 | **B (decidida)** | **B:** os 28 `down` foram escritos e o ciclo `up → down → up` passou em PG17 por `psql`; mantém `ADR-DB-0002`. **A/C:** deixam de ser necessárias; a prova de lock/ledger pelo `PgAdapter` (`CAP-37`) continua independente desta escolha |
| **`Q-SEP-1`** (decidida em A′ e aplicada em 2026-11-25) — separador/slug dos nomes | **A′** renomear os 28 para `_`; **B′** aceitar `-` no `Slug`; **C′** normalizar `-`→`_` no parser | **A′ (decidida)** | **A′:** alinhou ao contrato, manteve `Slug` estrito e os 28 nomes parseiam. **B′/C′:** não foram necessárias; o parser não foi alterado |


**Fora da tabela:** **`Q-BLK-17` = A**, respondida pela execução em 2026-11-24 — a leva de aceite começou
pelas 12 páginas de `tests/`, como a recomendação dizia (`pendencias` §6.6.22.5). **`Q-BLK-18` = A**, também
em 2026-11-24: a página `aceita` libera o código e a issue registra o vínculo depois, o que abriu o aceite
das **37** de `src/` (`pendencias` §6.6.27). **`Q-BLK-19` = A**, na mesma data: seis `RNF-DB-008`–`013`,
um por verificação, repontaram as **11** capacidades e zeraram a dívida da matriz (`pendencias` §6.6.28). E
**`Q-BLK-21` = A**,
executada na mesma data — o dono revisou e assinou as 12 páginas, que estão `aceito (2026-11-24)`
(`wyd-db/revisao-de-q-blk-21.md` §5; `pendencias` §6.6.23). Nenhuma dessas quatro segue aberta; D-04 foi aprovada em A em 2026-11-25 (auditoria em
`../auditoria-de-organizacao.md`) e D-05 foi aprovada em A, com plano em `../plano-migracao-d-05.md`.

## 8. O que esta página não decide

- **Não aceita página**, não promove estado e não assina revisão: a assinatura das 12 de `tests/`
  (`Q-BLK-21` = A) e das 27 de `migrations/` (`Q-FOCO-4` = A) foi ato do dono em 2026-11-24, registrado em
  `wyd-db/revisao-de-q-blk-21.md` §5 e em `pendencias` §6.6.31.
- **Não cria issue, commit, push nem recurso no GitHub.**
- **Não é dona de nenhum número:** cada linha cita a página que mediu; divergência resolve-se na fonte.
- **Não substitui** o plano de fases (`wyd-0.1.0.md` §6), o registro de pendências
  (`lacunas.md` §6.6) nem a medição interna do piloto (`foco-e-sequencia.md`).
- **Não decide as lacunas de captura:** elas pertencem aos sistemas donos e dependem de terceiro.

## 9. Quando esta página envelhece

| Fato | Deixa de valer quando | Onde atualizar |
|---|---|---|
| **12** capacidades sem execução (27 de 39 cobertas, 2026-12-03) | os alvos restantes rodarem, ou `CAP-39` ganhar código | `specs/regras/capacidades.md` §7 e §2–§6 |
| **108** atos de aceite | qualquer página de `docs/` — ou o rascunho `0020` — virar `aceito` | `pendencias` §6.6.31 |
| **28** páginas de `migrations/` `aceito` | uma página deixar de estar `aceito` | §5; `pendencias` §6.6.31 |
| **D-02** = B (cobertura informativa; audit/deny bloqueantes) | uma checagem sair do `ci.yml` ou a política mudar | `docs/devops/index.md` §5; `docs/planos/estrategia-de-testes.md` §6; esta página §0.1 |
| **D-04** = A (organização definida) | a auditoria de 2026-11-25 for revista | `../auditoria-de-organizacao.md`; esta página §0.1 |
| **D-05** = A (workspace Cargo) | o plano de migração for executado ou revisto | `../dossie-d-05.md`; `../plano-migracao-d-05.md`; esta página §0.1 e §10 |
| **D-06** = A (frente depois de D-05) | a frente for revista | esta página §0.1 e §10 |
| **`Q-SERIE-1`** = B implementada (28 `down` provados por `psql`) | um `down` deixar de existir ou o ciclo SQL reprovar | `../../wyd-db/migrations/serie-e-regras.md` §9.2; esta página §0.1 |
| **`Q-SEP-1`** = A′ aplicada (28 nomes com `_`) | um nome voltar a não parsear | `../../wyd-db/migrations/serie-e-regras.md` §9.1; esta página §7 e §10 |
| **6** lacunas abertas + 1 proposta | a captura do 7662 chegar | `lacunas.md` §1 de cada sistema |
| **39** capacidades com requisito | `Q-BLK-19` = A (2026-11-24): dívida de verificação solto zerada; `Q-BLK-23` = A: os cenários | `specs/regras/capacidades.md` §7 |
| **31 de 40** linhas com página | uma `CAP-nn` deixar de nomear uma linha que hoje tem página | `rastreabilidade.md` §2 e §3.4; esta página §2 |

## 10. O que segue aberto (2026-11-25)

| Item | Quantos | Dono |
|---|---:|---|
| **contiguidade da série** — faltam `0016`, `0017`, `0018`, `0020`, `0023`, `0027` | **6** | curadoria de seed (`migrations-checklist.md` §2) |
| **`CAP-39`** — boot, sem código que o execute | **1** | `wyd-db`; alvo próprio |
| lacunas abertas | **6** + **1** proposta | `protocol` 2, `client` 2 + 1, `net` 1, `bots` 1 |
| seeds bloqueadas | **6** | curadoria de dados (`migrations-checklist.md` §2) |
| capacidade sem ambiente | **1** (`CAP-08`), declarada não executável na `0.1.0` | dicionário de dados ausente (`Q-BLK-20` = A) |
| linhas de requisito sem `CAP-nn` na coluna `Teste` | **4** (`RF-DB-003`, `006`, `014` e `RNF-DB-001`) | `rastreabilidade.md` §1 |
| origem dos “59” | **1** pendência declarada **não localizável** | `pendencias` §6.6.16 |

**D-02 = B aprovada e passo 8a executado em 2026-11-24:** 85% bloqueante na verificação do sistema, cobertura
informativa no `ci.yml` e `cargo audit`/`deny` bloqueantes; a alteração está em `docs/devops/index.md` §5
(dossiê §0.1).

**D-04 = A aprovada em 2026-11-25 e auditada:** **2 de 13** sistemas organizados (`wyd-db` e
`wyd-admin`); os **11** restantes têm a lacuna nomeada em `../auditoria-de-organizacao.md`. A aprovação
fecha a pergunta de critério, não a de prioridade.

**D-05 = A aprovada em 2026-11-25:** workspace Cargo único na raiz, `rust-toolchain.toml`, `Makefile`,
um `Cargo.lock`, ações por SHA e imagens por digest. A execução está em
`../plano-migracao-d-05.md` e **ainda não foi executada**; D-05 não fecha lacuna de captura nem muda
D-01.

**Pergunta de decisão aberta — D-06:** qual frente executa primeiro depois de D-05?

| Opção | Frente | Recomendação | O que destrava |
|---|---|---|---|
| **A** | **D-01 / `wyd-db`**: atos 2–3 e `CAP-37` concluídos → ato 4 `CAP-39` → 40 issues + 137 atos | **A (decidida)** | 138 atos, 64 células e 40 issues |
| **B** | Executar a migração D-05 | — | 9 crates e 6 comandos; 0 atos/issues |
| **C** | D-04 / `wyd-portal`: árvore `src/`/`tests/` + plano de teste | — | 33 `RF`/10 `RNF`; 0 atos/issues |
| **D** | `wyd-protocol`: `RF`, árvore, teste e roadmap | — | 5/131 páginas; 2 lacunas de captura |

**A recomendação é A e ela foi decidida em 2026-11-25**; B, C e D fecham 0 atos/issues no curto prazo e
D ainda depende de captura. Os **atos 2–3 já estão feitos**; o **ato 4** não espera mais `Q-SERIE-1` — os
28 `down` existem e o ciclo SQL passou —, mas depende da **`Q-SEP-1`** (nomes) e da **contiguidade**
(seis versões) para a série real rodar no runner; o **ato 6** espera terceiro/dado. As **6 lacunas abertas
+ 1 proposta**, os **6** seeds e a capacidade `CAP-08` continuam como estão; D-05 continua aprovada e não
é reaberta.

**Pergunta de decisão aberta — `Q-SEP-1` revisitada:** `Slug` recusa hífen e 26 dos 28 nomes não
parseiam. **A′** renomear os 28 para separador e slug com `_` (**recomendada**), **B′** aceitar `-` no
`Slug`, **C′** normalizar `-`→`_` no parser. A recomendação **A′** alinha ao contrato e mantém `Slug`
estrito; **B′** preserva os nomes e amplia o alfabeto; **C′** preserva os nomes ao preço de colisão
implícita. Nada foi renomeado nem alterado no parser. A análise completa está em
`../../wyd-db/migrations/serie-e-regras.md` §9.1.
