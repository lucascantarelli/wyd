# WYDDB-018 — drenar ops.delivery_queue com idempotência

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02) — implementado em `crates/wyd-db/src/repo/delivery.rs`; prova em
`crates/wyd-db/tests/sistema/repo_casos.rs`.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 4 — filas, save e shutdown


## Contexto

A fila é a única ponte de escrita entre portal e jogo; sem consumidor idempotente, um retry entrega item ou moeda duas vezes.

## Entregável

Implementar o consumidor de `ops.delivery_queue` com `ops.idempotency_record`, marcando a entrega antes/depois do efeito conforme o DDL, e liberar a linha só após o efeito confirmado.

## DoD

- [x] `grant_aplica_uma_vez_por_chave`: a segunda aplicação da mesma chave devolve `Duplicate` e a mochila continua com uma linha.
- [x] `drain_falha_nao_marca_aplicado`: mochila cheia fecha a linha como `failed` e não grava o item.
- [x] Nenhuma instrução de `repo/delivery.rs` ou `repo/pg.rs` cita o schema `portal`; o dreno escreve `ops` e `game`.
- [x] `fila_vazia_nao_falha`, `drain_processa_pendente_e_reentrega_nao_duplica` e `drain_falha_nao_marca_aplicado` cobrem os três casos.

**Nota de execução:** o dreno **não** escreve `ops.idempotency_record`, ao contrário do que o texto
original sugeria: `wyd_game` não tem privilégio nela (`concessao-de-grant.md` §1) e a chave idempotente
é a da própria `ops.delivery_queue`. A forma mais recente da spec prevaleceu.

## Fora de escopo

Não definir frequência de drenagem, tamanho de lote ou exactly-once; a garantia é efeito único por chave.

## Risco

A ordem entre marcar idempotência e aplicar efeito é uma decisão de transação; o DDL e o teste devem fixá-la.

## Depende de

WYDDB-012, WYDDB-017.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Teste de sistema da fila (`tests/sistema/repo_casos.rs`) e página `src/repo/delivery.md`. Executado em
2026-12-02.
