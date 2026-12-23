> Pergunta: "o que `game.item_price` guarda e por que `item_index` é a chave?"
> Público: Desenvolvedor do `wyd-db` e revisor de schema
> Dono: equipe do wyd-db

**Estado:** proposto. Forma decidida em 2026-12-22 (`planejamento-0.1.0/wyd-db/lacunas.md` §9.1): preço global por `item_index`.
Até a execução da `0040`, a forma vigente é a de `0011`, com PK `(item_index, npc_id)` e `wyd_admin`
só com `SELECT`/`UPDATE`.

## Papel

Override global de preço de compra e de venda de um item, um par por linha. O preço-base de catálogo
é `content.item_catalog.base_price`; a loja usa o override quando existe e o `base_price` quando não
(`G-08`). A primeira linha de override é criada pela rota admin `PUT /items/{item_index}/price`
(`planejamento-0.1.0/wyd-db/lacunas.md` §9.1.2), com `INSERT`.

## Colunas

| Coluna | Tipo | Nulo | Default | Observação |
|---|---|---|---|---|
| `item_index` | `INTEGER` | não | — | PK; índice de item do cliente |
| `buy_price` | `BIGINT` | não | `0` | preço de compra, `>= 0` |
| `sell_price` | `BIGINT` | não | `0` | preço de venda, `>= 0` |
| `created_at` | `TIMESTAMPTZ` | não | `now()` | criação da linha |
| `updated_at` | `TIMESTAMPTZ` | não | `now()` | mantido pelo trigger |

A `0040` retira `npc_id`; um item tem um preço global.

## Chave primária

`pk_item_price (item_index)` — um preço por item (`0040`). A PK composta `(item_index, npc_id)` de
`0011` sai junto com `npc_id`.

## FKs de saída e de entrada

- **Saída:** nenhuma.
- **Entrada:** nenhuma.
- **Sem FK para conteúdo:** `item_index` não aponta para `content.item_catalog` (`0014`), porque o
  arquivo de preço é anterior (`0011`).

## Unicidade

Só a PK.

## `CHECK`s

| Constraint | Recusa |
|---|---|
| `ck_item_price_compra` | preço de compra negativo |
| `ck_item_price_venda` | preço de venda negativo |

Não há `CHECK` de `sell_price <= buy_price`: a relação entre os dois é regra de economia, não de schema.

## Índices

Só o índice da PK; o `ix_item_price_npc (npc_id)` de `0011` sai na `0040` com a coluna `npc_id`.

Trigger `trg_item_price_set_updated_at`.

## Papéis

- **Escreve:** `wyd_game`.
- **Lê:** `wyd_game`, `wyd_read`.
- **Não lê:** `wyd_portal` (sem `USAGE` em `game`).
- **Administra:** `wyd_admin` — `SELECT`, `INSERT`, `UPDATE`; `SELECT`/`UPDATE` desde `0026` e
  `INSERT` concedido pela `0041` (pendente); sem `DELETE`.

## Migration

- **Forma vigente:** `migrations/0011_game_economy.md` — arquivo `0011_game_economy.sql`, com PK
  `(item_index, npc_id)`.
- **Forma decidida (pendente):** `0041_item_price_global` — PK `item_index`, remoção de `npc_id` e
  de `ix_item_price_npc`, e `GRANT INSERT` a `wyd_admin`; plano em `planejamento-0.1.0/wyd-db/lacunas.md` §9.1.
