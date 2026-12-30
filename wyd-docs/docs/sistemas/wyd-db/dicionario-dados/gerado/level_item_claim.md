> Pergunta: "o que `game.level_item_claim` registra e como impede repetir o prêmio de nível?"
> Público: Desenvolvedor do `wyd-db` e revisor de schema
> Dono: equipe do wyd-db

**Estado:** proposto.

## Papel

Marca que o personagem já recebeu a linha de `content.level_item` que define o prêmio de um nível
atravessado. É estado de jogador, escrito pelo servidor na mesma transação do save de recompensa: o
registro impede que repetir o save ou relogar no mesmo nível entregue o item de novo ou enfileire outra
cópia em `ops.delivery_queue`.

## Colunas

| Coluna | Tipo | Nulo | Default | Observação |
|---|---|---|---|---|
| `character_id` | `BIGINT` | não | — | personagem premiado; PK com `level_item_id` |
| `level_item_id` | `SMALLINT` | não | — | ordinal da linha em `content.level_item`; FK `RESTRICT` |
| `claimed_at` | `TIMESTAMPTZ` | não | `now()` | instante em que o prêmio foi reservado |

Sem `updated_at`: a linha nasce uma vez e não muda; o carimbo de entrega é `claimed_at`.

## Chave primária

`pk_level_item_claim (character_id, level_item_id)` — um personagem recebe cada linha de prêmio de nível
no máximo uma vez, mesmo que o save seja repetido.

## FKs de saída e de entrada

- **Saída, `CASCADE` (1 FK):** `fk_level_item_claim_character`: `character_id → game.character (id)`,
  `ON UPDATE NO ACTION`, `ON DELETE CASCADE` — a marca pertence ao personagem e some com ele.
- **Saída, `RESTRICT` (1 FK):** `fk_level_item_claim_nivel`: `level_item_id → content.level_item
  (ordinal)`, `ON UPDATE NO ACTION`, `ON DELETE RESTRICT` — apagar linha de prêmio com marca viva falha
  alto, em vez de permitir nova entrega do mesmo nível depois.
- **Entrada:** nenhuma.

## Unicidade

Só a PK: `(character_id, level_item_id)` já é a chave de idempotência da entrega.

## `CHECK`s

Nenhum: os tipos, as FKs e a PK cobrem as invariantes da tabela.

## Índices

| Índice | Consulta que justifica |
|---|---|
| `ix_level_item_claim_nivel (level_item_id)` | lado filho da FK para `content.level_item`, fora do prefixo da PK (`P-15`); sustenta o `RESTRICT` e a pergunta "quem recebeu este prêmio" |

## Armadilha de leitura

A linha prova que o prêmio foi reservado, não que o item já está na mochila: quando todos os slots
`16..=79` estão ocupados, a mesma transação grava a linha na fila `ops.delivery_queue` e a aplicação
posterior cabe ao dreno. A ausência de linha para um nível atravessado indica prêmio ainda não
processado; não há histórico das tentativas em duplicidade, porque a PK as recusa.

## Papéis

- **Escreve:** `wyd_game` — `SELECT, INSERT, UPDATE, DELETE` herdados do default privilege de `game`
  (`0001_bootstrap.md` §7). A migração `0042` também concede `INSERT` em `ops.delivery_queue` ao
  `wyd_game` para o fallback da mochila cheia.
- **Leem:** `wyd_game`; o portal não tem `USAGE` em `game`.

## Migration

Forma (dona): `migrations/0042_level_item_claim.md` — arquivo `0042_level_item_claim.sql`.
