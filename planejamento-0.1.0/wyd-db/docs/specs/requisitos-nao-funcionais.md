> Pergunta: "com que qualidade o banco precisa operar, e o que ainda não tem limiar aprovado?"
> Público: Produto / gestão, QA e quem opera
> Dono: equipe do `wyd-db`
> Base: `AGENTS.md` §8; `docs/planos/plano-de-qualidade-e-gates.md` §1; `docs/guia-teste/gates-e-anti-skip.md`; `docs/guia-administrador/configuracao.md` §2–§3; `docs/guia-desenvolvedor/pool-e-transacoes.md` §1 e §3; `docs/arquitetura/retencao-e-capacidade.md`; `docs/arquitetura/seguranca.md`; issue [#121](https://github.com/lucascantarelli/wyd/issues/121); `specs/regras/capacidades.md` §2–§6; `lacunas.md` §6.6.7 (`Q-BLK-07` = A), §6.6.22.5 (`Q-BLK-19` = A) e §6.6.26 (`Q-BLK-24` = A)
> Revisado em: 2026-12-02

**Estado:** proposto (2026-11-24)

**Decisão:** `Q-BLK-07` = **A**, `Q-BLK-24` = **A** e `Q-BLK-19` = **A** (todas em 2026-11-24). A página
nasce com **limiar só onde há fonte** e **“a medir”** onde não há. A leva de `Q-BLK-07` são **três** `RNF-DB`
com número rastreável e **dois** com métrica declarada e sem limiar até `M20` executar; `Q-BLK-24`
acrescenta **dois** blocos (§6 e §7), porque concorrência de escrita e espera por conexão não eram
enunciadas por nenhum dos cinco anteriores; `Q-BLK-19` acrescenta **seis** (§8–§13), um por verificação de série
que já governava capacidade na matriz. Nenhum número foi escolhido por estimativa: cinco já valem no
projeto, dois ficam **a medir**, um — o limiar de `RNF-DB-006` — entra **declarado sem página de fonte**
(§6), e os seis de §8–§13 são **limiares da verificação que os mede** (0 violação ou 100 %), não número novo.

**A regra que fecha a página:** medir e publicar um número **sem** limiar aprovado **reprova**. Quem quiser
p95 ou tempo de boot com teto traz a medição para aprovação — não fixa o número na página.

## 1. `RNF-DB-001` — cobertura de teste

| Campo | Conteúdo |
|---|---|
| Métrica | percentual de cobertura por sistema, medida na verificação |
| Limiar | **≥ 85 %** por sistema |
| Como medir | job `coverage-db` do `ci.yml`: PostgreSQL 17, todos os alvos de `wyd-db` no estado de banco que cada um exige e `cargo llvm-cov report --fail-under-lines 85` sobre o código de produção de `crates/wyd-db/src` — `bin/` e `tests/` fora (2026-12-07) |
| Reprova | cobertura abaixo de 85 %, ou cobertura de linha apresentada como prova de capacidade |
| Fonte | `AGENTS.md` §8 |

Cobertura de linha **não** substitui capacidade provada (`AGENTS.md` §8): o limiar é piso, não critério de
pronto. Estado do número: `V` (regra vigente); estado da medição: `V`. Medição de **2026-12-07** com o
comando do job, executado do zero na configuração final (com a série de 36 e as seis seeds provadas
por consulta): **88,28%** de linha (**2320 de 2628**) sem os
dois `bin/` e **80,20%** (2353 de 2934) contando-os; os dois `bin/` são composition root, provados por
processo, como nos jobs de `wyd-bots`/`wyd-server`. O piso de 85% é atingido com **86 linhas** de folga, e a
célula virou `V` em `rastreabilidade.md`: é o `D-02 = B` cumprido — a verificação do sistema fechou e a cobertura
que ele exige passou a ser medida e publicada, não reescrita.

**Recorte medido, não declarado:** `cargo llvm-cov` descarta `--ignore-filename-regex` quando acompanhado
de `--no-report` (só emite aviso), então o filtro vive no passo de relatório do job, que é quem aplica o
`--fail-under-lines 85`; a regex é `(^|/)(bin|tests)/`. Sem isso o número publicado seria o do crate
inteiro (80,20%) e o piso reprovaria composition root que não é provado por teste de unidade.

**Decomposição do número (2026-12-07, job `coverage-db` executado do zero: clusters recriados, perfil
limpo, nenhum relatório reaproveitado):** as **2628** linhas contadas são todas de `crates/wyd-db/src`;
**nenhum** arquivo de `tests/` entra no relatório — o LCOV que o próprio job publica tem **0** registros
de teste e **2253 de 2533** linhas de produção cobertas (**88,95%** pela contagem do LCOV; **88,28%** pela
coluna `Lines` do resumo, que deduplica instanciação de código genérico). Os dois `bin/` somam **306**
linhas e **273** perdidas fora da conta: o resumo cru mede **2934/581** e o filtrado **2628/308**, e a
diferença é exatamente `bin/`. Não há linha de teste engordando o percentual — `seeds_pg` e o caso da
série viva em `runner_pg` entram por `tests/`, fora do recorte, e exercitam produção que já estava nele.

**`src/identidade.rs` — mecanismo certo para um arquivo fora do recorte:** os tipos `GameLogin`,
`GamePassword` e `NumericPin` tinham só `#[cfg(test)]` inline, que o recorte de integração não compila,
então o arquivo aparecia com 0%. A cobertura passou a vir de `crates/wyd-db/tests/unidade/identidade.rs`,
que prova os mesmos contratos pelo API pública no alvo `unidade` (testes no total); nenhuma linha de
produção saiu do relatório e nenhum teste foi suprimido. As 63 linhas desse arquivo entraram no
denominador como produção real, junto com código que o alvo novo passou a instanciar (`transfer/save/`,
`repo/grants.rs`).

## 2. `RNF-DB-002` — espera máxima por DDL

| Campo | Conteúdo |
|---|---|
| Métrica | tempo de espera pelo advisory lock da série |
| Limiar | **10 s** (faixa aceita `1 s`–`10 min`) |
| Como medir | valor do `MigrateConfig` no runner e o teste de concorrência com dois processos |
| Reprova | valor fora da faixa (o construtor recusa) e espera acima de 10 s que **não** vire erro |
| Fonte | [`configuracao.md`](../../../../wyd-docs/docs/sistemas/wyd-db/guia-administrador/configuracao.md) §2; `src/migrate/config.md` |

O limite existe para o segundo processo **desistir**, não para esperar mais: passados 10 s, a migration
concorrente falha em vez de ficar pendurada. É o único limiar de tempo que o projeto fixa hoje.

## 3. `RNF-DB-003` — teste ignorado

| Campo | Conteúdo |
|---|---|
| Métrica | contagem de `SKIP`/`#[ignore]` novos na verificação |
| Limiar | **0** |
| Como medir | regra da verificação de teste, que reprova `SKIP` silencioso |
| Reprova | qualquer teste novo ignorado sem regra que o autorize |
| Fonte | [`gates-e-anti-skip.md`](../../../../wyd-docs/docs/sistemas/wyd-db/guia-teste/gates-e-anti-skip.md) |

O limiar é zero porque o defeito não é “pouco teste”: é teste que existe e **não roda**, dando a impressão
de cobertura. A matriz de capacidades (`gates-e-anti-skip.md`) é quem diz o que cada alvo precisa provar.

## 4. `RNF-DB-004` — latência de leitura de personagem (medido em 2026-12-02, **sem limiar**)

| Campo | Conteúdo |
|---|---|
| Métrica | **p95** da consulta de leitura de personagem, na porta C4, em banco com volume de teste conhecido |
| Limiar | **não aprovado** — nenhum limiar de latência existe no projeto |
| Como medir | cenário `p95_leitura_personagem` em `specs/alvos/sistema-pg.md` §2: 200 leituras de `porta::personagem::carregar` depois de 20 de aquecimento, com volume declarado; o número vive lá |
| Reprova | **medir e publicar número como se fosse limiar**, ou trocar a métrica por média sem dizer |
| Fonte | [`retencao-e-capacidade.md`](../../../../wyd-docs/docs/sistemas/wyd-db/arquitetura/retencao-e-capacidade.md) (“Existe limiar de latência ou capacidade? **não**”) |

**Por que o número não é limiar:** a medição existe desde 2026-12-02 e vive em `specs/alvos/sistema-pg.md`
§2, porque latência varia com volume, host e índices; publicar teto exigiria decisão do dono, e nenhum
existe. A forma da métrica continua p95, não média; leitura de personagem, não “o banco”.

## 5. `RNF-DB-005` — tempo de boot até a primeira conexão do pool (medido em 2026-12-02, **sem limiar**)

| Campo | Conteúdo |
|---|---|
| Métrica | tempo entre o início do processo `wyd-db` e a primeira conexão **do pool** (`acquire`), não a primeira conexão aceita por listener |
| Limiar | **não aprovado** |
| Como medir | sonda `crates/wyd-db/src/bin/wyd-db-boot.rs` (`t0` na primeira instrução de `main`, `t1` no primeiro `acquire()`); marco e registro datado em `specs/alvos/sistema-pg.md` §2 |
| Reprova | fixar prazo de boot sem medição, ou publicar o número medido como limiar; [`WYDDB-040`](https://github.com/lucascantarelli/wyd/issues/121) cita o boot no DoD **sem prazo** |
| Fonte | issue [#121](https://github.com/lucascantarelli/wyd/issues/121) (boot citado, sem número) |

**Por que o número não é limiar:** a medição existe desde 2026-12-02 e vive em `specs/alvos/sistema-pg.md`
§2, porque tempo de boot depende de volume, host e rede; publicar teto exigiria decisão do dono, e nenhum
existe. O evento de boot que o planejamento menciona — “a série de migrations não é lida no boot” — continua sendo
**critério funcional**, não prazo. O boot "até a primeira conexão **aceita**" é do listener, e portanto da
prontidão do `wyd-server` (`WYDSRV-F1`), não desta métrica.

## 6. `RNF-DB-006` — escrita concorrente sem deadlock

| Campo | Conteúdo |
|---|---|
| Métrica | ocorrência de `SQLSTATE` **`40P01`** (`deadlock detected`) em escritas concorrentes na ordem trocada |
| Limiar | **0** — qualquer `40P01` reprova |
| Como medir | cenário `concorrencia_4` do alvo `sistema_pg` (`specs/alvos/sistema-pg.md` §2), com **quatro** sessões; a falha é o erro do PostgreSQL, não o relógio |
| Reprova | deadlock detectado; e teto de tempo do harness apresentado como limiar deste requisito |
| Fonte | **sem página de fonte** — ver o parágrafo abaixo |

O limiar é **zero** pelo mesmo motivo de `RNF-DB-003`: o defeito não é lentidão, é a escrita abortar por
conflito de ordem. **Este bloco é o único da página sem página que o enuncie.** Varredura de 2026-11-24 na
árvore viva (`deadlock`, `40P01`, `SQLSTATE`) não achou página de `docs/` que trate deadlock como falha:
`padrao-banco.md` §13 é **“Fontes”** (bibliografia), e `padroes-postgres.md` §6 fixa três garantias de
concorrência que não incluem esta. O limiar se apoia **só** no SQLSTATE `40P01` e na decisão
`Q-BLK-24` = A; entra declarado assim, sem citação de empréstimo.

**O que este bloco não fixa:** número de sessões e tempo limite. As **quatro** sessões são parâmetro do
cenário (`CAP-17`), e o teto de tempo é do harness, que exige limite declarado sem número aprovado
(`docs/guia-teste/testes-de-sistema.md` §"Tempo limite"). Teto de tempo **não** é limiar deste `RNF`.

## 7. `RNF-DB-007` — espera por conexão finita e conexão reutilizada

| Campo | Conteúdo |
|---|---|
| Métrica | tempo de espera por conexão com o pool esgotado, e se a conexão devolvida volta a ser usada |
| Limiar | **30 s** (`acquire_timeout`); esgotado, **erro de aquisição** — nunca espera infinita |
| Como medir | esgotar um pool de **1** conexão com duas sessões e medir a espera; devolver e pedir de novo para observar o reuso (cenário `pool_espera_reuso`, `specs/alvos/sistema-pg.md` §2) |
| Reprova | espera sem teto; falha que não nomeia aquisição; conexão descartada a cada uso |
| Fonte | [`configuracao.md`](../../../../wyd-docs/docs/sistemas/wyd-db/guia-administrador/configuracao.md) §3; [`pool-e-transacoes.md`](../../../../wyd-docs/docs/sistemas/wyd-db/guia-desenvolvedor/pool-e-transacoes.md) §1 e §3 |

O **30 s** já valia: é o default do `sqlx` (`V`, §1 daquele guia) e o projeto o declarou em 2026-11-24
(`Q-BLK-06` = A). O que não existia era requisito que o enunciasse — `CAP-19` apontava para `RNF-DB-004`,
que mede p95 de leitura de personagem. Este bloco não inventa limiar: torna verificável um valor já
declarado.

**Não é threshold de pool.** O bloco fixa a espera por **uma** conexão, não ocupação, concorrência nem
disco — esses continuam fora de escopo por `WYDDB-026` (`pool-e-transacoes.md` §8). O orçamento de **53 de
97** conexões é de §2 daquele guia; aqui só se exige que a espera termine.

## 8. `RNF-DB-008` — a série é contígua e reversível (verificação `estrutura`)

| Campo | Conteúdo |
|---|---|
| Métrica | conformidade estrutural da série: `0001`…`0034` sem furo nem repetição; `down` de cada arquivo desfazendo o seu `up`; nenhuma `REFERENCES` para arquivo posterior; nenhum `INSERT` de seed antes do `CREATE TABLE` da tabela |
| Limiar | **0** violação nas quatro condições; ao fim do `down` de todos, **0** tabela e **0** view nos quatro schemas |
| Como medir | verificação `estrutura` ([`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1): `psql` no PG17 efêmero, aplicar, `down` de todos, contar `pg_tables`/views; e `contrato_migrations` (`serie_contigua`, `down_completo`, `fk_sem_futuro`, `seed_depois_da_tabela`, `apply_reapply_drift`) |
| Reprova | arquivo faltando, lacuna na numeração, tabela ou view sobrando ao fim do `down`, FK apontando para frente, seed antes da tabela |
| Fonte | verificação `estrutura` de [`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1; os **34** arquivos têm dono em `plano-migrations.md` §3 |

Governa **6** capacidades: `CAP-01`–`CAP-05` e `CAP-09` (`specs/regras/capacidades.md` §2 e §3). A verificação já existia e já reprovava; o que faltava era o requisito que a matriz pudesse citar em vez
do nome solto da verificação (`Q-BLK-19` = A).

## 9. `RNF-DB-009` — toda constraint é nomeada e violável em teste (verificação `constraints`)

| Campo | Conteúdo |
|---|---|
| Métrica | proporção de `PRIMARY KEY`, `UNIQUE`, `CHECK` e `FOREIGN KEY` com `CONSTRAINT nome`, e de constraints com um teste que as viole recebendo o erro esperado |
| Limiar | **100 %** nomeadas e **0** constraint sem teste que a viole |
| Como medir | verificação `constraints` ([`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1): `contrato_migrations` para o nome e `sistema_pg` para a violação com o SQLSTATE esperado |
| Reprova | constraint anônima, ou invariante sem teste que a recuse |
| Fonte | verificação `constraints` de [`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1; a regra “constraint sem teste é comentário” é de `padrao-banco.md` §10 |

Governa `CAP-06`. O limiar é **100 %/0** porque a verificação não aceita parcial: constraint nomeada sem teste
continua sendo invariante não provada.

## 10. `RNF-DB-010` — nenhum tipo proibido na série (verificação `tipos`)

| Campo | Conteúdo |
|---|---|
| Métrica | ocorrências de `serial`, `timestamp` sem fuso, `time`, `money`, `varchar` e `enum` em coluna da série |
| Limiar | **0** ocorrência de qualquer um dos seis |
| Como medir | verificação `tipos` ([`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1): conferência manual hoje; a verificação automático é do PR de ferramentas, ainda em espera |
| Reprova | qualquer tipo proibido em coluna, inclusive em tabela nova |
| Fonte | verificação `tipos` de [`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1; a lista de tipos é a mesma de `padrao-banco.md` §4 |

Governa `CAP-07`. A conferência manual é **falha declarada** enquanto a verificação automático não existe —
não é “verde por ausência” ([`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §6).

## 11. `RNF-DB-011` — catálogo e série descrevem o mesmo schema (verificação `catálogo`)
**Sem arquivo no repositório:** `dicionario-dados/banco-catalogo.md` — caminho planejado (ou nome de referência citado como referência); nenhum desses arquivos está versionado hoje.

| Campo | Conteúdo |
|---|---|
| Métrica | tabelas e views do documento gerado contra as da série, com schema, nota e fonte |
| Limiar | **109** tabelas e **2** views idênticas entre documento e série; **0** divergência |
| Como medir | verificação `catálogo` ([`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1): `node tools/content/check-migrations.mjs` (previsto) e `contrato_catalogo` |
| Reprova | tabela ausente, tabela sem schema, tabela sem nota ou contagem divergente |
| Fonte | verificação `catálogo` de [`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1; as **109** tabelas e **2** views têm dono em `plano-migrations.md` §3; a página do catálogo é `Q-BLK-20` |

Governa `CAP-08`, que hoje **não tem ambiente**: o documento `dicionario-dados/banco-catalogo.md` não
existe e o leitor atual não entende `CREATE TABLE esquema.tabela` (`specs/alvos/contrato-catalogo.md` §3).
O requisito existe e é verificável no dia em que a verificação rodar; o que não existe é o insumo. Em 2026-11-24,
`Q-BLK-20` = **A** declarou `CAP-08` **não executável na `0.1.0`**; o requisito segue válido para depois da
release, quando o dicionário e o leitor existirem.

## 12. `RNF-DB-012` — a fronteira entre papéis é provada (verificação `fronteira`)

| Campo | Conteúdo |
|---|---|
| Métrica | escrita de um papel em schema de outro, e leitura cruzada fora de view |
| Limiar | **0** escrita cruzada aceita (todo `INSERT`/`UPDATE`/`DELETE` de `wyd_portal` em `game` devolve `42501`) e **0** leitura crua de `portal.person` pelo papel de jogo |
| Como medir | verificação `fronteira` ([`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1): `sistema_sessoes` e `psql` com a DSN de cada papel |
| Reprova | a escrita passa, ou a leitura crua funciona |
| Fonte | verificação `fronteira` de [`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1; o mapa de privilégio por papel é de [`seguranca.md`](../../../../wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md) |

Governa `CAP-20`; `CAP-21` já tem requisito próprio (`RF-DB-011`) e usa o mesmo verificação como prova adicional.

## 13. `RNF-DB-013` — o ambiente é nomeado, não adivinhado (verificação `ambiente`)

| Campo | Conteúdo |
|---|---|
| Métrica | comportamento com a DSN ausente e leitura de `DATABASE_URL` pelo binário |
| Limiar | **0** default silencioso e **0** leitura de `DATABASE_URL`; toda execução sem a variável falha **nomeando-a** |
| Como medir | verificação `ambiente` ([`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1): executar sem a variável e conferir a mensagem; busca por `DATABASE_URL` no código |
| Reprova | erro genérico, default silencioso ou leitura de `DATABASE_URL` |
| Fonte | verificação `ambiente` de [`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1; os nomes das variáveis têm dono em `src/provision/spec.md` §3 |

Governa `CAP-22`. O limiar não fixa o texto da mensagem: exige que ela **nomeie** a variável faltante.

## 14. Cobertura por dimensão

A tabela diz **onde cada dimensão mora** hoje, para a página de RNF não virar segunda boca de regra que já
tem dono.

| Dimensão | O que existe | Dono |
|---|---|---|
| desempenho | `RNF-DB-004` e `RNF-DB-005` medidos em 2026-12-02, **sem limiar** | esta página; números em `specs/alvos/sistema-pg.md` §2 |
| concorrência | `RNF-DB-006`: escrita concorrente sem `40P01` | esta página; cenário em `specs/alvos/sistema-pg.md` |
| saturação do pool | `RNF-DB-007`: espera finita de `30 s` e reuso | esta página; número de conexões em `pool-e-transacoes.md` §2 |
| integridade | `CHECK`, FK, índice único e `RESTRICT` já desenhados | [`integridade-e-constraints.md`](../../../../wyd-docs/docs/sistemas/wyd-db/arquitetura/integridade-e-constraints.md) |
| disponibilidade | RPO 24 h e RTO 4 h | [`recuperacao-de-desastre.md`](../../../../wyd-docs/docs/sistemas/wyd-db/guia-administrador/recuperacao-de-desastre.md) §1 |
| segurança | papel por serviço, segredo por tipo e lugar, `42501` provado | [`seguranca.md`](../../../../wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md) |
| capacidade | teto de **97** conexões e orçamento de **53** | [`pool-e-transacoes.md`](../../../../wyd-docs/docs/sistemas/wyd-db/guia-desenvolvedor/pool-e-transacoes.md) §2 |
| retenção | prazos por categoria, já decididos | [`retencao-e-capacidade.md`](../../../../wyd-docs/docs/sistemas/wyd-db/arquitetura/retencao-e-capacidade.md) |
| verificação de série | `RNF-DB-008` a `RNF-DB-013`: forma, constraints, tipos, catálogo, fronteira e ambiente | esta página; prova em [`plano-de-qualidade-e-gates.md`](../planos/plano-de-qualidade-e-gates.md) §1 |

Nenhuma dessas linhas cria requisito que não esteja enunciado acima: cada uma aponta o dono. O que esta página acrescenta é o
**limiar com número** e a **pendência declarada** — nada além.

## 15. O que esta página não decide

- **p95 e boot com número.** Dependem de `M20` executado; o dono do número é `planos/metricas.md`.
- **Número de sessões concorrentes e teto de tempo do teste.** São parâmetro de cenário e de harness (§6).
- **RNF de outros sistemas.** `RNF-POR`, `RNF-ADM` e equivalentes são dos sistemas donos; esta página não os enuncia.
- **Critério de aceite por página.** É de `M33` e da revisão de quem não escreveu; aqui só entram os limiares de qualidade do banco.
- **Retenção e capacidade.** Prazos e teto já têm dono (§8); esta página os cita, não os redefine.
- **Desempenho medido do servidor de jogo.** É do `wyd-server`; o `wyd-db` responde pela consulta, não pela latência de rede.
