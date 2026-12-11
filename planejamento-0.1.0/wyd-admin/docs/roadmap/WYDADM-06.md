# ADM-06 — configuração de canal

> Pergunta: "o que a issue ADM-06 entrega, do que depende e como sei que terminou?"
> Público: desenvolvimento, QA e revisor
> Dono: equipe do `wyd-admin`
> Base: `docs/roadmap/roadmap.md`; `docs/arquitetura/contrato-c4.md`; `docs/specs/requisitos.md`; `docs/planos/plano-de-testes.md`
> Revisado em: 2026-12-01

**Estado:** aceito (2026-12-01)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** P1
**Prioridade:** média

## Contexto

A fatia `ADM-06` do `wyd-admin` entrega configuração de canal e serve ao contrato C4 e aos requisitos de
`docs/specs/requisitos.md`. O `wyd-admin` é o único escritor em `game` em nome do portal; esta issue não
abre uma segunda escrita nem uma rota fora do contrato.

## Entregável

`PUT /channels/{g}/{c}`.

## DoD

- [x] Canal 0 = `422`; atualização grava e audita; nenhum `INSERT`.
- [x] `make gate-fast` verde no ciclo curto e `make gate` verde no PR.

## Execução (2026-12-01)

A rota `PUT /channels/{group_id}/{channel}` foi entregue com papel mínimo `admin`. O corpo exige
`max_players`, `maintenance`, `role` e `enabled`; `max_players` aceita `0..=2147483647`, `role` aceita
`normal`/`verde`, e canal `0` ou par fora de `group_id` 0–9 / `channel` 1–10 é `422` antes de abrir
transação. Canal ausente é `404`.

A transação `READ COMMITTED` de 2 s reserva a chave de idempotência, trava a linha por
`(group_id, channel)`, faz **um `UPDATE`** em `game.server_channel`, devolve o estado gravado e insere
`ops.audit_log` com `action = 'admin.channel.update'`, `target = 'channel:<group>:<channel>'` e
`before`/`after` de capacidade, manutenção, papel e `enabled`. Não existe `INSERT`: topologia de canal é
dado de instalação. Replay da mesma chave devolve o corpo gravado sem segunda auditoria; corpo diferente
é `409`; falha de auditoria desfaz o `UPDATE`.

**Prova executada:** testes unitários; `tests/sistema/canais.rs` com cenários em PostgreSQL 17, incluindo
canal 0 sem linha de idempotência, faixa inválida, `404`, replay, chave reutilizada com corpo diferente,
rollback por `REVOKE` de auditoria e HTTP com `403` para moderador; os cenários de `integracao_pg` e os
11 de `custodia` continuam verdes. Os cenários moram no alvo `sistema` (assunto `canais`) e rodam na matriz `admin-canais` do CI;
`cargo fmt --check`, `cargo clippy --features pg --all-targets -- -D warnings` e `cargo doc` saíram com
código 0. `make gate-fast` passou em 22,8 s e `make gate` passou completo em 38,0 s.

Não houve migration nem `GRANT` novo: `0007` cria `game.server_channel` e `0032` já concede
`SELECT, UPDATE` ao papel `wyd_admin`.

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
