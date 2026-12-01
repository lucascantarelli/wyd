# ADM-08 — kick e broadcast

> Pergunta: "o que a issue ADM-08 entrega, do que depende e como sei que terminou?"
> Público: desenvolvimento, QA e revisor
> Dono: equipe do `wyd-admin`
> Base: `docs/roadmap/roadmap.md`; `docs/arquitetura/contrato-c4.md`; `docs/specs/requisitos.md`; `docs/planos/plano-de-testes.md`
> Revisado em: 2026-12-01

**Estado:** aceito (2026-12-01)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** P2
**Prioridade:** média

## Contexto

A fatia `ADM-08` do `wyd-admin` entrega kick e broadcast e serve ao contrato C4 e aos requisitos de
`docs/specs/requisitos.md`. O `wyd-admin` é o único escritor em `game` em nome do portal; esta issue não
abre uma segunda escrita nem uma rota fora do contrato.

## Entregável

`POST /sessions/{id}/kick` e `POST /broadcasts`.

## DoD

- [x] Teste com dublê: sem ack não há escrita; `200` do controle grava `released_at` e audita; processo parado devolve `503` sem escrita.
- [x] `make gate-fast` verde no ciclo curto e `make gate` verde no PR.

## Implementação

- `acoes::controle` valida o corpo, a nota do kick (até 200 caracteres), a mensagem do broadcast
  (1–200) e o escopo exclusivo (`{group_id, channel}` ou `{all: true}`).
- `server` é o cliente HTTP síncrono de `POST /internal/v1/control`, com prazo de 1,5 s. O mapa
  `grupo:canal → URL` vem de `WYD_SERVER_CONTROL_URLS` e o segredo de
  `WYD_SERVER_CONTROL_TOKEN`; o token nunca aparece em log ou `Debug`. `broadcast` com
  `{"all": true}` fala com todos os processos configurados em paralelo e soma os `delivered_to`.
  Corpo enviado: `{"action":"kick","session_id":…}` ou
  `{"action":"broadcast","message":…,"scope":…}`.
- `banco::controle` reserva a chave, mantém a transação aberta durante o ack e só publica a escrita
  depois dele. Sem ack (`503`) ou no timeout (`504`) o `ROLLBACK` não deixa `released_at`, auditoria
  nem chave. O replay devolve o corpo gravado sem reenviar o comando; a linha travada de
  `game.session` serializa kicks concorrentes.
- O kick grava `released_at`/`released_reason = 'admin'` + `admin.session.kick`; o broadcast grava
  apenas `admin.broadcast`, sem tabela de jogo e sem persistir a mensagem.
- O papel mínimo é `moderator`; `Idempotency-Key` e `X-Staff-Person-Id` continuam obrigatórios.
  Nenhuma migration ou `GRANT` novo: `game.session` já está em `0007` e o `0032` dá `SELECT, UPDATE`
  ao `wyd_admin`.

## Fora de escopo

O fora de escopo da `1.0.0` está em `docs/roadmap/roadmap.md` §Fora de escopo; esta issue não
acrescenta item. Tela, fila durável, escrita em `portal` e regra de jogo continuam fora. O endpoint
real do `wyd-server` é obrigação do plano dele; o cliente do admin é provado com dublê e com um
servidor HTTP local no teste unitário.

## Depende de

`ADM-03`; `LAC-ADM-03` decidida em 2026-11-22. Nenhuma tabela nova.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `writing-plans` |
| `skills_complementares` | `planejar-sistema`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Implementação em `crates/wyd-admin/src/acoes/controle.rs`,
`crates/wyd-admin/src/banco/controle.rs`, `crates/wyd-admin/src/http/controle.rs` e
`crates/wyd-admin/src/server/mod.rs`; alvo `tests/kick_broadcast.rs` com 12 cenários em PostgreSQL 17,
executado pelo CI na matriz `pg` (`admin-kick-broadcast`). Em 2026-12-01: `cargo fmt -- --check`,
`cargo clippy --locked --features pg --all-targets -- -D warnings`, `cargo test --locked --lib`
(101 testes), os alvos `kick_broadcast` (12), `integracao_pg` (23), `custodia` (11), `canais` (10) e
`economia` (16), `cargo doc --no-deps --locked`, `make gate-fast` e `make gate` verdes. O alvo cobre
sem ack, timeout, `404`, `409`, autorização, replay, concorrência, ausência de escrita de jogo no
broadcast e auditoria nas duas ações.
