> Pergunta: "o que o arquivo `0042_level_item_claim.sql` acrescenta ao prêmio de nível e como eu reverto?"
> Público: desenvolvimento do servidor e do banco
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0042_level_item_claim.sql` (lido em 2026-12-30)
> Revisado em: 2026-12-30

**Estado:** aceito (2026-12-30), decisão de idempotência de `progressao.md` §6: cada
`content.level_item.ordinal` é entregue uma vez por personagem. Página escrita contra o `.sql`
real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0042` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0042_level_item_claim.sql` |
| Schema | `game` (cria `game.level_item_claim`) e `ops` (`GRANT` em `ops.delivery_queue`) |
| Posição | 42 de 43 (`V`) |
| Depende de | `0006` (`game.character`), `0012` (`ops.delivery_queue`) e `0016` (`content.level_item`) |
| É dependência de | nada na série (`0043` é independente) |
| Tabelas criadas | 1 (`game.level_item_claim`) |
| Índices criados | 1 (`ix_level_item_claim_nivel`) |
| `SCHEMA_VERSION` | `42` na aplicação; o topo atual da série é `43` (`0043`) |

## 2. O que o `up` acrescenta

```sql
CREATE TABLE game.level_item_claim (
    character_id  BIGINT NOT NULL,
    level_item_id SMALLINT NOT NULL,
    claimed_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT pk_level_item_claim PRIMARY KEY (character_id, level_item_id),
    CONSTRAINT fk_level_item_claim_character FOREIGN KEY (character_id)
        REFERENCES game.character (id) ON DELETE CASCADE ON UPDATE NO ACTION,
    CONSTRAINT fk_level_item_claim_nivel FOREIGN KEY (level_item_id)
        REFERENCES content.level_item (ordinal) ON DELETE RESTRICT ON UPDATE NO ACTION
);
CREATE INDEX ix_level_item_claim_nivel ON game.level_item_claim (level_item_id);
GRANT INSERT ON ops.delivery_queue TO wyd_game;
```

| Objeto | Papel |
|---|---|
| `game.level_item_claim` | marca `(character_id, level_item_id)` da reivindicação; a PK impede entrega duplicada em relogin ou repetição do mesmo save |
| `fk_level_item_claim_character` | apaga as reivindicações junto com o personagem (`ON DELETE CASCADE`) |
| `fk_level_item_claim_nivel` | exige que o `ordinal` exista em `content.level_item` (`ON DELETE RESTRICT`); a remoção de linha de conteúdo exige limpar as reivindicações antes |
| `ix_level_item_claim_nivel` | apoia a conferência por linha de conteúdo |
| `GRANT INSERT ON ops.delivery_queue` | permite ao papel `wyd_game` enfileirar o prêmio quando os 64 slots da mochila estão ocupados |

O `ON CONFLICT (character_id, level_item_id) DO NOTHING` da entrega usa a PK para tornar a
reivindicação atômica. A entrega do item e o enfileiramento acontecem na mesma transação do save de
recompensa; falha posterior desfaz a reivindicação e o item juntos.

## 3. O `down`

```sql
REVOKE INSERT ON ops.delivery_queue FROM wyd_game;
DROP TABLE game.level_item_claim;
```

O `down` remove a tabela, o índice e as constraints junto com ela e revoga o `INSERT` concedido ao
`wyd_game`. Reivindicações já feitas não são preservadas; um `up` posterior cria a tabela vazia e o
próximo save pode reivindicar os mesmos prêmios.

## 4. Verificação

- `cargo test -p wyd-db --test contrato` (série viva contígua de `0001` a `0043`,
  `SCHEMA_VERSION=43`).
- `cargo test -p wyd-db --test reversibilidade` (ciclo `up → down → up` da série em transação com
  `ROLLBACK` sobre base preparada).
- `cargo test -p wyd-server --features pg --test sistema level_item_pg` cobre entrega única, mochila
  cheia com fila, refino `EF_SANC` e repetição sem duplicar.
