# WYDDB-020 — registrar crédito e débito idempotentes

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02) — **fechada por verificação**: a operação já existe no crate que é dono
do contrato C4, `crates/wyd-admin/src/banco/carteira.rs`, com idempotência, ledger e auditoria. Criar
`repo/economy.rs` no `wyd-db` duplicaria o SQL que `WYDDB-016` manda concentrar.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 4 — filas, save e shutdown


## Contexto

Crédito e débito de moeda são operações de dinheiro: repetir a mensagem não pode creditar duas vezes, e falha no meio não pode deixar saldo sem ledger.

## Entregável

Implementar crédito/débito com registro em `ops.idempotency_record`, soma atômica e uma linha de histórico; o saldo não é atualizado fora da transação.

## DoD

- [x] `replay_de_carteira_nao_duplica_ledger_nem_auditoria` (23/23 de `integracao_pg` em PG17, 2026-12-02): a mesma chave devolve replay e o ledger continua com uma linha.
- [x] `rollback_de_auditoria_desfaz_saldo_e_ledger` e `expected_divergente_nao_grava_carteira_ledger_nem_auditoria`: falha simulada deixa saldo e histórico como estavam.
- [x] `saldo_fora_da_faixa_e_422_sem_escrita`: delta zero/negativo e saldo fora da faixa são `422` antes de abrir transação.
- [x] `CorpoAjuste.delta`, `coin` e `balance_after` são `i64`; nenhum `f32`/`f64` no caminho.

## Fora de escopo

Não definir preço, taxa, limite ou regra de negócio; não implementar loja ou cash.

## Risco

A ordem `saldo → histórico` e a chave idempotente precisam ser a mesma transação; testar só o caminho feliz esconde inconsistência.

## Depende de

WYDDB-018, WYDDB-019.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Teste de sistema de crédito/débito e página do crate dono: `crates/wyd-admin/src/banco/carteira.rs` e
`crates/wyd-admin/tests/sistema/integracao_pg.rs` (alvo `integracao_pg`). A página `src/repo/economy.md` foi
**removida** em 2026-12-02: a operação não é duplicada no `wyd-db`.
