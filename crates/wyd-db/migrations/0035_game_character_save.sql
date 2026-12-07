-- 0035_game_character_save: versão otimista e posição durável do personagem.
--
-- Decisão do dono em 2026-12-02 (opção A do questionário de save): a versão otimista é coluna própria
-- (`version`) com CAS na escrita, e a posição atual chega como `pos_x`/`pos_y` nesta mesma migration.
-- Ver `planejamento-0.1.0/wyd-db/migrations/0035_game_character_save.md` §2.

-- migrate:up
ALTER TABLE game.character
    ADD COLUMN version BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN pos_x SMALLINT,
    ADD COLUMN pos_y SMALLINT,
    ADD CONSTRAINT ck_character_versao CHECK (version >= 0),
    -- Posição é um par: meia coordenada não representa lugar nenhum.
    ADD CONSTRAINT ck_character_posicao CHECK ((pos_x IS NULL) = (pos_y IS NULL)),
    ADD CONSTRAINT ck_character_posicao_faixa CHECK (
        pos_x IS NULL OR (pos_x >= 0 AND pos_y >= 0)
    );

-- migrate:down
-- Reversão exata: as constraints caem com as colunas que guardam.
ALTER TABLE game.character
    DROP CONSTRAINT ck_character_posicao_faixa,
    DROP CONSTRAINT ck_character_posicao,
    DROP CONSTRAINT ck_character_versao,
    DROP COLUMN pos_y,
    DROP COLUMN pos_x,
    DROP COLUMN version;
