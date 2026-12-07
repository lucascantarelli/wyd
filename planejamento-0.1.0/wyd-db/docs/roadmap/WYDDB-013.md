# WYDDB-013 — implementar AdvisoryLock e timeout

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 3 — decomposição de portas e separação de SQL


## Contexto

Duas migrações concorrentes precisam serializar; um lock de transação não atravessa a série porque cada arquivo tem sua transação.

## Entregável

Implementar `AdvisoryLock` com `pg_advisory_lock`, chave `MIGRATION_LOCK_KEY`, conexão dedicada e timeout padrão de 10 s; estouro devolve `LockBusy` código 3.

## DoD

- [x] Teste com duas conexões prova que a segunda espera e falha com `LockBusy` no timeout.
- [x] O lock não é `xact` e não expõe `unlock`.
- [x] A conexão do lock é separada da conexão de aplicação.
- [x] O código 3 é o único para lock ocupado.

## Fora de escopo

Não mudar o valor da chave, não criar modo alternativo e não definir timeout por ambiente fora de `MigrateConfig`.

## Risco

Matar a sessão dona do lock pode interromper uma migration no meio; o teste não deve simular isso como correção.

## Depende de

WYDDB-012.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`PgAdapter` usa `lock_pool` dedicado e `pg_advisory_lock` (não `xact`), com `MIGRATION_LOCK_KEY`
(`migrate/port/lock.rs`). Provas: `cap37_segunda_execucao_espera_no_advisory_lock` e
`dois_processos_o_segundo_espera_no_lock_e_termina_sem_aplicar` no alvo `runner_pg`, e
`wrong_role_and_busy_lock_are_rejected_before_work` em `migrate/app/runner.rs`, que confere
`exit_code() == 3` (2026-12-02).
