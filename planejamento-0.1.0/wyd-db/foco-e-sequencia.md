> Pergunta: "quais frentes internas do `wyd-db` estão abertas, quanto cada uma custa e de que terceiro depende — sem substituir o foco do projeto?"
> Público: Dono do projeto, curadoria de conteúdo e equipe do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: `migrations-checklist.md` §1–§4; `plano-migrations.md` §3–§4; `docs/planos/plano-de-dados-e-seeds.md` §2; `docs/planos/plano-de-testes.md` §5; `docs/specs/rastreabilidade.md`; `pendencias-de-fechamento.md` §1 e §6.6.20; `pedido-de-curadoria-dos-seeds.md`; `../wyd-0.1.0.md` §1
> Revisado em: 2026-12-02

**Estado:** proposto (2026-11-24)

**Foco do projeto (2026-11-24): D-01 = A — finalizar o `wyd-db`.** A página canônica é
`../wyd-ops/docs/prioridade-do-projeto.md` §0.1; esta página mede as frentes internas do `wyd-db` e
mantém as perguntas de seed. Ela **não** publica um segundo ranking do projeto: onde divergir, vale a
página canônica.

**Atualização de 2026-11-25:** o ato 2 (`migrations/serie-e-regras.md`) tem os 28 `down` escritos e
provados por ciclo PG17 via `psql`; o ato 3 (runner em lib/fakes, testes) está concluído. `Q-SERIE-1`
foi implementada e `Q-SEP-1` = A′ renomeou os 28 arquivos para `_`; a série real segue bloqueada só pelas
seis versões ausentes. O ato 4 ficou reduzido a `CAP-38` e `CAP-39` e hoje só resta `CAP-39`: **`CAP-37` foi fechada por
`runner_pg`** (7/7 em PG17, 2026-11-27) e **`CAP-38` mediu em 2026-12-02** (p95 registrado em
`specs/alvos/sistema-pg.md` §2). Ver `migrations/serie-e-regras.md` §7–§10.

**Atualização de 2026-11-29 (medida):** o `Cargo.toml` declara **6** alvos `[[test]]`; a matriz tem **7**
alvos, dos quais **4 têm arquivo e rodam** (`sistema_pg`, `reversibilidade_pg`, `runner_pg`,
`contrato_migrations`). Os outros 3 da matriz (`contrato_catalogo`, `sistema_sessoes`,
`sistema_stack_caps`) não têm arquivo; os 2 alvos de API do `Cargo.toml` (`contrato_api_migrate`,
`contrato_api_provision`) não são alvos da matriz. A matriz estava abaixo do número de hoje
(`specs/regras/capacidades.md` §7) nessa medição; a atualização de 2026-12-02 abaixo traz o número atual. `CAP-01` segue vermelho, porque faltam seis arquivos na série. As
seções abaixo mantêm a medição de 2026-11-24/25 como registro; onde ela citar cobertura, vale o dono
(`specs/regras/capacidades.md` §7).

**Atualização de 2026-12-02 (medida):** o `Cargo.toml` declara **9** alvos `[[test]]`; a matriz tem **7**
alvos, dos quais **6 têm arquivo e rodam** — `sistema_sessoes` e `sistema_stack_caps` entraram com
`WYDDB-031`/`WYDDB-032`, verdes no PG 17 local (4/4 e 6/6). Só `contrato_catalogo` segue sem arquivo. A
matriz está **27 de 39** (`specs/regras/capacidades.md` §7); `CAP-01` passou em 2026-12-03, quando a
série viva fechou em 35 arquivos (hoje são **38**).

**Atualização de 2026-12-01 (decisão):** a `Q-SEED-5` foi decidida em **A — blocos contíguos,
ordem da série e aplicação real só no fim**. A decisão está em §5; ela não escreve seed, não muda o
estado `bloqueada` dos seis arquivos e não altera o DDL. A primeira aplicação da série real continua
condicionada aos seis arquivos e à série 34/34; o runner não aceita buraco (`crates/wyd-db/src/migrate/migration/set.rs`).

Este documento mede as frentes do `wyd-db` e preserva as perguntas de seed: enumera as frentes abertas
com o número que cada uma tem no arquivo dono e registra o custo/dependência de cada uma. Ele não é
proposta de página nova nem seed: é medição e insumo. **A decisão de foco e a ordem do projeto são da
página canônica §0.1.** O ranking de §6.6.20 de `pendencias-de-fechamento.md` continua sendo o registro
do lote G; aqui ele é apenas citado. Onde houver divergência, vale a página canônica.

## 1. As frentes abertas hoje, medidas

Nenhum número abaixo foi estimado: todos saem de uma tabela de somas ou de uma contagem de arquivo, com a
seção onde vivem.

| # | Frente | Número | Fonte |
|---:|---|---|---|
| **F1** | **Curadoria e medição do 7662** | **0** datasets parados: os seis seeds foram escritos em 2026-12-03 e aplicam na série (36 de 36 no ledger); **0** linhas `bloqueada` por dado; **0** por decisão; **0** por dependência; **0** páginas de migration faltando | `migrations-checklist.md` §3 e §4; `plano-de-dados-e-seeds.md` §2; `plano-migrations.md` §3–§4 |
| **F2** | **Issues + suíte de testes** | **40** issues abertas (#82–#121), todas vinculadas; **13 de 13** páginas de `tests/`, todas `aceito` (a 13ª em 2026-11-25); matriz `CAP-nn` com **39** capacidades e **20** cobertas por teste executado (2026-11-27; eram **14** em 2026-11-25); **1** célula pendente na matriz (de `teste`; **36** `teste` já em `V` e outras **3** são `—` por regra); **31 de 40** linhas com página que nomeia o requisito (**9** sem página, **0** sem cenário) | `docs/roadmap/` (40 páginas `WYDDB-nnn`); `docs/planos/riscos.md` `R-5`; `wyd-db-0.1.0.md` §6.17; `rastreabilidade.md` §2; `plano-de-testes.md` §5 |
| **F3** | **Aceite de página** | **109** atos pendentes: **102** em `docs/` e **6** em `migrations/` (**0** em `src/` e `tests/`); **139** páginas `aceito` (**50** em `docs/`, **33** de `migrations/`, **43** de `src/` e **13** de `tests/`); a série de **38** `.sql` já aplica do zero e cenários rodaram; as **33** páginas de `migrations/` foram aceitas em 2026-11-24 (a 31ª em 2026-12-06, a 32ª em 2026-12-08 e a 33ª em 2026-12-10) | contagem de `**Estado:**`; `wyd-db-0.1.0.md` §10 (11 itens por página); `proposta-decisoes-m33.md` §2; `pendencias-de-fechamento.md` §6.6.31 |
| **F4** | **Requisito das 109 tabelas** | **16 de 109** tabelas com `RF`/`RN`; o critério de §11.1 exige cobertura de todas | `rastreabilidade.md` §3.2; `wyd-db-0.1.0.md` §11.1 |
| **F5** | **Expansão para outros sistemas** | **12** sistemas fora do `wyd-db`; **6** lacunas abertas + **1** proposta, todas de captura (protocol 2, client 2+1, net 1, bots 1); `wyd-protocol` com **5 de 131** páginas | `../wyd-0.1.0.md` §1.1; `AGENTS.md` §6 |
| **F6** | **Perguntas ao dono** | **0** `Q-BLK` abertas (`17` a `24` respondidas em A em 2026-11-24; `20` e `22` na mesma data) + **0** de foco (`Q-FOCO-3` e `Q-FOCO-4` respondidas em A) + **4** de seed (§5 deste documento) = **4**; **0** lacunas abertas no `wyd-db` | `pendencias-de-fechamento.md` §6.6.22.5, §6.6.23, §6.6.24, §6.6.29 e §6.6.31; `../wyd-ops/docs/prioridade-do-projeto.md` §0.1, §7 e §10; `lacunas.md` §1 |

**O que os três zeros de F1 querem dizer:** o bloqueio dos seis não é de desenho nem de decisão — o DDL
fechou em 2026-11-20/21 e os cinco lotes de 2026-11-21 foram aprovados. Sobrou **dado**: nenhuma linha
pode ser escrita antes de o cliente 7662 ser medido (`plano-migrations.md` §4, decisão de 2026-11-23).
O instrumento do pedido já existe (`pedido-de-curadoria-dos-seeds.md`) e não muda esse número.

## 2. Frentes internas do `wyd-db` — medição, não ranking

> **O ranking das frentes do projeto é a página canônica** `../wyd-ops/docs/prioridade-do-projeto.md`
> (D-01 = A, 2026-11-24). A tabela abaixo mede as frentes internas do `wyd-db` sem posição de projeto;
> serve para mostrar o custo e a dependência de F1–F6, não para escolher a frente do projeto. Onde as
> duas divergirem, vale a página canônica.

Critério da missão: itens bloqueantes resolvidos, regras/padrões fixados e planejamentos liberados, **por
unidade de esforço** — e uma coluna que os números de F1 obrigam a ter: **depende de terceiro?**

| Frente | Itens que libera | Quais | Regras fixadas | Depende de terceiro | Custo |
|---|---:|---|---|---|---|
| **F2 — suíte + issues** | **31 de 40** linhas com cenário e **5** alvos prontos | 12 páginas de `tests/` aceitas (**0** atos de aceite restantes na leva 1), a matriz `CAP-nn` (**39** capacidades), as 40 linhas com natureza e onda, 40 vínculos de issue | **3**: fixture/factory, dado de teste, matriz `CAP-nn` | **não** | **0** atos de aceite (feito em 2026-11-24) + 3 sessões (issues) |
| **F1 — curadoria 7662** | **19 itens** + `R-6` | 6 páginas de migration, 6 `.sql`, 6 linhas de checklist, 1 página de fluxo (`carga-de-conteudo`) | 0 | **sim** — cliente 7662 | 6 medições + 12 artefatos |
| **F3 — aceite** | **138 atos** | `docs/` revisado e assinado (**139** páginas), `planos/metricas.md`, 144/144 | 0 (decididas em `Q-M33-1`–`6`) | não | 100–139 h |
| **F4 — requisito das 109** | **1 critério** | cobertura de §11.1; matriz sem lacuna | **1**: política de cobertura | não | 19 a 109 blocos |
| **F5 — outros sistemas** | **0** no `wyd-db` | nada daqui; 12 planos alheios | 0 | **sim** — captura A1 | alto |

**Leitura interna, sem ranking de projeto:** F1 depende do 7662; F2/F3/F4 medem o `wyd-db`; F5 não move
o piloto. O foco do projeto é D-01 = A na página canônica; esta ordem interna não substitui aquela.

## 3. A frente do projeto é A; F2 é a leva de testes/issues

**Feito em 2026-11-24:** as 12 páginas foram aceitas (`Q-BLK-21` = A) e, com `Q-BLK-18` = A, as **37** de
`src/` também — o que deixou **5** alvos prontos para código e, com os **cenários de `Q-BLK-23` = A, a matriz
em **31 das 40** linhas com cenário nomeado. `sistema_pg` nasceu e **cenários rodaram verdes contra a base
migrada; as **19** capacidades restantes seguem sem execução (eram **26** na medição de 2026-11-24). O próximo elo é o código dos outros quatro
alvos, com a página já aceita (invariante §5.1), e a recomendação de foco vigente está em
`../wyd-ops/docs/prioridade-do-projeto.md` §0.1 (D-01).
Os elos 1 e 2 estão entregues desde o lote H: as 12 páginas e a matriz de **39** capacidades existem, com
**13** cobertas; os elos 3 e 4 citam alvo escrito e cenários executados. O elo 5 (issues) é o
passo 5 da ordem canônica, e não o próximo — `Q-BLK-17` foi respondida pela execução (a leva 1 começou por `tests/`)
e `Q-BLK-20` e `22` foram respondidas em A em 2026-11-24, junto com `Q-FOCO-3` e `Q-FOCO-4` — `18`, `19` e `23` foram respondidas em A (o aceite libera o código; os
seis `RNF` de gate zeraram a dívida da matriz; os cenários sem `CAP-nn` foram escritos).

| Elo | O que entrega | Itens liberados | Fonte do limite |
|---|---|---:|---|
| 1 | as **12** páginas de `tests/` (index, fixtures, dados, `resources/README`, 5 alvos, 3 specs) | 12 páginas | `wyd-db-0.1.0.md` §6.17 |
| 2 | `specs/regras/capacidades.md` com a matriz `CAP-nn → alvo → cenário → requisito` | 1 critério de saída (o item 6) | `plano-de-testes.md` §5 |
| 3 | `P` deixa de ser promessa **nas 31 linhas com cenário escrito** | **31** linhas com `Página`; **9** seguem sem página — 2 de `wyd-server`, 1 de gate de CI e 6 de gate de série (`rastreabilidade.md` §3.4) | `rastreabilidade.md` §2 |
| 4 | os **29** DoDs que citam teste passam a ter onde apontar | 29 issues | `docs/roadmap/` (medido no `## DoD`) |
| 5 | as **40** issues em 3 lotes por onda, a partir das ondas 1–2 | 31 vínculos na coluna `issue` + PR ↔ issue | `pendencias-de-fechamento.md` §6.6.20 |

**O que a leva não cobre:** **9** das **40** linhas seguem sem página que prove o requisito — **2** por serem
de `wyd-server` (`RF-DB-015`, `RF-DB-016`), **1** por ser gate de CI (`RNF-DB-001`) e **6** por serem gate de
série (`RNF-DB-008`–`013`, medidos pelo próprio gate) — e nenhuma por falta de cenário
(`rastreabilidade.md` §3.4). Os **cenários que faltavam foram escritos em 2026-11-24 (`Q-BLK-23` = A,
`pendencias-de-fechamento.md` §6.6.29), antes da leva de `migrations/`.

**O que F2 não destrava:** código. A página de teste é planejamento; escrever executor de teste continua
exigindo `aceita` (F3). F2 também não fecha nenhuma lacuna — o `wyd-db` não tem lacuna aberta.

## 4. A trilha paralela: F1 e a cadeia até `content_version`

Quando a medição chegar, F1 anda sem decisão nova e passa na frente das frentes internas do `wyd-db`
pelo custo por item (não é a frente do projeto; D-01 = A):

| Elo | O que entrega | Itens liberados | Fonte |
|---|---|---:|---|
| 1 | **1 entrega por dataset**: `.tsv` + `source.txt` (`path`, `sha256`, `size_bytes`, `row_count`) + `ausentes.tsv` | as **6** linhas `bloqueada` saem de §3 | `pedido-de-curadoria-dos-seeds.md` §4 |
| 2 | a **página** da migration do seed, escrita e revisada | **6** páginas (28 → 34) | `migrations-checklist.md` §4; `plano-migrations.md` §3 |
| 3 | o **`.sql`** escrito à mão e aplicado depois do DDL do domínio | **6** arquivos; série fecha **36 de 36** (medido 2026-12-07) | `plano-migrations.md` §2 e §4 |
| 4 | `content_version` incrementa **uma vez por seed aplicado** | a versão fecha em **7** | `plano-migrations.md` §4 e §7 |
| 5 | a página de fluxo deixa de declarar dependência | **1** página (`docs/specs/fluxos/carga-de-conteudo.md` §"Depende de") e o risco **`R-6`** | `riscos.md` |

O elo 1 é o único que depende de terceiro; os elos 2 a 5 são do `wyd-db` e são **mecânicos** — por isso a
frente não precisa de nova pergunta ao dono além das quatro de §5.

## 5. O que só o dono decide

Quatro perguntas, cada uma com opções curtas, recomendação e consequência. Nenhuma está respondida aqui;
nenhum valor foi preenchido para encurtar a decisão. As da leva de testes/issues (F2) foram respondidas em **A**
em §6.6.20 — `Q-BLK-12` (testes antes das issues), `Q-BLK-13` (as 12 páginas) e `Q-BLK-14` (issues em 3
lotes) — e não se repetem aqui.

### `Q-SEED-1` — as 4 cidades entram em qual dataset?
**Sem arquivo no repositório:** `0020-seed-world.sql` — caminho planejado (ou nome do legado citado como referência); nenhum desses arquivos está versionado hoje.

**Medido.** As **4 cidades** aparecem na lista de contagens a preservar (`plano-migrations.md` §4) sem
arquivo atribuído, e não há seed de economia entre os seis (`plano-de-dados-e-seeds.md` §2).

- **A)** entram em **`0020-seed-world.sql`**, junto de `region` e `guild_zone` — sem arquivo novo, série
  continua **34**. **Recomendada:** é o dataset de conteúdo do mundo e a ordem já satisfaz a FK de
  `game.city` (`0011`).
- **B)** ganham **arquivo próprio** (`0020` continua mundo) — a série vai a **35** e o teto de §3 muda.
- **C)** ficam **fora da `0.1.0`**, declaradas ausentes no seed de eventos.
- **Consequência:** A fecha a contagem sem tocar na série; B muda `34 → 35` em `plano-migrations.md` §3,
  §4 e no checklist; C deixa `world_event.requires_city` sem origem de dado e vira lacuna declarada.

### `Q-SEED-2` — o que significam `grade` e `requirements` do item?

**Medido.** As duas colunas existem em `content.item_catalog` (`ddl-confirmado.md` §5.18) e a semântica é
`H` no dicionário: "semântica do legado, sem trace no planejamento novo".

- **A)** a curadoria entrega a **lista de valores observados** e o significado de cada faixa; o dicionário
  passa a descrever o que foi medido. **Recomendada:** fecha o `H` com dado, sem tocar no DDL.
- **B)** `grade` vira **domínio fechado** com `CHECK` dos valores medidos — muda o DDL e a página de
  `0014`.
- **C)** as duas ficam como `H`, sem `CHECK` e sem descrição.
- **Consequência:** A fecha a semântica sem mudar schema; B cria decisão de DDL e exige republicar
  `0014`/dicionário; C mantém a dívida e o dicionário segue dizendo que não sabe.

### `Q-SEED-3` — as 3 skills da Kersef entram como quê?

**Medido.** **154** skills = 151 + 3 da Kersef; **63** com linhagem (`plano-migrations.md` §4). O `H` do
dicionário diz: "origem medida, significado não".

- **A)** entram **habilitadas** com a linhagem da Kersef registrada em `skill_lineage`, e a curadoria diz o
  que elas são. **Recomendada:** preserva a contagem declarada e a origem medida; a pergunta é de
  significado, não de inclusão.
- **B)** entram com `enabled = false` até haver regra de uso.
- **C)** saem do seed, e a contagem passa a **151** em `plano-migrations.md` §4, `plano-de-dados-e-seeds` §2
  e no pedido.
- **Consequência:** A mantém 154 e fecha o `H` com nota; B mantém 154 mas esconde o conteúdo do jogo; C
  muda três documentos de contagem e deixa o cliente com skill jogável fora da `0.1.0`.

### `Q-SEED-4` — e se a receita de acessório não existir no 7662?

**Medido.** `content.accessory_refine_rule` tem DDL fechado (`ddl-confirmado.md` §5.23) e o `H` do domínio
registra "origem posterior ao 7662; sem regra oficial".

- **A)** se existir no cliente, entra; se não existir, a tabela fica **vazia na `0.1.0`** e a ausência é
  declarada em `ausentes.tsv`. **Recomendada:** não inventa linha e não reabre o DDL fechado.
- **B)** a tabela **sai** do DDL — muda `109` tabelas em `ddl-confirmado.md` §1, no checklist e no
  dicionário.
- **C)** o seed `0023` **inteiro** é adiado até a receita aparecer.
- **Consequência:** A mantém a série e o schema, com uma tabela vazia justificada; B mexe em contagem de
  tabela e em três documentos; C segura também refino, gemas, SANC e combine, que já têm fonte.

### `Q-SEED-5` — em que ordem os seis seeds são escritos e quando a série real aplica?

**Decidida em 2026-12-01: A — blocos contíguos, ordem da série e aplicação real só no fim.**

**Medido.** Os seis seeds somam **31 `INSERT`** e **18.800 linhas**; **98%** das linhas estão em
`0017`/`0020` (`proposta-decisoes-seeds.md` §2, `V`, 2026-11-27). O DDL das 31 tabelas alvo já existe
e o bloqueio é de dado, não de schema. A série materializada tem **36 de 36** arquivos (os seis seeds
entraram em 2026-12-03), e o
`MigrationSet::build` valida a pasta inteira: qualquer versão ausente devolve `NotContiguous` antes de
qualquer `status` ou `apply` (`crates/wyd-db/src/migrate/migration/set.rs` e
`crates/wyd-db/src/migrate/app/runner.rs`).

**Decisão.**

1. Os seeds são escritos em **três blocos contíguos**: (1) `0016`, `0017`, `0018` e `0020`; (2) `0023`;
   (3) `0027`.
2. A ordem de produção é a da série: `0016 → 0017 → 0018 → 0020 → 0023 → 0027`. `0017` depende da
   taxonomia de `0016`; `0020` depende do catálogo de `0017`; a ordem numérica mantém a contiguidade.
3. **Não há aplicação parcial da série real.** O runner só aplica quando os seis arquivos existirem e a
   série fechar em 36/36. Não se usa fixture reduzida como se fosse a série real nem se muda o runner
   para aceitar alvo/versão nesta rodada.
4. Nenhum seed é escrito, alterado ou preenchido por placeholder nesta decisão. `0017` e `0020` seguem a
   exceção datada `M34`; os outros quatro seguem à mão. As 4 cidades continuam no `0020` (`Q-M34-3`).

| Opção | O que destrava | O que adia | Situação |
|---|---|---|---|
| **A — blocos contíguos** | revisão e aceite por bloco; conteúdo da 0.1.0 preservado; dependências na ordem certa; nenhum dado inventado | a aplicação real da série até o bloco 3; regras e quests ficam para os blocos 2 e 3 | **escolhida** |
| **B — tudo de uma vez** | conteúdo completo em uma leva; série 34/34 ao fim | nenhum feedback real antes do fim; revisão concentrada | recusada |
| **C — adiar para 1.1 e renumerar** | runner de 28 arquivos aplica agora | a 0.1.0 sai sem conteúdo; mudam `CAP-01`, `SCHEMA_VERSION` e o escopo | recusada |
| **D — só os pequenos primeiro** | páginas de `0016`/`0018`/`0023`/`0027` adiantadas | `0017`/`0020` faltando mantêm a série inválida; não há runner real | recusada |

**O que a decisão não faz:** não substitui a medição do 7662, não aceita página, não fecha `M34`, não
muda `migrations-checklist.md` §3 e não altera o estado `bloqueada` dos seis arquivos.

### Plano do bloco 1 — tarefas de curadoria e escrita

> **Histórico desde 2026-12-12 (`B3`).** As tarefas `B1-0016-E` a `B1-0020-E` planejavam escrever
> `0016-seed-taxonomy`, `0017-seed-item-catalog`, `0018-seed-skill-catalog` e `0020-seed-world` como
> migrations. Os seis seeds saíram da série em `B3` e o dado vive em `crates/wyd-db/seeds/conteudo.sql`
> (`V`, 2026-12-14). O texto abaixo fica como registro do plano da data; nenhum desses `.sql` existe.

O bloco 1 vira **oito tarefas**: uma de curadoria/medição (`C`) e uma de escrita (`E`) por seed. Nenhuma
`E` começa antes da `C` correspondente; nenhuma linha é preenchida por dedução. O bloco termina **sem
`apply`**: a série real só aplica no bloco 3 (`Q-SEED-5`). O detalhe do que reconferir, campo por campo,
fica em `pedido-de-curadoria-dos-seeds.md` §3; esta seção não repete coluna nem valor.

**Fonte comum:** cliente **7662 medido** e dataset em
`deprecated/.agents/prompts/análises/wyd-db/database/plan/dados/` (`content-source.json` e
`manifest.json`), conforme `plano-migrations.md` §4. **Dono da medição:** curadoria de conteúdo com o
dono do `wyd-db`. **Dono da escrita:** equipe do `wyd-db`. **Aceite final:** dono do `wyd-db`, com
revisão por par, página a página (`M33`).

#### `0016` — taxonomia

**`B1-0016-C` — curadoria/medição**

- **Fonte:** cliente 7662 medido; `pedido-de-curadoria-dos-seeds.md` §3.1.
- **Contagem:** **55** linhas = 20 sistemas + 6 classes + 13 linhagens + 16 categorias; sem divergência
  declarada (`plano-migrations.md` §4).
- **Dono:** curadoria de conteúdo + dono do `wyd-db`.
- **Aceite:** entrega `0016/taxonomia.tsv`, `source.txt` e `ausentes.tsv` no formato de
  `pedido-de-curadoria-dos-seeds.md` §4; contagem, `sha256`, `row_count` e data conferidos; `slug` único;
  nomes como no cliente; teto de classe declarado (cliente ou default 320); nenhum valor estimado.
- **Skill:** `auditar-planejamento`.

**`B1-0016-E` — página e SQL**

- **Artefatos:** página `migrations/0016-seed-taxonomy.md` e SQL `crates/wyd-db/migrations/0016-seed-taxonomy.sql` — **sem arquivo no repositório em 2026-12-01**; a página será criada e o SQL só depois da medição.
- **Dono:** equipe do `wyd-db`.
- **Aceite:** página escrita e `aceita`; SQL só com o TSV conferido; `up`/`down` no mesmo arquivo;
  `game_system`, `game_class`, `skill_lineage` e `item_kind` preenchidas; `content_source` de `0016`
  registrado pelo `0020` (a tabela nasce no `0019`); `content_version` incrementado uma vez; checklist
  atualizado; nenhum `apply` antes do bloco 3.
- **Depende de:** `B1-0016-C`.
- **Skill:** `escrever-migration`.

#### `0017` — catálogo de item

**`B1-0017-C` — curadoria/medição**

- **Fonte:** cliente 7662 medido; `ItemList.bin`, `resumo.json` e `content-source.json`; pedido §3.2.
- **Contagem:** **3.275** = 3.220 itens + 55 efeitos `EF_*`; **3.216 de 3.220** com slot no cliente e **4**
  itens de catálogo sem linha; divergência nomeada, não ajustada (`plano-migrations.md` §4).
- **Dono:** curadoria de conteúdo + dono do `wyd-db`.
- **Depende de:** `B1-0016-C`.
- **Aceite:** `0017/itens.tsv`, `source.txt` e `ausentes.tsv`; todo `kind_slug` existe nas 16 categorias
  de `0016`; todo efeito citado existe nos 55; `item_index` único em 0–32767; `grade` e `requirements`
  com a lista de valores observados, sem semântica inventada; os casos de loja sem catálogo
  registrados; nenhum valor estimado.
- **Skill:** `auditar-planejamento`.

**`B1-0017-E` — página e SQL**

- **Artefatos:** página `migrations/0017-seed-item-catalog.md` e SQL
  `crates/wyd-db/migrations/0017-seed-item-catalog.sql` — **sem arquivo no repositório em 2026-12-01**;
  a página será criada e o SQL só depois da medição.
- **Dono:** equipe do `wyd-db`.
- **Aceite:** página escrita e `aceita`; produção pela exceção `M34` com script descartável **fora do
  repositório**; TSV, seed e `content_source` versionados; diff contra o seed legado com divergências
  nomeadas; `item_effect` e `item_catalog` preenchidas; `content_source` de `0017` registrado pelo
  `0020`; `content_version` incrementado uma vez; nenhum `apply` antes do bloco 3.
- **Depende de:** `B1-0017-C` e `B1-0016-E`.
- **Skill:** `escrever-migration`.

#### `0018` — catálogo de skill

**`B1-0018-C` — curadoria/medição**

- **Fonte:** cliente 7662 medido; `SkillData.bin`, `resumo.json` e `content-source.json`; pedido §3.3.
- **Contagem:** **154** = 151 skills + 3 Kersef; **63** com linhagem; **124 de 151** registros não vazios
  no cliente; **63 `UPDATE` distintos** contra 69 no cabeçalho legado (`plano-migrations.md` §4).
- **Dono:** curadoria de conteúdo + dono do `wyd-db`.
- **Depende de:** `B1-0016-C`.
- **Aceite:** `0018/skills.tsv`, `source.txt` e `ausentes.tsv`; `skill_index` único e ≤247; classe e
  linhagem só de `0016`; 63 com linhagem e 91 sem, com a diferença explicada; as 3 Kersef com origem
  declarada; valores de combate/custo observados, nunca deduzidos.
- **Skill:** `auditar-planejamento`.

**`B1-0018-E` — página e SQL**

- **Artefatos:** página `migrations/0018-seed-skill-catalog.md` e SQL
  `crates/wyd-db/migrations/0018-seed-skill-catalog.sql` — **sem arquivo no repositório em 2026-12-01**;
  a página será criada e o SQL só depois da medição.
- **Dono:** equipe do `wyd-db`.
- **Aceite:** página escrita e `aceita`; SQL só com o TSV conferido; `up`/`down`; `skill_catalog`
  preenchida; `content_source` de `0018` registrado pelo `0020`; `content_version` incrementado uma vez;
  nenhum `apply` antes do bloco 3.
- **Depende de:** `B1-0018-C` e `B1-0017-E`.
- **Skill:** `escrever-migration`.

#### `0020` — mundo

**`B1-0020-C` — curadoria/medição**

- **Fonte:** cliente 7662 medido; dataset de mundo, `Regions.txt`, `LevelItem.txt` e
  `content-source.json`; pedido §3.4.
- **Contagem:** **15.142** linhas de conteúdo + **12** de `content_source`; a soma declarada é 1.991
  templates + 6.100 NPCs + 6.706 lojas + 161 `level_item` + 52 regiões + 49 itens de chão, com **+83**
  fora da conta (`guard_spawn` 5, `guard_spawn_reward` 27, `mob_merc` 1, `game_setting` 25,
  `game_matrix` 20, `guild_zone` 5). As **4 cidades** entram em `game.city` por `Q-M34-3`.
- **Dono:** curadoria de conteúdo + dono do `wyd-db`.
- **Depende de:** `B1-0017-C`.
- **Aceite:** `0020/mundo.tsv`, `source.txt` e `ausentes.tsv`; contagens fecham ou a diferença é
  explicada; templates, NPCs, lojas, níveis, regiões e itens de chão com chaves resolvidas; conjuntos
  sem contagem declarada com presença/ausência explícita; nomes decodificados conforme regra declarada;
  nenhum valor estimado.
- **Skill:** `auditar-planejamento`.

**`B1-0020-E` — página e SQL**

- **Artefatos:** página `migrations/0020-seed-world.md` e SQL `crates/wyd-db/migrations/0020-seed-world.sql` — **sem arquivo no repositório em 2026-12-01**; a página será criada e o SQL só depois da medição.
- **Dono:** equipe do `wyd-db`.
- **Aceite:** página escrita e `aceita`; produção pela exceção `M34` com script descartável fora do
  repositório; diff contra o seed legado; 12 tabelas de `content`, `game.city` com 4 cidades de `map_id`
  nulo e sem `region_id`, 12 linhas de `content_source`; `content_version` incrementado uma vez; nenhum
  `apply` antes do bloco 3.
- **Depende de:** `B1-0020-C` e `B1-0018-E`; `0019` já está fechado.
- **Skill:** `escrever-migration`.

**Gate do bloco:** a escrita é serial `B1-0016-E → B1-0017-E → B1-0018-E → B1-0020-E`; cada `E`
exige a `C` correspondente e a `E` anterior. A curadoria pode adiantar: `B1-0017-C` e `B1-0018-C`
dependem só de `B1-0016-C`; `B1-0020-C` depende de `B1-0017-C`. Nenhuma tarefa marca
`migrations-checklist.md` §3 como `concluída` antes de a página e o SQL serem aceitos. O bloco não muda
`content_version` final para 7: isso só fecha quando `0023` e `0027` também existirem.

## 6. O que este passo não faz

- **Não escreve página de seed** nem o `.sql` dos seis: a escrita é do lote seguinte, depois da medição.
- **Não afirma valor**: as contagens de `plano-migrations.md` §4 são de 2026-11-08/15 e seguem `H` até a
  reconferência; este documento repete a data, não o valor.
- **Não responde** `Q-SEED-1`–`4` nem `Q-BLK-12`–`16`: recomenda e mostra a consequência de cada opção;
  a `Q-SEED-5` é a exceção decidida em 2026-12-01.
- **Não cria lacuna** nem renumera ID: o bloqueio é o dos seis arquivos em `migrations-checklist.md` §3.
- **Não altera o DDL** nem o teto de 144 páginas: a `Q-SEED-5` é ordem de produção, não execução; nenhum
  seed foi escrito.

## 7. Como saber que este documento envelheceu

| Fato | Quando deixa de valer | Onde atualizar |
|---|---|---|
| 6 seeds com SQL aplicado e página/aceite pendente | a página e o aceite de cada seed fecharem | `migrations-checklist.md` §2; §4 deste arquivo |
| série de 36 aplicada do zero pelo runner, com as seeds provadas por consulta | o recorte mudar (`0037`+) ou um seed sair da série | `runner_pg` (`serie_viva_aplica_do_zero_declara_versao_e_volta_pela_reversao`), `sistema_pg` (`seeds_pg`) |
| 12 de 39 capacidades sem execução (27 cobertas, 2026-12-03) | os alvos restantes rodarem (ou `CAP-39` fechar) | `specs/regras/capacidades.md`; §1 deste arquivo |
| **108** atos de aceite | qualquer página de `docs/` — ou o rascunho `0020` — virar `aceito` | §1 deste arquivo; `proposta-decisoes-m33.md` §2 |
| 16 de 109 tabelas | `Q-BLK-15` = A ou B for executada | `rastreabilidade.md` §3.2 |
| Seis seeds em três blocos, sem aplicação parcial | a primeira medição chegar e o bloco 3 fechar | `Q-SEED-5`; `migrations-checklist.md` §2 |
