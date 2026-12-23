-- 0040_character_last_city: última cidade em que o servidor viu o personagem.
--
-- Decisão do dono em 2026-12-23 (D1=A, D2=A, D3=A, D4=A, D5=T1 do pacote
-- `decisoes-spawn-ultima-cidade.md`): guarda o ID da cidade (0–4) usada para escolher o ponto de
-- entrada em cena; NULL mantém `pos_x`/`pos_y` salvos até o primeiro passo/teleporte aceito
-- dentro de um `CityLimit`.

-- migrate:up
ALTER TABLE game.character
    ADD COLUMN last_city SMALLINT,
    ADD CONSTRAINT ck_character_last_city CHECK (
        last_city IS NULL OR last_city BETWEEN 0 AND 4
    );

-- migrate:down
ALTER TABLE game.character
    DROP CONSTRAINT ck_character_last_city,
    DROP COLUMN last_city;
