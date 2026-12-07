> Pergunta: "em que ordem o runner faz preflight, lock, prepare, plano e execução — e o que cada comando devolve?"
> Público: Desenvolvedor de `crates/wyd-db` que vai implementar `src/migrate/app/runner.rs`
> Dono: equipe do `wyd-db`
> Base: `src/migrate/spec.md` §3, §5, §6, §7, §8 e §11
> Revisado em: 2026-11-18

**Estado:** aceito (2026-11-24); implementado em `crates/wyd-db/src/migrate/app/runner.rs` e
`log.rs` em 2026-12-02 (`WYDDB-022`–`WYDDB-025`), com `runner_pg` real no CI.

# `src/migrate/app/runner.rs` — o fluxo

## 1. Responsabilidade

Orquestrar as portas na ordem correta, para no primeiro erro e devolver `Report`. É o único arquivo do
módulo onde a sequência do spec §8 existe; nenhum outro repete a ordem.

## 2. API

```rust
use crate::migrate::config::{EXPECTED_ROLE, SERVER_MAJOR};
use crate::migrate::error::MigrateError;
use crate::migrate::migration::plan::{plan, Drift};
use crate::migrate::migration::set::MigrationSet;
use crate::migrate::port::{Ledger, LockError, Source, MigrationExecutor, AdvisoryLock};
use crate::migrate::{Command, DownTo, Report};
use crate::migrate::app::log::{Log, SemLog};

pub async fn run<B, S>(cmd: Command, backend: &B, source: &S) -> Result<Report, MigrateError>;
pub async fn run_com<B, S, L>(
    cmd: Command,
    backend: &B,
    source: &S,
    log: &L,
) -> Result<Report, MigrateError>
where L: Log + ?Sized;
```

`run` delega para `run_com` com [`SemLog`]; a fachada expõe as duas. Nenhuma formatação mora aqui.

## 3. Sequência (fonte única)

```text
1. files = source.load()?                       → Source (2)
2. set   = MigrationSet::build(pairs(files))?    → SetInvalid (4); `pairs` = `(stem, content)`, §tabela
3. info  = backend.server_info()?                → Connect (2: não há versão de arquivo aqui)
4. preflight: current_user == EXPECTED_ROLE ou allows_superuser() → WrongRole (2)
              server_version_num / 10000 == SERVER_MAJOR         → WrongServer (2)
5. Status/Apply-dry-run: sem lock, sem prepare; ledger ausente = [] → Plan::Apply(todas)
6. Apply/Down: backend.acquire(cfg_timeout)?     → LockBusy (3)
7. backend.prepare()?                            → Ledger (2)
8. p = plan(&set, &backend.applied().await?)     → Plan; Drift bloqueia antes do `begin`
9. executa conforme o comando                    → Sql { version, slug } (5)
```

O código de saída é decisão de `error.rs` (§3 daquela página); o runner só escolhe a variante.

Detalhes que o implementador não pode improvisar:

| Passo | Regra |
|---|---|
| `stem` | de `LoadedFile.path.file_stem()`; ausente → `SetInvalid` |
| preflight | comparação **estrita** de string (`==`), nunca `pg_has_role` |
| `apply` | `Plan::Drift` → `Err(Drift)` **antes** de qualquer `begin`; `Apply([])` → `Ok` com `skipped = applied.len()` |
| `apply --dry-run` | calcula `plan`, devolve `Report` e **não** pega lock |
| `down --to v` | percorre `applied` em ordem decrescente; para em `version <= v`; `DownTo::Empty` desce até o fim |
| `down` | cada arquivo: `begin` → `run(down)` → `forget(version)` → `commit` |
| `down` sem arquivo | versão no ledger sem `.sql` → `Plan::Drift(MissingFile)` e nada é desfeito |
| `status` | não escreve; `check` acrescenta `Err(Drift)` quando `Plan::Drift`; ledger ausente é lido como vazio, então banco virgem mostra todas pendentes (nunca `Shape` por ausência) |
| `Report` | `applied` = versões aplicadas/desfeitas nesta execução; `skipped` = já aplicadas; `pending` = restantes após a execução; `findings` = drifts; `elapsed` = tempo total; `lock_wait` = espera pelo lock (`None` em `status`/`--dry-run`); `drift_counts()` conta por `DriftKind` |
| `Log` | um evento `arquivo(version, slug, elapsed)` por arquivo commitado, `erro(version, slug)` antes do `return` e um `resumo(Resumo)` no sucesso; nenhum evento carrega SQL, DSN ou PII |

## 4. Erros

Propaga `MigrateError` sem tradução. As conversões locais existem porque ainda não há versão de arquivo
para pendurar em `Sql`:

| De | Para | Por que |
|---|---|---|
| `SourceError` | `MigrateError::Source` | diretório/leitura é ambiente, não série |
| `LockError::Busy { waited }` | `MigrateError::LockBusy { waited }` | campo copiado, não recalculado |
| `LockError::Query`, `SqlError` de `server_info` | `MigrateError::Connect` | conexão, não SQL de arquivo |

## 5. Dependências (camada)

`migration`, `port`, `error`, `config` (constantes). Proibido: `adapter`, `sqlx`, `std::fs`, `std::env`.
`std::time::Instant` é permitido **só** para medir `elapsed`/`lock_wait`; o runner não formata nem escreve.

## 6. Testes (contrato, portas falsas)

| Teste (nome real) | O que prova |
|---|---|
| `wrong_role_and_busy_lock_are_rejected_before_work` | papel errado → `WrongRole` sem `prepare`; lock ocupado → `LockBusy` código 3, sem `begin` |
| `failure_stops_at_first_error_and_keeps_previous_commit` | erro no 2º arquivo: 1º commitado, 3º não tentado |
| `apply_is_noop_when_up_to_date` | ledger completo → `applied` vazio, `skipped == 2` |
| `dry_run_lists_plan_without_lock_or_prepare` | `--dry-run` não pega lock, não prepara, não escreve |
| `status_on_virgin_db_lists_all_pending_without_prepare` | ledger vazio → `pending == 2`, `applied` vazio, sem `prepare` |
| `status_check_fails_with_drift_but_does_not_prepare` | drift + `check` → `Drift` código 4, sem `prepare` |
| `drift_blocks_apply_before_any_begin` | `Plan::Drift` → erro, nenhum `begin` |
| `apply_executes_only_pending_in_ascending_order` | só as pendentes, em ordem crescente |
| `down_reverse_order_and_empty` / `down_to_empty_removes_every_applied_row_in_reverse_order` | `down` desce na ordem inversa e zera o ledger |
| `log_emite_um_evento_por_arquivo_e_um_resumo_final` | um evento por arquivo + um resumo, sem SQL/DSN/senha |
| `log_de_erro_usa_o_mesmo_identificador_do_display` | erro e log carregam a mesma versão/slug |
| `status_nao_espera_lock_e_conta_drift_por_tipo` | `DriftCounts` por tipo e `lock_wait` ausente no `status` |
| `status_e_apply_calculam_o_mesmo_drift` | `status` e `apply` usam o mesmo `plan` |

## 7. Pronto quando

- a sequência de §3 aparece **só** aqui (nem no `mod.rs`, nem no adapter);
- `run` é genérico nas portas e não menciona `PgAdapter`;
- cada ramo de `Command` tem teste de contrato, inclusive `DownTo::Empty`;
- todo sucesso emite exatamente um `resumo`, e todo arquivo commitado emite um `arquivo`;
- `runner_pg` prova o caminho real contra PostgreSQL 17, incluindo `lock_wait` e `slug` no erro.
