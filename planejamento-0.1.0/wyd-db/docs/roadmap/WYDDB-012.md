# WYDDB-012 — implementar Ledger e MigrationExecutor

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 3 — decomposição de portas e separação de SQL


## Contexto

O ledger e a transação de cada arquivo precisam commitar juntos; o `app` não pode montar `BEGIN`/`COMMIT` nem consultar `schema_migrations` diretamente.

## Entregável

Implementar `Ledger`, `MigrationExecutor` e `MigrationTxn` no adapter PostgreSQL, incluindo `prepare`, `begin`, `run`, `record`, `forget` e `commit`.

## DoD

- [x] Teste de contrato prova um commit por arquivo e rollback em falha.
- [x] `app/runner` só chama as portas; não contém SQL de controle.
- [x] Ledger com coluna a menos é recusado por forma, não tratado como vazio.
- [x] `record` e `run` usam a mesma transação.

## Fora de escopo

Não escrever a série, as migrations ou o comando `down` completo; a issue é a porta e a transação.

## Risco

Um `commit` chamado duas vezes ou esquecido deixa estado parcial; o teste de contrato deve cobrir os dois.

## Depende de

WYDDB-011.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`PgAdapter` implementa `Ledger` e `MigrationExecutor` (`migrate/adapter/pg.rs`); os testes de sistema
`apply_grava_ledger_real_e_idempotente` e `arquivo_que_falha_nao_commita_parcial` (alvo `runner_pg`)
provam um commit por arquivo e rollback, e `validate_ledger_shape` recusa ledger com coluna a menos
(2026-12-02). `grep -rn 'sqlx::' crates/wyd-db/src/migrate/app` não devolve nada.
