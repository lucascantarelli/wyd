# WYDDB-006 — fechar Command e Report do runner

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)
**Aceite:** o dono autorizou a execução das issues de `wyd-db` em 2026-12-02; o código já existia desde o primeiro slice e a evidência confirma o DoD.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 2 — contratos e erros tipados


## Contexto

O runner precisa de uma decisão pura entre aplicar, não fazer nada e parar por drift; o `Report` é o dado que o operador lê no fim.

## Entregável

Implementar `Command`, `DownTo`, `Plan`, `Drift` e `Report` conforme `src/migrate/spec.md` §8 e §12, com `plan()` puro sobre `MigrationSet` × `AppliedMigration`.

## DoD

- [x] Teste cobre `UpToDate`, `Apply` em ordem e `Drift` com todos os achados.
- [x] `down --to 0` é `DownTo::Empty`, não `Version(0)`.
- [x] `Report` contém `applied`, `skipped`, `pending` e `findings`.
- [x] Nenhum `bool` de modo entra em `Command` além de `check`/`dry_run`.

## Fora de escopo

Não executar SQL, não pegar lock e não montar CLI; a decisão é pura.

## Risco

Drift parcial pode esconder o segundo achado; o teste exige a lista completa.

## Depende de

WYDDB-002.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Teste unitário de `plan` e página `src/migrate/migration/plan.md`.

## Evidência de execução (2026-12-02)

Executado em `crates/wyd-db`:

```text
$ cargo test --lib migrate::migration::plan
running 4 tests
test migrate::migration::plan::tests::empty_ledger_applies_all ... ok
test migrate::migration::plan::tests::full_ledger_is_up_to_date ... ok
test migrate::migration::plan::tests::partial_applies_only_missing ... ok
test migrate::migration::plan::tests::checksum_slug_and_missing_file_are_all_reported ... ok
test result: ok. 4 passed; 0 failed

$ cargo test --lib migrate::app::runner
running 12 tests
test migrate::app::runner::tests::apply_executes_only_pending_in_ascending_order ... ok
test migrate::app::runner::tests::down_to_empty_removes_every_applied_row_in_reverse_order ... ok
test result: ok. 12 passed; 0 failed
```

`crates/wyd-db/src/migrate/mod.rs` já implementava `Command { Status { check }, Apply { dry_run }, Down { to } }`,
`DownTo::{Empty, Version}`, `Report { applied, skipped, pending, findings }` e `plan()` puro sobre
`MigrationSet` × `AppliedMigration`. `DownTo::Empty` cobre `down --to 0`; nenhum bool de modo além de
`check`/`dry_run` entrou em `Command`. Nenhum arquivo de produção foi alterado nesta issue; a
execução fechou o DoD e atualizou o estado.
