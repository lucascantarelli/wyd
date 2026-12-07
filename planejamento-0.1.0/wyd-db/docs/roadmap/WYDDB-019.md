# WYDDB-019 — aplicar grants de portal sem duplicar

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02) — implementado em `crates/wyd-db/src/repo/grants.rs`; prova em
`crates/wyd-db/tests/sistema/repo_casos.rs`.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 4 — filas, save e shutdown


## Contexto

Pedidos de item, moeda e grant chegam do portal; reaplicar o mesmo pedido não pode duplicar o efeito nem criar linha órfã no quente.

## Entregável

Implementar a aplicação de grants com chave idempotente, validação de conta/personagem e uma transação que grava o efeito e o registro de idempotência juntos.

## DoD

- [x] `grant_aplica_uma_vez_por_chave`: uma linha em `game.character_item` e `qty` inalterada na repetição.
- [x] `grant_invalido_nao_grava_nada`: personagem excluído devolve `Invalid(CharacterDeleted)`, sem linha na fila e sem item; conta bloqueada/fechada é recusada no mesmo caminho.
- [x] `repo/grants.rs` não cita `portal.person`/`portal.account`; o destino é só `game`.
- [x] `GrantError::Duplicate` e `GrantError::Invalid(GrantViolation)` são variantes distintas, não texto de mensagem.

## Fora de escopo

Não definir regra de negócio de item, preço ou limite; isso é do produto/servidor.

## Risco

Sem uma chave de idempotência estável, o retry do portal duplica; a chave é do pedido, não do processo.

## Depende de

WYDDB-018.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Teste de sistema de grant idempotente (`tests/sistema/repo_casos.rs`) e página `src/repo/grants.md`.
Executado em 2026-12-02.
