# ADM-10 — custódia de item do mercado

> Pergunta: "o que a issue ADM-10 entrega, do que depende e como sei que terminou?"
> Público: desenvolvimento, QA e revisor
> Dono: equipe do `wyd-admin`
> Base: `docs/roadmap/roadmap.md`; `docs/arquitetura/contrato-c4.md`; `docs/specs/requisitos.md`; `docs/planos/plano-de-testes.md`
> Revisado em: 2026-12-01

**Estado:** aceito (2026-12-01)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** P1
**Prioridade:** alta

## Contexto

A fatia `ADM-10` do `wyd-admin` entrega custódia de item do mercado e serve ao contrato C4 e aos requisitos de
`docs/specs/requisitos.md`. O `wyd-admin` é o único escritor em `game` em nome do portal; esta issue não
abre uma segunda escrita nem uma rota fora do contrato.

## Entregável

Custódia de item do mercado: `POST /characters/{id}/escrow`, `POST /escrows/{id}/deliver`, `/return` e `/cancel`.

## DoD

- [x] Duas chamadas com a mesma chave = **1** linha em `market_escrow`; o item nunca está em `character_item` e `market_escrow` ao mesmo tempo; entrega com mochila cheia = `409` sem perda e custódia continua `retido`; as quatro ações gravam `audit_log`.
- [x] `make gate-fast` verde no ciclo curto e `make gate` verde no PR.

## Execução (2026-12-01)

- **Contrato:** `acoes/mercado.rs` valida `slot` 16–79 na mochila, `expected_item_index`, `listing_ref`,
  `expected_state`, personagem de entrega e o motivo fechado da devolução; os erros têm status e código do C4.
- **Persistência:** `banco/mercado/` foi dividido por operação — `custodia` (hold) e `movimento`
  (entrega, devolução e cancelamento), com `comum` para `RetratoItem`, `PedidoMovimento<C>`,
  `ResultadoAcao<T>`, transação e tradução de erro. O hold usa `DELETE ... RETURNING` porque
  `wyd_admin` não tem `UPDATE` em `character_item`; a vaga é inserida com `ON CONFLICT DO NOTHING`
  em laço limitado.
- **HTTP:** `http/mercado.rs` concentra parsers de caminho, validação de `X-Actor-Account-Id`,
  rejeição de `X-Staff-Person-Id`, corpos e mapeamento de resposta; `http/mod.rs` só reconhece a rota e
  delega. `http/mod.rs` caiu de **1.015** para **806** linhas e `http/mercado.rs` tem **212**.
- **Testes:** `tests/sistema/custodia.rs` é assunto do alvo `sistema` (até 2026-12-11 era alvo próprio no `Cargo.toml`) e roda no CI pela matriz
  `admin-custodia`. Cobre hold, replay, listing duplicado, `expected_item_index`, conta divergente, slot
  vazio, entrega no primeiro slot livre, mochila cheia sem perda, devolução com motivo, cancelamento com
  auditoria distinta e a borda HTTP (actor/staff/replay). O alvo `integracao_pg` existente continua com
  os cenários de moderação e carteira.
- **Evidência local:** `cargo test --lib` → **verde**; `--test sistema custodia` → **verde**;
  `--test sistema integracao_pg` → **verde**; `cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo doc --no-deps` e os dois gates registrados no PR.
- **Documentação:** `lib.rs`, `Cargo.toml` e o plano de testes descrevem o estado atual; a issue #262
  recebeu os itens de documentação ampla que ficaram para a fase final.

## Fora de escopo

O fora de escopo da `0.1.0` está em `docs/roadmap/roadmap.md` §Fora de escopo; esta issue não
acrescenta item. Tela, fila durável, escrita em `portal` e regra de jogo continuam fora.

## Depende de

`ADM-03` e `LAC-ADM-01`; schema pronto (`0034` + emenda do `0032`).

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
