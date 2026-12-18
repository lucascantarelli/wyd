# Reorganização do `wyd-db` em camadas

> Pergunta: "como o `wyd-db` fica organizado em domínio, porta, aplicação e adaptador para receber as escritas e leituras do `wyd-admin`, com que nomes, e em que ordem isso é refeito sem tocar no schema?"
> Público: desenvolvimento, arquitetura e QA do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: [plano diretor](../../wyd-db-0.1.0.md); [plano de testes](plano-de-testes.md); [plano de qualidade e checks](plano-de-qualidade-e-gates.md); [`mapa-do-crate`](../../../../wyd-docs/docs/sistemas/wyd-db/guia-desenvolvedor/mapa-do-crate.md); [`convenções`](../../../../wyd-docs/docs/sistemas/wyd-db/convencoes.md); [`reorganização do wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-11

**Estado:** aceito (2026-12-12). W2 (renomeação) concluído em 2026-12-11. W3 (domínio, porta, adaptador, aplicação) concluído em 2026-12-12. W4 (absorção) concluída em 2026-12-12: todos os agregados (conta, moderação, carteira, canal, economia, conteudo, controle, mercado) absorvidos em wyd-db; admin/banco/*.rs são adaptadores finos que delegam ao wyd_db::porta; sqlx removido de src/ (0 referências reais). W5 concluído em 2026-12-13: `repo/` não existe, a guarda de 300 linhas está verde e o maior módulo de `src/` tem 300 linhas (`porta/controle/mod.rs`). O adaptador PostgreSQL do contrato C4 (`CoreRepository`) foi entregue em 2026-12-16 em `adaptador/postgres/core_repository/` (7 arquivos, 850 linhas; 13 cenários PostgreSQL no alvo `sistema` (incluindo o handoff atômico de 2026-12-17)), sem alterar o schema nem a API pública existente.

O dono respondeu `D5` = **B**, `D6` = **B** e `D7` = **A** em
2026-12-11, e esta revisão aplica as três. O aceite formal veio em 2026-12-12; §12 guarda o histórico
do que o fechou. Nenhum código nasceu antes dele (`AGENTS.md` §5.1).

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, renomeação, absorção do SQL do admin, fases | esta página |
| `H` | risco e efeito ainda não medido | §13, com o ID da lacuna quando existir |
| `V` | o que existe em `crates/wyd-db/` | comando, caminho e data, colados na afirmação |
| sem marca | schema, série de migrations e regra do PostgreSQL | documentos citados em `Base:` |

---

## 1. As quatro decisões que esta página aplica

| ID | Pergunta | Resposta do dono (2026-12-11) | Efeito nesta página |
|---|---|---|---|
| `D1` | quem é dono do SQL administrativo? | **`wyd-db`** (decisão da página do admin) | §7: nove agregados passam a morar aqui |
| `D5` | manter `repo/` ou adotar `porta/` + `adaptador/postgres/`? | **B**: paridade com o admin | §5, §6: `repo/` desaparece |
| `D6` | renomear `migrate/` e `provision/` para português? | **B**: renomear | §4: 35 módulos e a API pública mudam de nome |
| `D7` | `Pool` opaco ou `sqlx::PgPool` reexportado? | **A**: opaco | §11: o admin não importa `sqlx` |

`D1` muda a fronteira entre sistemas e exige ADR antes da execução (`AGENTS.md` §5.3); `D5` e `D6`
mudam a árvore de um crate com páginas `aceitas`, então também precisam de decisão registrada. O que
**não** muda: schema, série de migrations, texto SQL, nomes de papel do PostgreSQL, variáveis de
ambiente, subcomandos do binário `wyd-db` (`migrate`, `provision` e as opções) e o formato de saída.
Renomear módulo não é renomear contrato de operação.

## 2. O que existe (`V`, 2026-12-11)

| Fato medido | Comando |
|---|---|
| `src/` tem 50 módulos `.rs` e 7.780 linhas | `find crates/wyd-db/src -name '*.rs' \| xargs wc -l` |
| 90 ocorrências de `sqlx::` em `src/` | `grep -rn 'sqlx::' crates/wyd-db/src \| wc -l` |
| `migrate/` tem 22 módulos e já separa modelo, porta, aplicação e adaptador | `find crates/wyd-db/src/migrate -name '*.rs'` |
| `provision/` tem 13 módulos com a mesma separação | `find crates/wyd-db/src/provision -name '*.rs'` |
| `repo/` tem 6 módulos, sem porta e sem adaptador por agregado | `ls crates/wyd-db/src/repo` |
| `repo/pg.rs` concentra 685 linhas de SQL | `wc -l crates/wyd-db/src/repo/pg.rs` |
| `tests/comum/` já existe com factory, pool e `mod.rs` | `ls crates/wyd-db/tests/comum` |
| 36 páginas descrevem `src/migrate/` e `src/provision/` no planejamento | `find planejamento-0.1.0/wyd-db/src/migrate planejamento-0.1.0/wyd-db/src/provision -name '*.md'` |
| 129 citações de `src/migrate`/`src/provision` na documentação publicada | `grep -rn 'src/migrate\|src/provision' wyd-docs/docs/sistemas/wyd-db --include='*.md' \| wc -l` |
| 7 alvos de teste e os dois binários importam `wyd_db::migrate` ou `wyd_db::provision` | `grep -rl 'wyd_db::migrate\|wyd_db::provision' crates/wyd-db/tests crates/wyd-db/src/bin` |

O crate já tem o padrão que o admin vai copiar: `migrate/` e `provision/` separam modelo puro, porta,
orquestração e adapter, e `mapa-do-crate.md` §2 fixa a regra de dependência. O que **não** tem o padrão
é a superfície que o admin usa: `repo/` guarda contrato e SQL no mesmo módulo por assunto, e o SQL de
todos os agregados mora em um arquivo.

O custo de `D6=B` está medido acima: a renomeação toca 35 módulos, 36 páginas de planejamento, 129
citações na documentação publicada e 7 alvos de teste. Nada disso muda comportamento; muda caminho,
nome de tipo e nome de função.

## 3. Regras de organização

As regras são as da página do admin, aplicadas a um crate cujo produto **é** o banco.

| Regra | Forma, neste crate |
|---|---|
| uma responsabilidade por arquivo | `adaptador/postgres/conta.rs` só conhece `conta`; nenhum módulo de SQL mistura agregados |
| uma responsabilidade por tipo | modelo não conhece `sqlx`; porta não conhece transação; adaptador não decide regra |
| teto de 300 linhas | `repo/pg.rs` (685 linhas) é o primeiro a ser dividido; `aplicacao/executor.rs` da migração (881 linhas) é o segundo |
| dependência aponta para dentro | `dominio` sem `sqlx`, `tokio`, `std::env`; `aplicacao` sem `adaptador` |
| `sqlx` confinado | já é regra do crate, declarada em `crates/wyd-db/Cargo.toml`; vale para todos os adaptadores |
| nome em português | `RepositorioConta`, `UnidadeDeTrabalho`, `SalvarPersonagem`; `Sql` e `Dsn` ficam: são siglas |
| sem alias | o nome antigo sai no mesmo commit; nada de `pub use` para manter compatibilidade que ninguém usa |
| schema e SQL congelados | nenhuma fase cria, altera ou apaga tabela; o SQL muda de lugar e de nome de função, não de texto |
| erro por camada | `erro.rs` de cada módulo traduz o erro da camada de baixo; tipo público não carrega `sqlx::Error` |

## 4. Mapa de renomeação (`D6=B`)

### 4.1 Módulos

| Hoje | Novo |
|---|---|
| `migrate/` | `migracao/` |
| `migrate/migration/` | `migracao/serie/` |
| `migrate/port/` | `migracao/porta/` |
| `migrate/app/` | `migracao/aplicacao/` |
| `migrate/adapter/` | `migracao/adaptador/` |
| `migrate/config.rs` | `migracao/configuracao.rs` |
| `migrate/error.rs` | `migracao/erro.rs` |
| `migrate/migration/applied.rs` | `migracao/serie/aplicada.rs` |
| `migrate/migration/checksum.rs` | `migracao/serie/soma_verificacao.rs` |
| `migrate/migration/file.rs` | `migracao/serie/arquivo.rs` |
| `migrate/migration/plan.rs` | `migracao/serie/plano.rs` |
| `migrate/migration/set.rs` | `migracao/serie/conjunto.rs` |
| `migrate/migration/sql.rs` | `migracao/serie/sql.rs` |
| `migrate/migration/version.rs` | `migracao/serie/versao.rs` |
| `migrate/port/ledger.rs` | `migracao/porta/historico.rs` |
| `migrate/port/lock.rs` | `migracao/porta/trava.rs` |
| `migrate/port/source.rs` | `migracao/porta/fonte.rs` |
| `migrate/port/unit_of_work.rs` | `migracao/porta/unidade_de_trabalho.rs` |
| `migrate/app/log.rs` | `migracao/aplicacao/eventos.rs` |
| `migrate/app/runner.rs` | `migracao/aplicacao/executor.rs` |
| `migrate/adapter/fs.rs` | `migracao/adaptador/fonte_arquivo.rs` |
| `migrate/adapter/pg.rs` | `migracao/adaptador/postgres.rs` |
| `provision/` | `provisionamento/` |
| `provision/domain/` | `provisionamento/dominio/` |
| `provision/domain/spec.rs` | `provisionamento/dominio/papeis.rs` |
| `provision/domain/observed.rs` | `provisionamento/dominio/observado.rs` |
| `provision/domain/plan.rs` | `provisionamento/dominio/plano.rs` |
| `provision/port/catalog.rs` | `provisionamento/porta/catalogo.rs` |
| `provision/port/script.rs` | `provisionamento/porta/aplicador.rs` |
| `provision/app/runner.rs` | `provisionamento/aplicacao/executor.rs` |
| `provision/adapter/pg.rs` | `provisionamento/adaptador/postgres.rs` |
| `provision/error.rs` | `provisionamento/erro.rs` |
| `repo/` | `porta/` + `adaptador/postgres/` (§6) |

### 4.2 Tipos, funções e constantes

A coluna **Revisão** marca o que o dono ainda deve confirmar: `nA` remete à alternativa adotada como
padrão do item `n` de §4.3. Enquanto não houver confirmação, o valor da coluna **Novo** é o padrão;
`—` é nome sem dúvida na revisão de 2026-12-11, e `sem mudança` é nome que já está em português.

| Hoje | Novo | Onde | Revisão |
|---|---|---|---|
| `MigrateError` | `ErroMigracao` | `migracao/erro.rs` | — |
| `MigrateConfig` | `ConfiguracaoMigracao` | `migracao/configuracao.rs` | — |
| `Command` (migração) | `Comando`, variantes `Situacao`, `Aplicar`, `Reverter` | `migracao/mod.rs` | — |
| `DownTo` | `Alvo`, variantes `Vazia`, `Versao` | `migracao/mod.rs` | 8A |
| `Report` (migração) | `Relatorio` | `migracao/mod.rs` | — |
| `run` | `executar` | `migracao/mod.rs` | — |
| `Version` | `Versao` | `serie/versao.rs` | — |
| `Checksum` | `SomaVerificacao` | `serie/soma_verificacao.rs` | 1A |
| `RawMigration` | `MigracaoArquivo` | `serie/arquivo.rs` | 7A |
| `AppliedMigration` | `MigracaoAplicada` | `serie/aplicada.rs` | — |
| `Drift`, `DriftKind` | `Desvio`, `TipoDesvio` | `serie/plano.rs` | prosa (§4.3) |
| `Plan` (migração) | `Plano` | `serie/plano.rs` | — |
| `MigrationSet` | `ConjuntoMigracoes` | `serie/conjunto.rs` | — |
| `Entry` | `Entrada` | `serie/conjunto.rs` | — |
| `SetError` | `ErroConjunto` | `serie/conjunto.rs` | — |
| `Source`, `SourceError` | `Fonte`, `ErroFonte` | `porta/fonte.rs` | — |
| `LoadedFile` | `ArquivoCarregado` | `porta/fonte.rs` | — |
| `Ledger`, `LedgerError` | `Historico`, `ErroHistorico` | `porta/historico.rs` | 3A |
| `AdvisoryLock` | `Trava` | `porta/trava.rs` | 5A |
| `LockError` | `ErroTrava` | `porta/trava.rs` | 5A |
| `MigrationTxn` | `TransacaoMigracao` | `porta/unidade_de_trabalho.rs` | 6A |
| `MigrationExecutor` | `ExecutorMigracao` | `porta/unidade_de_trabalho.rs` | — |
| `ServerInfo` | `EstadoServidor` | `porta/unidade_de_trabalho.rs` | 10A |
| `SqlError` | `ErroSql` | `porta/unidade_de_trabalho.rs` | — |
| `FsSource` | `FonteArquivo` | `adaptador/fonte_arquivo.rs` | — |
| `PgAdapter` | `AdaptadorPostgres` | `adaptador/postgres.rs` | — |
| `Log` | `Eventos` | `aplicacao/eventos.rs` | 4A |
| `SemLog` | `SemEventos` | `aplicacao/eventos.rs` | 4A |
| `Resumo` | `Resumo` | `aplicacao/eventos.rs` | sem mudança |
| `ProvisionError` | `ErroProvisionamento` | `provisionamento/erro.rs` | — |
| `ProvisionConfigError` | `ErroConfiguracaoProvisionamento` | `provisionamento/erro.rs` | — |
| `RoleSpec` | `EspecificacaoPapel` | `dominio/papeis.rs` | — |
| `ROLES` | `PAPEIS` | `dominio/papeis.rs` | — |
| `OWNER` | `PAPEL_DONO` | `dominio/papeis.rs` | — |
| `MIGRATOR` | `PAPEL_MIGRADOR` | `dominio/papeis.rs` | — |
| `memberships`, `render` | `vinculos`, `gerar` | `dominio/papeis.rs` | — |
| `ObservedRole` | `PapelObservado` | `dominio/observado.rs` | — |
| `Plan`, `Step` (provisionamento) | `Plano`, `Etapa` | `dominio/plano.rs` | — |
| `Catalog`, `CatalogError` | `Catalogo`, `ErroCatalogo` | `porta/catalogo.rs` | — |
| `Script`, `ScriptError` | `Aplicador`, `ErroAplicador` | `porta/aplicador.rs` | 2A |
| `PgProvisionAdapter` | `AdaptadorProvisionamento` | `adaptador/postgres.rs` | — |
| `Command` (provisionamento) | `Comando`, variantes `Gerar`, `Planejar`, `Aplicar`, `Conferir` | `provisionamento/mod.rs` | — |
| `run` | `executar` | `provisionamento/mod.rs` | — |

A tabela de §4.2 cobre os tipos, funções e constantes públicas dos dois módulos. O que **não** se
renomeia, por ser contrato de operação ou de banco: as strings de papel (`wyd_owner`, `wyd_migrator`, …),
o texto SQL da série, os subcomandos `migrate`/`provision` e as opções do binário, as variáveis de
ambiente, o cabeçalho `-- migrate:up` e o nome da tabela `schema_migrations`.

### 4.3 Nomes em revisão e alternativas

Registrado em 2026-12-11 para o dono confirmar antes de `W2`. Cada item tem o padrão adotado em
§4.2 e o que muda se a escolha for outra. Trocar depois de `W2` custa o mesmo que `W2` inteiro:
por isso a confirmação vem antes do rename.

| # | Nome atual | Padrão adotado | Alternativa B | Alternativa C | Efeito de trocar |
|---|---|---|---|---|---|
| 1 | `Checksum` | `SomaVerificacao` | `SomaControle` | `Impressao` | troca 1 tipo e o nome do arquivo `serie/soma_verificacao.rs` |
| 2 | `Script` | `Aplicador` | `Roteiro` | manter `Script` | troca o par, o arquivo `porta/aplicador.rs` e a prosa das páginas do provisionamento |
| 3 | `Ledger` | `Historico` | `Registro` | `LivroRazao` | troca o par, o arquivo `porta/historico.rs` e a citação do nome da tabela |
| 4 | `Log` | `Eventos` | `Progresso` | — | troca o par `Eventos`/`SemEventos` e o arquivo `aplicacao/eventos.rs` |
| 5 | `AdvisoryLock` | `Trava` | `TravaConsultiva` | `TravaPostgres` | troca o tipo e o erro; `TravaPostgres` amarra o nome a uma plataforma |
| 6 | `MigrationTxn` | `TransacaoMigracao` | `Transacao` | — | troca um tipo; `Transacao` colide com a `UnidadeDeTrabalho` do `repo/` |
| 7 | `RawMigration` | `MigracaoArquivo` | `MigracaoBruta` | — | troca um tipo; `Bruta` sugere conteúdo não processado |
| 8 | `DownTo` | `Alvo` | `Ate` | `Limite` | troca o tipo e as duas variantes (`Vazia`, `Versao`) |
| 9 | `Grant*` | `Concessao*` | manter `Grant` | — | manter `Grant` evita renomear a página `grants.md` e a prosa dos docs; `Concessao` exige `src/concessao.md` |
| 10 | `ServerInfo` | `EstadoServidor` | `InformacaoServidor` | — | troca um tipo de dois campos |

Duas decisões de prosa acompanham a tabela, e valem mesmo sem rename de tipo:

1. **`Drift` vira “desvio” na prosa do `wyd-db`.** O tipo é `Desvio`; a página de migration que hoje diz
   “drift” passa a dizer “desvio”, para não repetir o problema dos dois idiomas.
2. **`Snapshot` fica “retrato”.** `RetratoPersonagem` e `RetratoSessao` são os nomes de §6; a prosa de
   `repo/characters.md` e `repo/sessions.md` acompanha.

Responda `1A 2A … 9B 10A` (ou mude o item) e esta tabela perde a coluna **Revisão**.

## 5. Árvore-alvo

```text
crates/wyd-db/src/
├── lib.rs                      reexports públicos
├── dsn.rs                      mantido (sigla)
├── identidade.rs               mantido
├── erro.rs                     erro de topo, para o tipo que atravessa camadas
├── modelo/                     tipos de valor, sem IO
│   ├── conta.rs                id de conta e de personagem
│   ├── dinheiro.rs             ouro e unidade
│   ├── item.rs                 índice de item e quantidade
│   └── tempo.rs                instante e duração
├── pool/                       conexão e política
│   ├── configuracao.rs         DSN, tamanho, prazos de aquisição
│   └── criacao.rs              cria o pool; único ponto de `sqlx` fora dos adaptadores
├── dominio/                    regra pura por agregado
│   ├── conta.rs
│   ├── personagem.rs
│   ├── sessao.rs
│   ├── moderacao.rs
│   ├── carteira.rs
│   ├── canal.rs
│   ├── economia.rs
│   ├── mercado.rs
│   ├── idempotencia.rs
│   ├── entrega.rs
│   └── conteudo.rs
├── porta/                      contrato de repositório, um por agregado
│   ├── unidade_de_trabalho.rs
│   ├── conta.rs
│   ├── personagem.rs
│   ├── sessao.rs
│   ├── moderacao.rs
│   ├── carteira.rs
│   ├── canal.rs
│   ├── economia.rs
│   ├── mercado.rs
│   ├── idempotencia.rs
│   ├── entrega.rs
│   └── conteudo.rs
├── adaptador/
│   └── postgres/               SQL, um arquivo por agregado
│       ├── pool.rs
│       ├── transacao.rs
│       ├── conta.rs
│       ├── personagem.rs
│       ├── sessao.rs
│       ├── moderacao.rs
│       ├── carteira.rs
│       ├── canal.rs
│       ├── economia.rs
│       ├── mercado.rs
│       ├── idempotencia.rs
│       ├── entrega.rs
│       ├── conteudo.rs
│       └── core_repository/    adaptador do contrato C4 (sessão/personagem)
├── aplicacao/                  orquestração entre agregados
│   ├── salvar_personagem.rs
│   └── entregar_fila.rs
├── migracao/                   era `migrate/`
│   ├── serie/                  era `migration/`
│   │   ├── aplicada.rs
│   │   ├── soma_verificacao.rs
│   │   ├── arquivo.rs
│   │   ├── conjunto.rs
│   │   ├── plano.rs
│   │   ├── sql.rs
│   │   └── versao.rs
│   ├── porta/
│   │   ├── fonte.rs
│   │   ├── historico.rs
│   │   ├── trava.rs
│   │   └── unidade_de_trabalho.rs
│   ├── aplicacao/
│   │   ├── eventos.rs
│   │   └── executor.rs
│   ├── adaptador/
│   │   ├── fonte_arquivo.rs
│   │   └── postgres.rs
│   ├── configuracao.rs
│   └── erro.rs
└── provisionamento/            era `provision/`
    ├── dominio/
    │   ├── observado.rs
    │   ├── papeis.rs
    │   └── plano.rs
    ├── porta/
    │   ├── catalogo.rs
    │   └── aplicador.rs
    ├── aplicacao/
    │   └── executor.rs
    ├── adaptador/
    │   └── postgres.rs
    └── erro.rs
```

`repo/` não aparece: cada agregado ganha um trio `dominio/<x>.rs`, `porta/<x>.rs` e
`adaptador/postgres/<x>.rs`. O que não couber em 300 linhas vira pasta, como `dominio/mercado/` com
`custodia.rs` e `entrega.rs`.

## 6. Mapa de migração do `repo/` (`D5=B`)

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `src/repo/pg.rs` | `adaptador/postgres/*.rs` | uma consulta por agregado; nenhuma linha de SQL alterada |
| `src/repo/characters.rs` | `porta/personagem.rs` + `adaptador/postgres/personagem.rs` | `CharacterSnapshot` → `RetratoPersonagem`; `load` → `carregar` |
| `src/repo/sessions.rs` | `porta/sessao.rs` + `adaptador/postgres/sessao.rs` | `SessionSnapshot` → `RetratoSessao` |
| `src/repo/delivery.rs` | `porta/entrega.rs` + `adaptador/postgres/entrega.rs` + `aplicacao/entregar_fila.rs` | `DrainReport` → `RelatorioDreno`; `drain` → `drenar`; `pending_count` → `contar_pendentes` |
| `src/repo/grants.rs` | `dominio/concessao.rs` + `porta/concessao.rs` + `adaptador/postgres/concessao.rs` | `GrantKind` → `TipoConcessao`; `GrantRequest` → `PedidoConcessao`; `GrantReceipt` → `ReciboConcessao`; `GrantViolation`/`GrantError` → `ViolacaoConcessao`/`ErroConcessao`; `apply` → `aplicar`; a página `src/repo/grants.md` vira `src/concessao.md` |
| `src/repo/mod.rs` | `erro.rs` + reexports de `porta/` | `RepoError` → `ErroRepositorio`, sem `sqlx` na assinatura |
| `src/transfer/save/` | `aplicacao/salvar_personagem.rs` + portas de personagem e entrega | save chama porta, não `repo` |

Regra da migração: o texto SQL viaja sem edição. Se um arquivo do `adaptador/postgres` passar de 300
linhas por causa do movimento, ele ganha pasta por operação — não ganha regra nova.

## 7. Absorção do SQL do `wyd-admin` (`D1`)

| Agregado | Vem de (admin) | Tabelas tocadas | Porta + adaptador |
|---|---|---|---|
| conta | `src/banco/conta.rs` | `game.account`, `game.account_wallet`, `ops.audit_log` | `conta.rs` |
| moderação | `src/banco/moderacao.rs` | `game.account_moderation`, `ops.audit_log` | `moderacao.rs` |
| carteira | `src/banco/carteira.rs` | `game.account_wallet`, `game.account_ledger`, `ops.audit_log` | `carteira.rs` |
| canal | `src/banco/canal.rs` | `game.server_channel`, `ops.audit_log` | `canal.rs` |
| economia | `src/banco/economia.rs` | `game.city`, `game.item_price`, `ops.audit_log` | `economia.rs` |
| sessão | `src/banco/controle.rs` | `game.session`, `ops.audit_log` | `sessao.rs` |
| mercado | `src/banco/mercado/*` | `game.character_item`, `game.market_escrow` | `mercado.rs` |
| idempotência | `src/banco/mod.rs` | `ops.idempotency_record` | `idempotencia.rs` |
| conteúdo | `src/banco/conteudo/*` | `portal.news`, `portal.guide`, `portal.v_*`, `content.*` | `conteudo.rs` |

Regras da absorção:

1. **Uma entrega por agregado.** O `wyd-db` ganha porta e adaptador, com teste, antes de o
   `wyd-admin` apagar a consulta. As duas cópias nunca convivem em `develop`.
2. **Nenhuma consulta ganha regra nova.** A absorção move texto SQL; mudar índice, coluna ou
   predicado é outra entrega, com página de migration.
3. **A transação é uma só.** A `UnidadeDeTrabalho` abre a transação e entrega os repositórios; o
   admin não abre `BEGIN` e não define `statement_timeout` por conta própria.
4. **O `GRANT` continua sendo da série.** A `0033_gateway_read_grants.sql` precisa de página e de
   linhas em `migrations-checklist.md`, `plano-migrations.md` e `ddl-confirmado.md` antes de a
   leitura pública entrar (§12, item 4).

## 8. Páginas de `src/` e páginas que mudam de estado

Código nasce depois da página `aceita` (`AGENTS.md` §5.1). A árvore de §5 precisa de página por
unidade nova, e as 36 páginas de `src/migrate/` e `src/provision/` passam a `substituído`, com link
para a página nova. A tabela abaixo é a fila de escrita da fase `W0`.

| Página nova | Responde | Estado |
|---|---|---|
| `src/erro.md` | erro de topo e o que não é erro de camada | a escrever |
| `src/modelo.md` | tipos de valor e o que não é regra | a escrever |
| `src/pool.md` | configuração, criação e política de conexão | a escrever |
| `src/dominio/<agregado>.md` | regra pura do agregado | a escrever, uma por agregado |
| `src/porta/<agregado>.md` | contrato de repositório e erro | a escrever, uma por agregado |
| `src/adaptador/postgres/<agregado>.md` | SQL, tradução de erro e transação | a escrever, uma por agregado |
| `src/aplicacao/<caso>.md` | orquestração entre agregados | a escrever, uma por caso |
| `src/migracao/serie/<x>.md` | modelo puro da série, no nome novo | a renomear 7 páginas |
| `src/migracao/porta/<x>.md` | porta da série, no nome novo | a renomear 4 páginas |
| `src/migracao/aplicacao/<x>.md` | orquestração da série, no nome novo | a renomear 2 páginas |
| `src/migracao/adaptador/<x>.md` | adaptador da série, no nome novo | a renomear 2 páginas |
| `src/provisionamento/dominio/<x>.md` | estado desejado dos papéis | a renomear 3 páginas |
| `src/provisionamento/porta/<x>.md` | catálogo e aplicador | a renomear 2 páginas |
| `src/provisionamento/aplicacao/<x>.md` | executor do provisionamento | a renomear 1 página |
| `src/provisionamento/adaptador/<x>.md` | adaptador do provisionamento | a renomear 1 página |

Renomear página de `src/` não é reaproveitar arquivo: a página antiga recebe `**Estado:** substituído
(AAAA-MM-DD)` com link para a nova, e `mapa-do-crate.md` §1–§3 é atualizado na mesma entrega.

## 9. Testes

O desenho copia o que o crate já usa: `tests/comum/` com factory, `tests/sistema.rs` como agregador e
um assunto por arquivo em `tests/sistema/`.

| Nível | Onde | O que prova |
|---|---|---|
| contrato de API | `tests/contrato_*.rs` | assinatura pública de migração e provisionamento, com o nome novo |
| sistema | `tests/sistema/<agregado>.rs` | escrita, ledger, auditoria, rollback e concorrência por agregado |
| unidade | `#[cfg(test)] mod testes` no módulo | faixa, `expected_*`, espaço e estado de custódia, sem banco |
| reversibilidade e runners | alvos atuais | a série continua provada por `up → down → up` |

O que a renomeação obriga a mexer, e nada além disso:

| Alvo | Mudança |
|---|---|
| `tests/contrato/contrato_api_migrate.rs` | importa `wyd_db::migracao` e os nomes de §4.2 |
| `tests/contrato/contrato_api_provision.rs` | importa `wyd_db::provisionamento` e os nomes de §4.2 |
| `tests/contrato/contrato_migrations.rs` | `migracao::serie::arquivo` |
| `tests/provision/provision_pg.rs` | `provisionamento::{adaptador, dominio, porta}` |
| `tests/reversibilidade/reversibilidade_pg.rs` | `migracao::serie::arquivo` |
| `tests/runner/runner_pg.rs` | `migracao::adaptador::fonte_arquivo` |
| `tests/unidade/migrate.rs` | `migracao::*`; o alvo pode ser renomeado para `tests/unidade/migracao.rs` |
| `tests/unidade/repo.rs`, `tests/sistema/repo_casos.rs`, `tests/sistema/sistema_stack_caps.rs` | tipos de `repo/` com nome novo (§6) |
| `src/bin/wyd-db.rs`, `src/bin/wyd-db-boot.rs` | caminho público novo; subcomandos e saída **não** mudam |

Regras para o assunto novo: factory em `tests/comum/factory.rs`, limpeza por `TRUNCATE … RESTART
IDENTITY CASCADE`, concorrência por duas chamadas concorrentes, sem `sleep`; `sqlx` só no alvo de
teste.

## 10. Fases

| Fase | Entrega | Critério de saída |
|---|---|---|
| `W0` páginas | esta proposta aceita; `mapa-do-crate.md` atualizado; páginas de §8 da primeira leva escritas | `make doc-build` verde, sem código novo |
| `W1` divisão do SQL | `repo/pg.rs` dividido em `repo/<agregado>.rs`, ainda sem porta | suíte PG verde sem mudança de teste |
| `W2` renomeação | `migracao/` e `provisionamento/` com os nomes de §4, API pública renomeada, 36 páginas e 129 citações atualizadas, testes e binários ajustados | todos os alvos de teste verdes; nenhuma mudança de comportamento; `grep` sem caminho antigo em `src/` |
| `W3` domínio, porta e adaptador | `modelo/`, `dominio/`, `porta/`, `adaptador/postgres/`, `pool/` e `UnidadeDeTrabalho`; `repo/` vira adaptador | cada agregado com cenário PG verde; `sqlx` fora de `dominio` e `porta` |
| `W4` absorção | um agregado do admin por vez (§7) | `sqlx` do admin cai a cada entrega; nenhum cenário do admin muda de resultado |
| `W5` limpeza | `repo/` removido, reexports ajustados, páginas antigas `substituído`, contagens remedidas | `cargo doc --no-deps` e `make doc-build` verdes |

`W1` reduz risco sem pedir decisão nova; `W2` é mecânica e vem antes de `W3` porque o caminho público
novo é o que os adaptadores importam; `W4` só começa com `W3` fechada, um agregado por PR.

## 11. Contrato com o `wyd-admin` (`D7=A`)

| Peça | Forma pública | Por quê |
|---|---|---|
| `Pool` | tipo opaco, criado por `pool::criacao` a partir de `Dsn` | o admin não importa `sqlx` nem monta pool |
| `UnidadeDeTrabalho` | trait com `executar` e os `SET LOCAL` de 2 s e 1,5 s | um lugar define prazo de transação |
| porta por agregado | trait assíncrona, com tipo de erro do crate | o caso de uso do admin depende do contrato, não da tabela |
| erro | `ErroRepositorio` com conflito, ausência e indisponibilidade | o admin traduz para `ADM_CONFLICT`, `ADM_NOT_FOUND` e `ADM_DB_UNAVAILABLE` |

O admin não recebe `Transaction` nem `PgPool`. Sem `D7=A`, `D1` seria só mudança de pasta.

## 12. Critérios atendidos para o aceite desta proposta

1. **“Sim” do dono a esta revisão.** `D5`–`D7` estão respondidas; falta o aceite da página, que muda
   o estado para `aceito` e libera `W0`. O aceite inclui a confirmação da tabela de nomes de §4.3,
   que hoje roda com o padrão recomendado.
2. **ADR da fronteira (`D1`).** A proposta está escrita em
   [`ADR-ADM-0003`](../../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/adr/adr-adm-0003-sql-administrativo-no-wyd-db.md);
   ela foi aceita em 2026-12-11 e falta a issue que a põe em vigor (`AGENTS.md` §5.3). Sem a issue,
   `W4` fica proibida.
3. **ADR da renomeação (`D6`).** A proposta está escrita em
   [`ADR-DB-0006`](../../../../wyd-docs/docs/sistemas/wyd-db/arquitetura/adr/adr-db-0006-camadas-e-nomes-em-portugues.md);
   ela foi aceita em 2026-12-11 e falta a issue, com a lista de §4 e a data de virada.
4. **`0033_gateway_read_grants.sql` documentada — CONCLUÍDO.** Depois da renumeração de `B3` o
   arquivo é `0033_gateway_read_grants.sql`, com página própria e linha `concluída` no
   `migrations-checklist.md`.
5. **`banco.md` do admin revisado.** A página aceita em 2026-12-01 afirma que o admin é dono do SQL
   que esta proposta traz para cá. As duas páginas não podem valer juntas.
6. **Páginas de `src/repo/*` substituídas em `W0`.** As cinco páginas aceitas descrevem a árvore que
   `D5=B` aposenta; elas viram `substituído` antes de o código mudar.
7. **`mapa-do-crate.md` e `portas-e-contratos.md` atualizados.** Os dois descrevem a árvore vigente e
   a regra de dependência; `D5` e `D6` mudam os dois na mesma entrega.
8. **Dono de `tests/comum/` confirmado.** O crate já usa `tests/comum/` (`V`, 2026-12-11), mas
   `ajustes-devops.md` §5.3 ainda diz `tests/suporte/`; a divergência precisa de correção no dono.
9. **Verificação verde depois de `W1`.** A árvore atual reprovava em `ambiente`, `provas` e `testes`
   (`V`, 2026-12-11), por defeitos que já estavam antes desta proposta; a verificação de documento é `make doc-build`.

Os nove foram fechados até 2026-12-12; esta página está `aceito` e `W0`–`W5` foram executados.

## 13. Riscos (`H`/`P`)

| Risco | Efeito | Mitigação |
|---|---|---|
| renomear 35 módulos e a API em um commit só | revisão impossível e conflito com trabalho em curso | `W2` é `git mv` + rename de símbolo, sem edição de lógica; revisão por pasta |
| renomear e “melhorar” na mesma entrega | defeito novo escondido atrás de diff grande | proibido: `W2` não muda comportamento; melhoria é entrega com página |
| citação antiga sobra em documento publicado | leitor segue caminho morto | `grep` de caminho antigo é critério de saída de `W2`; link quebrado reprova `make doc-build` |
| mover 87 consultas de uma vez | cenário PostgreSQL quebra sem dizer qual consulta | `W4` move um agregado por vez |
| transação com o ack do `wyd-server` | `kick`/`broadcast` publicam escrita antes do ack | a UoW do `wyd-db` expõe o mesmo contrato de 3,5 s; o cenário de concorrência é critério de `W4` |
| duas cópias do mesmo SQL na transição | admin e `wyd-db` divergem na regra | uma entrega por agregado, sem cópia em `develop` |
| porta que devolve `Transaction` | `sqlx` volta ao admin pela porta dos fundos | `W3` proíbe tipo de driver na assinatura pública |
| `aplicacao/executor.rs` da migração acima de 300 linhas | módulo que continua sem dono claro | dividir em `executor.rs` e `passos.rs` em `W2`, sem mudar comportamento |

## 14. O que esta página não cobre

- **Schema, série e migration:** donos são `ddl-confirmado.md`, `migrations-checklist.md` e
  `plano-migrations.md`.
- **Regra da ação administrativa:** é do `wyd-admin` (`docs/specs/acoes.md`); aqui fica a regra de
  dado que o banco precisa garantir.
- **Operação e pool em produção:** é de `plano-de-implantacao.md`.
- **Ordem do `wyd-admin`:** está na página irmã, fases `P0`–`P6`.
