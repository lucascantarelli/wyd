-- 0042_level_item_claim: prêmio de nível entregue uma vez por personagem e linha de conteúdo.
--
-- A chave `(character_id, level_item_id)` garante a idempotência prevista em `progressao.md` §6:
-- relogar ou repetir o save no mesmo nível não duplica o item. O prêmio que não cabe na mochila
-- vai para `ops.delivery_queue`; por isso o papel do jogo recebe `INSERT` na fila.

-- migrate:up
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

-- migrate:down
REVOKE INSERT ON ops.delivery_queue FROM wyd_game;
DROP TABLE game.level_item_claim;
