> Pergunta: "como testo este crate, quais alvos existem e o que cada um prova?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `wyd-db-0.1.0.md` §6.17; `plano-de-testes.md`; `tests/` planejado
> Revisado em: 2026-11-27

**Estado:** proposto (2026-11-22)

O guia de teste lista os alvos do crate: **seis**, um por nível e por estado de banco (`unidade`,
`contrato`, `sistema`, `reversibilidade`, `runner` e `provision`). Cada alvo é descoberto pelo Cargo em
`tests/<alvo>.rs` e declara os assuntos com `#[path] mod`; o `Cargo.toml` não tem bloco `[[test]]`. O
comando único da suíte é `cargo test -p wyd-db` (§3), e a coluna “Estado” de §1 diz o que já rodou, com
data; o guia proíbe chamar de verde o que não rodou.

## 1. Os alvos

| Alvo | Prova | Banco | Estado |
|---|---|---|---|
| `unidade` | camadas sem SQL: versão, slug, checksum, parser de arquivo, série, DSN, configuração, erros, fonte de disco, fila de save, validação de grant e tipos de identidade | não | testes (2026-12-11) |
| `contrato` | forma da série (contiguidade, `down`, FK, seed, constraint e tipo), catálogo × série e as fachadas públicas de `migrate`/`provision` | não | testes (2026-12-11): `CAP-01`–`CAP-08` |
| `sistema` | schema e cenários `CAP-09`–`CAP-36` e `CAP-38`–`CAP-39` por `psql`, casos de repositório/save por `sqlx`, as linhas das seis seeds, privilégio por papel, células `P` da rastreabilidade e a matriz `CAP-nn` | sim, base migrada com papéis | testes (2026-12-11) |
| `reversibilidade` | ciclo SQL `up → down → up` por `psql`; não passa pelo runner | sim, base vazia | testes (2026-12-11) |
| `runner` | porta `PgAdapter`: ledger, transação por arquivo, drift e advisory lock em duas sessões | sim, URL com `wyd_migrator` | testes (2026-12-11); fecha `CAP-37` |
| `provision` | os seis papéis do `render()`: criar, conferir e remover | sim, cluster sem papéis | testes (2026-12-11) |

Medido em 2026-12-11 (`cargo nextest list -p wyd-db`): são **6 alvos, todos com arquivo**, e a matriz
`CAP-nn` referencia `contrato`, `sistema` e `runner`.

O piso de cobertura de linha (`RNF-DB-001`, **85%**) é medido pelo job `coverage-db` só sobre o código de
produção de `crates/wyd-db/src`: os dois `bin/` e os arquivos de `tests/` ficam fora da conta. Medição de
2026-12-07: **88,28%** (2320 de 2628). A coluna `Estado` desta tabela não mede cobertura — verde aqui é
cenário que rodou, não percentual.

O detalhe de cada alvo está em `specs/alvos/` e a matriz em `specs/regras/capacidades.md` — fora do site,
porque `tests/` não é publicado. A página
[`piramide-e-alvos.md`](piramide-e-alvos.md) diz como escolher o nível; a página
[`gates-e-anti-skip.md`](gates-e-anti-skip.md) diz como impedir teste que não roda.

## 2. Mapa dos guias

| Guia | Pergunta | Estado |
|---|---|---|
| [`piramide-e-alvos.md`](piramide-e-alvos.md) | que tipo de teste escrevo? | recorte escrito |
| [`fixtures-e-factories.md`](fixtures-e-factories.md) | como crio dado? | escrito (2026-11-24) |
| [`dados-de-teste.md`](dados-de-teste.md) | que dado existe? | escrito (2026-11-24) |
| [`testes-de-contrato.md`](testes-de-contrato.md) | como provo a forma sem banco? | escrito |
| [`testes-de-sistema.md`](testes-de-sistema.md) | como provo contra PG real? | escrito |
| [`gates-e-anti-skip.md`](gates-e-anti-skip.md) | como impeço `SKIP`? | recorte escrito |

## 3. Comando único

O comando único da suíte é `cargo test -p wyd-db`: os contratos de API rodam sem banco e os alvos de
sistema entram por `--test`, como em `tests/index.md` §3. `sistema_pg` (13/13) e `reversibilidade_pg`
(3/3) rodaram em 2026-11-25, e o `runner_pg` (7/7) em 2026-11-27. A DSN de teste é lida do ambiente
pelo harness e pelo alvo; os dois nomes estão em `docs/planos/proposta-reorganizacao-em-camadas.md` §3.

## 4. Regras que valem para todos os alvos

- Nenhum teste sem capacidade associada; nenhuma capacidade sem teste.
- `SKIP`, `#[ignore]` novo ou filtro silencioso reprovam o aceite.
- Teste de contrato não abre conexão; teste de sistema não usa falso para provar o banco.
- Dado de teste é fictício, isolado por chave e limpo pelo próprio teste.
- Falha nomeia arquivo, versão ou variável — não uma mensagem genérica.

## 5. A fronteira dos dois clientes

O crate toca o PostgreSQL por dois clientes, e isso é decisão, não duplicação (2026-11-25):

| Cliente | Onde vive | O que prova | O que não prova |
|---|---|---|---|
| `psql` por `docker exec` | harness dos alvos com banco (`crates/wyd-db/tests/comum/mod.rs`) | o contrato do **schema**: constraint, índice, privilégio, view e o ciclo `up → down → up` | a porta do runner ou do repositório |
| `sqlx` | `migracao/adaptador/pg.rs`, `provisionamento/adaptador/pg.rs`, `adaptador/postgres/` e `adaptador/postgres/gateway/salvar_personagem/` (`../guia-desenvolvedor/mapa-do-crate.md` §2) | a **porta**: `Ledger`, `MigrationExecutor`, `AdvisoryLock`, leitura C4, save em lote, fila e grants | nada de schema que não passe pelo runner |

O alvo `sistema_pg` concentra os dois clientes: os cenários `CAP-*` falam `psql` e os casos de
`tests/sistema/repo_casos.rs` falam `sqlx` (a porta), com `WYD_DB_TEST_DSN` ou `WYD_DB_TEST_URL`.

Duas consequências que valem para quem escreve cenário:

- `psql -f` roda em autocommit por instrução e o runner roda um arquivo por transação; cenário que
  dependa de rollback de arquivo inteiro só vale pelo runner.
- o container da CI publica porta TCP **só em loopback** para `runner_pg` (`127.0.0.1`), porque a porta precisa de uma conexão `sqlx` real; o alvo de schema continua por `docker exec`.
- a série real é contígua desde 2026-12-03: além das fixtures, `runner_pg` aplica a série de `migrations/` pelo runner num banco vazio, confere a versão 36 no ledger, a reaplicação idempotente, a reversão para 35 e a volta, e o `down` até o vazio.

## 6. O que esta página não cobre

- **Cenários detalhados:** são de `specs/alvos/`, com seis páginas de alvo desde 2026-11-27.
- **Cobertura percentual e tempo:** não medidos; a regra é por capacidade.
- **CI:** `.github/workflows/ci.yml` declara os jobs de schema e reversibilidade em PG17 (matriz `pg`); a execução local deles está registrada em `migrations/serie-e-regras.md` §9.2. Isso não substitui uma execução remota do GitHub Actions.
