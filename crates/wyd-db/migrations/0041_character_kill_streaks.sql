-- 0041_character_kill_streaks: streaks PvP persistidos (CurKill/TotKill).
--
-- A referência OpenWYD mantém `CurKill` e `TotKill` no personagem e os grava junto da morte;
-- aqui eles ficam no mesmo registro 1:1 de `game.character_chaos`, com os limites do
-- `MobName[13..15]` (`CurKill <= 200`, `TotKill <= 32767`).

-- migrate:up
ALTER TABLE game.character_chaos
    ADD COLUMN cur_kill SMALLINT NOT NULL DEFAULT 0,
    ADD COLUMN tot_kill INTEGER NOT NULL DEFAULT 0,
    ADD CONSTRAINT ck_character_chaos_cur_kill CHECK (cur_kill BETWEEN 0 AND 200),
    ADD CONSTRAINT ck_character_chaos_tot_kill CHECK (tot_kill BETWEEN 0 AND 32767);

-- migrate:down
ALTER TABLE game.character_chaos
    DROP CONSTRAINT ck_character_chaos_tot_kill,
    DROP CONSTRAINT ck_character_chaos_cur_kill,
    DROP COLUMN tot_kill,
    DROP COLUMN cur_kill;
