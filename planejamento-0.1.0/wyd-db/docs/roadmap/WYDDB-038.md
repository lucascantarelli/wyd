# WYDDB-038 — escrever 0008 a 0012 do estado de jogo

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 7 — migrations e evolução de schema


## Contexto

O estado de jogo restante e a entrega completam o schema quente; a fila `delivery_queue` é a ponte de escrita do portal.

## Entregável

Escrever `0008`–`0012` conforme `plano-migrations.md` §3, com tabelas, constraints, índices e a fila de entrega; `down` espelhado.

## DoD

- [x] Os cinco arquivos aplicam depois do corte vertical.
- [x] `ops.delivery_queue` existe com a chave de idempotência definida no DDL.
- [x] O contrato não encontra FK para arquivo posterior.
- [x] As páginas `migrations/0008`–`0012` existem.

## Fora de escopo

Não implementar consumidor, save ou grants; são das issues 17–20.

## Risco

Uma tabela sem DDL confirmado não entra; a issue deve declarar a lacuna em vez de inventar coluna.

## Depende de

WYDDB-037.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`V` **`cargo test --test reversibilidade_pg`: 3 passed; 0 failed** (2026-12-02) contra **PostgreSQL
17.12 real**: `ciclo_up_down_up_em_pg17` aplica os 28 `up` na ordem (0008–0012 inclusive, depois de
0003–0007) e reverte os 28 `down` sem resíduo. O mesmo alvo grava dado real em tabelas de jogo antes
da reversão, provando que o `down` não depende de tabela vazia.

`V` **`cargo test --test sistema_pg`: 15 passed; 0 failed** (2026-12-02), com o teste nomeado
`delivery_queue_rejeita_chave_de_idempotencia_repetida`: a primeira linha `kind = 'gold'` entra e a
segunda, com o mesmo `idempotency_key`, falha em `uq_delivery_queue_idem` com SQLSTATE `23505`,
deixando uma única linha. `V` **`cargo test --test contrato_migrations`: 9 passed**, com
`cap03_fk_futura_reprova` e `serie_viva_respeita_a_forma_com_contiguidade_pendente`. As páginas
`migrations/0008_game_skills.md` a `0012_ops_delivery.md` existem e citam seus `.sql` em
`crates/wyd-db/migrations/`.
