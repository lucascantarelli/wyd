# ADM-05 — ajuste de carteira

> Pergunta: "o que a issue ADM-05 entrega, do que depende e como sei que terminou?"
> Público: desenvolvimento, QA e revisor
> Dono: equipe do `wyd-admin`
> Base: `docs/roadmap/roadmap.md`; `docs/arquitetura/contrato-c4.md`; `docs/specs/requisitos.md`; `docs/planos/plano-de-testes.md`
> Revisado em: 2026-11-26

**Estado:** aceito (2026-12-01)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** P1
**Prioridade:** alta

## Contexto

A fatia `ADM-05` do `wyd-admin` entrega ajuste de carteira e serve ao contrato C4 e aos requisitos de
`docs/specs/requisitos.md`. O `wyd-admin` é o único escritor em `game` em nome do portal; esta issue não
abre uma segunda escrita nem uma rota fora do contrato.

## Entregável

`POST /accounts/{id}/wallet-adjustments`.

## DoD

- [x] Saldo + ledger coerentes; `expected_coin` divergente = `409` sem escrita; rollback sem linha.
- [x] `make gate-fast` verde no ciclo curto e `make gate` verde no PR.

## Execução (2026-12-01)

A rota `POST /accounts/{id}/wallet-adjustments` foi entregue com o papel mínimo `admin`, `delta` diferente
de zero, `reason` de 1–64 caracteres e `expected_coin` obrigatório. A transação `READ COMMITTED` de 2 s
trava `game.account_wallet`, confere o saldo esperado, atualiza `coin`, insere **uma** linha em
`game.account_ledger` com `balance_after` e grava `ops.audit_log` (`admin.wallet.adjust`) com
`before`/`after`/`ledger_id`/`trace_id`; o motivo não entra na auditoria. O corpo inválido é recusado
antes de abrir transação; carteira ausente é `404`; `expected_coin` divergente é `409` sem escrita; saldo
fora de `0..=2147483647` é `422` sem escrita.

A idempotência reusa os helpers de `ops.idempotency_record` já entregues em #260: a mesma chave devolve o
corpo gravado com `Idempotency-Replayed: true`, corpo diferente é `409` e falha permite retry. Não houve
migration nem `GRANT` novo: `0005` e `0032` já cobriam carteira, ledger e auditoria.

**Prova executada:** `cargo test --locked` com testes unitários; `cargo test --locked --features pg
--test sistema integracao_pg -- --test-threads=1` com cenários em PostgreSQL 17, incluindo saldo + ledger +
auditoria, `409` sem escrita, `404`, `422` de faixa, replay HTTP, rollback forçado por `REVOKE` de
auditoria e concorrência com o mesmo `expected_coin` (um `200`, um `409`).

## Fora de escopo

O fora de escopo da `0.1.0` está em `docs/roadmap/roadmap.md` §Fora de escopo; esta issue não
acrescenta item. Tela, fila durável, escrita em `portal` e regra de jogo continuam fora.

## Depende de

`ADM-03`, `LAC-ADM-01`.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `writing-plans` |
| `skills_complementares` | `planejar-sistema`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída dos comandos do DoD, diff dos arquivos alterados e `make gate` verde no PR.
