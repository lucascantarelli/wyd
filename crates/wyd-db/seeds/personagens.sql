-- SEED: equipe oficial de testes + matriz de combinações. Fora da série de migrations.
--
-- Fonte única: as contas de `WYD_ADMIN_ACCOUNTS` (`staff.sql`).
--   * `admin1`..`admin5`: 10 personagens oficiais (vaga 0 Mortal, vaga 1 Arch do mesmo nome,
--     ligado por `arch_of_id`); vagas 2 e 3 livres para `CreateCharacter`.
--   * `admin7`..`admin30`: 24 combos (4 classes × 2 tiers × 3 linhagens) × 2 builds
--     (vaga 0 físico, vaga 1 mágico) = 48 personagens; `arch_of_id` nulo.
--   * `admin6`: sem personagem (âncora de fixtures).
-- Este arquivo depende de `staff.sql`, `conteudo.sql` e `portal.sql`.
-- Idempotente: personagem por (conta, vaga, nome); filhos por PK/ON CONFLICT e recriação
-- das linhas que pertencem a estes personagens.
\getenv admin_accounts WYD_ADMIN_ACCOUNTS
\set login_account admin6

CREATE TEMP TABLE seed_staff (ordem SMALLINT PRIMARY KEY, login TEXT NOT NULL);
INSERT INTO seed_staff
SELECT ordem::SMALLINT, login
  FROM jsonb_array_elements_text(:'admin_accounts'::JSONB)
       WITH ORDINALITY AS t(login, ordem);

-- Aposenta fixtures antigas e libera as vagas oficiais.
UPDATE game.character c
   SET deleted_at = now()
  FROM game.account a, seed_staff s
 WHERE c.account_id = a.id AND a.login = s.login AND c.deleted_at IS NULL
   AND c.name IN ('[GM] Artur', '[GM] Selene', '[GM] Brutus', '[GM] Diana',
                  '[GM] Merlin', 'Guardião', 'AutoTeste', 'CriadoCPS');
UPDATE game.character c
   SET deleted_at = now()
  FROM game.account a
 WHERE c.account_id = a.id AND a.login = :'login_account' AND c.deleted_at IS NULL
   AND c.name IN ('Aprendiz', 'Cavaleiro', 'Feiticeira', 'Caçadora');

DELETE FROM game.guild_member gm
 USING game.character c
 WHERE gm.character_id = c.id
   AND c.deleted_at IS NOT NULL;

CREATE TEMP TABLE seed_personagem (
    nome TEXT NOT NULL,
    login TEXT NOT NULL,
    slot SMALLINT NOT NULL,
    class SMALLINT NOT NULL,
    tier TEXT NOT NULL,
    build TEXT NOT NULL,
    oficial BOOLEAN NOT NULL,
    level INTEGER NOT NULL,
    exp BIGINT NOT NULL,
    coin BIGINT NOT NULL,
    lineage TEXT NOT NULL,
    character_id BIGINT,
    PRIMARY KEY (login, slot)
);

-- 1. 10 personagens oficiais (vaga 0 Mortal, vaga 1 Arch), com build definida para §4.1.
INSERT INTO seed_personagem
    (nome, login, slot, class, tier, build, oficial, level, exp, coin, lineage)
VALUES
    ('Aegis',   (SELECT login FROM seed_staff WHERE ordem = 1), 0, 0::SMALLINT, 'mortal', 'fis', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'magic_sword'),
    ('Aegis',   (SELECT login FROM seed_staff WHERE ordem = 1), 1, 0::SMALLINT, 'arch',   'fis', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'faith'),
    ('Sylph',   (SELECT login FROM seed_staff WHERE ordem = 2), 0, 1::SMALLINT, 'mortal', 'mag', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'black_magic'),
    ('Sylph',   (SELECT login FROM seed_staff WHERE ordem = 2), 1, 1::SMALLINT, 'arch',   'mag', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'white_magic'),
    ('Fenrir',  (SELECT login FROM seed_staff WHERE ordem = 3), 0, 2::SMALLINT, 'mortal', 'fis', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'nature'),
    ('Fenrir',  (SELECT login FROM seed_staff WHERE ordem = 3), 1, 2::SMALLINT, 'arch',   'mag', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'evocation'),
    ('Artemis', (SELECT login FROM seed_staff WHERE ordem = 4), 0, 3::SMALLINT, 'mortal', 'fis', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'survival'),
    ('Artemis', (SELECT login FROM seed_staff WHERE ordem = 4), 1, 3::SMALLINT, 'arch',   'mag', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'capture'),
    ('Hercules',(SELECT login FROM seed_staff WHERE ordem = 5), 0, 0::SMALLINT, 'mortal', 'mag', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'special_magic'),
    ('Hercules',(SELECT login FROM seed_staff WHERE ordem = 5), 1, 0::SMALLINT, 'arch',   'fis', TRUE, 400, 4000000000::BIGINT, 1000000000::BIGINT, 'trade');

-- 2. Matriz: 24 combos × 2 builds (vaga 0 físico, vaga 1 mágico) em admin7..admin30.
-- Nomes: 5 letras da linhagem + _M/_A + _Fis/_Mag (máximo 11 bytes CP1252).
INSERT INTO seed_personagem
    (nome, login, slot, class, tier, build, oficial, level, exp, coin, lineage)
SELECT
    CASE sp.lineage
      WHEN 'faith' THEN 'Faith' WHEN 'trans' THEN 'Trans' WHEN 'magic_sword' THEN 'Magic'
      WHEN 'white_magic' THEN 'White' WHEN 'black_magic' THEN 'Black' WHEN 'special_magic' THEN 'Specl'
      WHEN 'elemental' THEN 'Eleme' WHEN 'evocation' THEN 'Evoca' WHEN 'nature' THEN 'Natur'
      WHEN 'survival' THEN 'Survi' WHEN 'trade' THEN 'Trade' ELSE 'Captu' END
    || CASE sp.tier WHEN 'mortal' THEN '_M' ELSE '_A' END
    || CASE b.slot WHEN 0 THEN '_Fis' ELSE '_Mag' END,
    sp.login, b.slot, sp.class, sp.tier, b.build, FALSE, 400,
    4000000000::BIGINT, 1000000000::BIGINT, sp.lineage
  FROM (VALUES
    ('admin7',  0::SMALLINT, 'faith', 'mortal'), ('admin8',  0, 'trans', 'mortal'),
    ('admin9',  0, 'magic_sword', 'mortal'),     ('admin10', 0, 'faith', 'arch'),
    ('admin11', 0, 'trans', 'arch'),              ('admin12', 0, 'magic_sword', 'arch'),
    ('admin13', 1::SMALLINT, 'white_magic', 'mortal'), ('admin14', 1, 'black_magic', 'mortal'),
    ('admin15', 1, 'special_magic', 'mortal'),   ('admin16', 1, 'white_magic', 'arch'),
    ('admin17', 1, 'black_magic', 'arch'),        ('admin18', 1, 'special_magic', 'arch'),
    ('admin19', 2::SMALLINT, 'elemental', 'mortal'), ('admin20', 2, 'evocation', 'mortal'),
    ('admin21', 2, 'nature', 'mortal'),           ('admin22', 2, 'elemental', 'arch'),
    ('admin23', 2, 'evocation', 'arch'),          ('admin24', 2, 'nature', 'arch'),
    ('admin25', 3::SMALLINT, 'survival', 'mortal'), ('admin26', 3, 'trade', 'mortal'),
    ('admin27', 3, 'capture', 'mortal'),          ('admin28', 3, 'survival', 'arch'),
    ('admin29', 3, 'trade', 'arch'),              ('admin30', 3, 'capture', 'arch')
  ) AS sp(login, class, lineage, tier)
  CROSS JOIN (VALUES (0::SMALLINT, 'fis'), (1::SMALLINT, 'mag')) AS b(slot, build);

-- 3. Personagens: vaga 0 primeiro (sem arch_of_id); vaga 1 depois (Arch oficial acha o Mortal).
INSERT INTO game.character
    (account_id, slot, name, class, tier, level, exp, coin, magic,
     learned_skill_mask, content_version)
SELECT a.id, sp.slot, sp.nome, sp.class, sp.tier, sp.level, sp.exp, sp.coin,
       CASE WHEN sp.class IN (1, 2) THEN 1000 ELSE 0 END, 0,
       (SELECT max(id) FROM content.content_version)
  FROM seed_personagem sp
  JOIN game.account a ON a.login_fold = lower(sp.login)
 WHERE sp.slot = 0
ON CONFLICT DO NOTHING;

INSERT INTO game.character
    (account_id, slot, name, class, tier, level, exp, coin, magic,
     learned_skill_mask, content_version, arch_of_id)
SELECT a.id, sp.slot, sp.nome, sp.class, sp.tier, sp.level, sp.exp, sp.coin,
       CASE WHEN sp.class IN (1, 2) THEN 1000 ELSE 0 END, 0,
       (SELECT max(id) FROM content.content_version),
       CASE WHEN sp.oficial THEN m.id ELSE NULL END
  FROM seed_personagem sp
  JOIN game.account a ON a.login_fold = lower(sp.login)
  LEFT JOIN game.character m
    ON sp.oficial AND m.account_id = a.id AND m.slot = 0 AND m.deleted_at IS NULL
 WHERE sp.slot = 1
ON CONFLICT DO NOTHING;

UPDATE seed_personagem sp
   SET character_id = c.id
  FROM game.character c
  JOIN game.account a ON a.id = c.account_id
 WHERE a.login_fold = lower(sp.login) AND c.slot = sp.slot AND c.name = sp.nome
   AND c.deleted_at IS NULL;

-- 4. Pontos: score_bonus 3360/5058 e skill_bonus 897/1009 (já descontadas as Sephira).
UPDATE game.character c
   SET coin = sp.coin,
       magic = CASE WHEN sp.class IN (1, 2) THEN 1000 ELSE 0 END,
       score_bonus = CASE WHEN sp.tier = 'mortal' THEN 3360 ELSE 5058 END,
       special_bonus = 0,
       skill_bonus = CASE WHEN sp.tier = 'mortal' THEN 897 ELSE 1009 END
  FROM seed_personagem sp
 WHERE c.id = sp.character_id;

-- 5. Score-base oficial: AC 4, dano 5, atributos iniciais da classe, sem pontos gastos.
INSERT INTO game.character_scores
    (character_id, base_ac, base_damage, base_attack_run, base_direction, base_chaos_rate,
     base_str, base_int, base_dex, base_con,
     current_ac, current_damage, current_attack_run, current_direction, current_chaos_rate,
     current_str, current_int, current_dex, current_con)
SELECT sp.character_id,
       a.ac, a.damage, a.attack_run, a.direction, a.chaos,
       a.forca, a.inteligencia, a.destreza, a.constituicao,
       a.ac, a.damage, a.attack_run, a.direction, a.chaos,
       a.forca, a.inteligencia, a.destreza, a.constituicao
  FROM seed_personagem sp
  CROSS JOIN LATERAL (
    SELECT 4 AS ac, 5 AS damage, 82::SMALLINT AS attack_run,
           204::SMALLINT AS direction, 75::SMALLINT AS chaos,
           CASE sp.class WHEN 0 THEN 8 WHEN 1 THEN 5 WHEN 2 THEN 6 ELSE 8 END::SMALLINT AS forca,
           CASE sp.class WHEN 0 THEN 4 WHEN 1 THEN 8 WHEN 2 THEN 6 ELSE 9 END::SMALLINT AS inteligencia,
           CASE sp.class WHEN 0 THEN 7 WHEN 1 THEN 5 WHEN 2 THEN 9 ELSE 13 END::SMALLINT AS destreza,
           CASE sp.class WHEN 0 THEN 6 WHEN 1 THEN 5 WHEN 2 THEN 5 ELSE 6 END::SMALLINT AS constituicao
  ) a
 WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id) DO UPDATE SET
    base_ac = EXCLUDED.base_ac, base_damage = EXCLUDED.base_damage,
    base_attack_run = EXCLUDED.base_attack_run, base_direction = EXCLUDED.base_direction,
    base_chaos_rate = EXCLUDED.base_chaos_rate,
    base_str = EXCLUDED.base_str, base_int = EXCLUDED.base_int,
    base_dex = EXCLUDED.base_dex, base_con = EXCLUDED.base_con,
    current_ac = EXCLUDED.current_ac, current_damage = EXCLUDED.current_damage,
    current_attack_run = EXCLUDED.current_attack_run, current_direction = EXCLUDED.current_direction,
    current_chaos_rate = EXCLUDED.current_chaos_rate,
    current_str = EXCLUDED.current_str, current_int = EXCLUDED.current_int,
    current_dex = EXCLUDED.current_dex, current_con = EXCLUDED.current_con;

-- HP/MP correntes com as peças 633 +9 (BASE_GetCurrentScore: 2 × base + 38%).
INSERT INTO game.character_status
    (character_id, hp, mp, hp_max, mp_max, pvp_points,
     regen_hp, regen_mp, resist_fire, resist_ice, resist_thunder, resist_magic)
SELECT sp.character_id, a.hp, a.mp, a.hp, a.mp, 500, 10, 10, 50, 50, 50, 50
  FROM seed_personagem sp
  CROSS JOIN LATERAL (
    SELECT CASE sp.class WHEN 0 THEN 3532 WHEN 1 THEN 1269 WHEN 2 THEN 1297 ELSE 2415 END AS hp,
           CASE sp.class WHEN 0 THEN 1228 WHEN 1 THEN 3491 WHEN 2 THEN 2359 ELSE 1269 END AS mp
  ) a
 WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id) DO UPDATE SET
    hp = EXCLUDED.hp, mp = EXCLUDED.mp, hp_max = EXCLUDED.hp_max, mp_max = EXCLUDED.mp_max,
    pvp_points = EXCLUDED.pvp_points, regen_hp = EXCLUDED.regen_hp, regen_mp = EXCLUDED.regen_mp,
    resist_fire = EXCLUDED.resist_fire, resist_ice = EXCLUDED.resist_ice,
    resist_thunder = EXCLUDED.resist_thunder, resist_magic = EXCLUDED.resist_magic;

INSERT INTO game.character_special (character_id, special_1, special_2, special_3, special_4)
SELECT sp.character_id, 0, 0, 0, 0
  FROM seed_personagem sp WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id) DO UPDATE SET
    special_1 = 0, special_2 = 0, special_3 = 0, special_4 = 0;

INSERT INTO game.character_short_skill (character_id, slot_1, slot_2, slot_3, slot_4)
SELECT sp.character_id,
       CASE sp.class WHEN 0 THEN 1 WHEN 1 THEN 27 WHEN 2 THEN 48 ELSE 24 END,
       CASE sp.class WHEN 0 THEN 5 WHEN 1 THEN 29 WHEN 2 THEN 49 ELSE 72 END,
       CASE sp.class WHEN 0 THEN 8 WHEN 1 THEN 32 WHEN 2 THEN 53 ELSE 80 END,
       CASE sp.class WHEN 0 THEN 12 WHEN 1 THEN 33 WHEN 2 THEN 56 ELSE 81 END
  FROM seed_personagem sp WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id) DO UPDATE SET
    slot_1 = EXCLUDED.slot_1, slot_2 = EXCLUDED.slot_2,
    slot_3 = EXCLUDED.slot_3, slot_4 = EXCLUDED.slot_4;

-- 6. Skills: apenas as 7 Sephira (Mortal inclui 102; Arch só 6). Linhagem principal só.
DELETE FROM game.character_skill cs USING seed_personagem sp
 WHERE cs.character_id = sp.character_id AND sp.character_id IS NOT NULL;

INSERT INTO game.character_skill (character_id, skill_index, mastery)
SELECT sp.character_id, idx.skill_index, 300::SMALLINT
  FROM seed_personagem sp
  CROSS JOIN LATERAL unnest(
    CASE WHEN sp.tier = 'mortal'
         THEN ARRAY[97, 98, 99, 100, 101, 102, 241]
         ELSE ARRAY[97, 98, 99, 100, 101, 241] END
  ) AS idx(skill_index)
  JOIN content.skill_catalog s ON s.skill_index = idx.skill_index AND s.enabled
 WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id, skill_index) DO UPDATE SET mastery = EXCLUDED.mastery;

DELETE FROM game.character_learned_skill cls USING seed_personagem sp
 WHERE cls.character_id = sp.character_id AND sp.character_id IS NOT NULL;

INSERT INTO game.character_learned_skill (character_id, category, mask)
SELECT sp.character_id, cat::SMALLINT, m.mascara
  FROM seed_personagem sp
  CROSS JOIN generate_series(0, 3) AS cat
  CROSS JOIN LATERAL (
    SELECT COALESCE(bit_or(1::BIGINT << (s.skill_index % 24)), 0)::SMALLINT AS mascara
      FROM content.skill_catalog s
     WHERE s.skill_index = ANY (
       CASE WHEN sp.tier = 'mortal'
            THEN ARRAY[97, 98, 99, 100, 101, 102, 241]
            ELSE ARRAY[97, 98, 99, 100, 101, 241] END)
  ) m
 WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id, category) DO UPDATE SET mask = EXCLUDED.mask;

UPDATE game.character c
   SET learned_skill_mask = m.mascara
  FROM seed_personagem sp
  CROSS JOIN LATERAL (
    SELECT COALESCE(bit_or(1::BIGINT << (s.skill_index % 24)), 0) AS mascara
      FROM content.skill_catalog s
     WHERE s.skill_index = ANY (
       CASE WHEN sp.tier = 'mortal'
            THEN ARRAY[97, 98, 99, 100, 101, 102, 241]
            ELSE ARRAY[97, 98, 99, 100, 101, 241] END)
  ) m
 WHERE c.id = sp.character_id;

DELETE FROM game.character_lineage cl USING seed_personagem sp
 WHERE cl.character_id = sp.character_id AND sp.character_id IS NOT NULL;

INSERT INTO game.character_lineage (character_id, lineage_code, mastery)
SELECT sp.character_id, sp.lineage, 300::SMALLINT
  FROM seed_personagem sp WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id, lineage_code) DO NOTHING;

-- 7. Efeitos ativos de teste: 1 e 2 em todos; 3 expirado só em Aegis Mortal.
DELETE FROM game.character_affect ca USING seed_personagem sp
 WHERE ca.character_id = sp.character_id AND sp.character_id IS NOT NULL;

INSERT INTO game.character_affect (character_id, affect_type, value, level, remaining_ticks)
SELECT sp.character_id, v.affect_type, v.value, 400, v.remaining_ticks
  FROM seed_personagem sp
  CROSS JOIN (VALUES
    (1::SMALLINT, 20::SMALLINT, 3600::BIGINT),
    (2::SMALLINT, 15::SMALLINT, 3600::BIGINT),
    (3::SMALLINT, 10::SMALLINT, 0::BIGINT)
  ) AS v(affect_type, value, remaining_ticks)
 WHERE sp.character_id IS NOT NULL
   AND (v.affect_type <> 3 OR (sp.nome = 'Aegis' AND sp.slot = 0 AND sp.oficial))
ON CONFLICT (character_id, affect_type) DO NOTHING;

INSERT INTO game.character_chaos (character_id, cp)
SELECT sp.character_id, 0
  FROM seed_personagem sp WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id) DO UPDATE SET cp = 0;

-- 8. Equipamento (slots 0..15; mochila 16..79 vazia).
-- Adicionais §4.1 por classe/tier/build: pares (efeito, valor) empacotados em i32.
CREATE OR REPLACE FUNCTION pg_temp.adicionais_do_equipamento(
    classe SMALLINT, tier TEXT, build TEXT, slot SMALLINT
) RETURNS INTEGER LANGUAGE sql IMMUTABLE AS $fn$
  SELECT CASE
    WHEN slot = 0 THEN 0
    WHEN slot = 1 THEN CASE WHEN build = 'fis' THEN (2 | (30 << 8) | (3 << 16) | (30 << 24))
                            ELSE (3 | (30 << 8) | (60 << 16) | (10 << 24)) END
    WHEN slot IN (2, 3) THEN CASE
      WHEN build = 'fis' AND tier = 'arch' THEN (2 | (42 << 8) | (71 << 16) | (90 << 24))
      WHEN build = 'fis' THEN (2 | (30 << 8) | (71 << 16) | (70 << 24))
      WHEN tier = 'arch' THEN (60 | (14 << 8) | (3 << 16) | (70 << 24))
      ELSE (3 | (30 << 8) | (60 << 16) | (10 << 24)) END
    WHEN slot = 4 THEN CASE
      WHEN build = 'fis' AND tier = 'arch' THEN (2 | (42 << 8) | (3 << 16) | (70 << 24))
      WHEN build = 'fis' THEN (2 | (30 << 8) | (3 << 16) | (30 << 24))
      WHEN tier = 'arch' THEN (60 | (14 << 8) | (3 << 16) | (70 << 24))
      ELSE (3 | (30 << 8) | (60 << 16) | (10 << 24)) END
    WHEN slot = 5 THEN CASE
      WHEN build = 'fis' AND tier = 'arch' THEN (2 | (42 << 8) | (74 << 16) | (18 << 24))
      WHEN build = 'fis' THEN (2 | (30 << 8) | (74 << 16) | (18 << 24))
      WHEN tier = 'arch' THEN (60 | (14 << 8) | (3 << 16) | (70 << 24))
      ELSE (3 | (30 << 8) | (60 << 16) | (10 << 24)) END
    WHEN slot IN (6, 7) THEN CASE
      WHEN build = 'fis' AND tier = 'arch' THEN (2 | (81 << 8) | (71 << 16) | (90 << 24))
      WHEN build = 'fis' THEN (2 | (81 << 8))
      WHEN tier = 'arch' THEN (60 | (36 << 8))
      ELSE (60 | (32 << 8)) END
    WHEN slot = 10 THEN (69 | (20 << 8))
    WHEN slot = 11 THEN (70 | (20 << 8))
    WHEN slot = 13 THEN (2 | (30 << 8))
    ELSE 0 END
$fn$;

DELETE FROM game.character_item i USING seed_personagem sp
 WHERE i.character_id = sp.character_id AND sp.character_id IS NOT NULL
   AND i.slot BETWEEN 0 AND 79;

INSERT INTO game.character_item
    (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
SELECT sp.character_id, v.slot,
       CASE v.slot
         WHEN 0 THEN CASE sp.class WHEN 0 THEN 1 WHEN 1 THEN 11 WHEN 2 THEN 21 ELSE 31 END
                    + CASE WHEN sp.tier = 'arch' THEN 5 ELSE 0 END
         WHEN 1 THEN CASE sp.class WHEN 0 THEN 3801 WHEN 1 THEN 3821 WHEN 2 THEN 3841 ELSE 3861 END
         WHEN 2 THEN CASE WHEN sp.tier = 'arch' THEN CASE sp.class WHEN 0 THEN 1221 WHEN 1 THEN 1356 WHEN 2 THEN 1515 ELSE 1656 END
                          ELSE CASE sp.class WHEN 0 THEN 3802 WHEN 1 THEN 3822 WHEN 2 THEN 3842 ELSE 3862 END END
         WHEN 3 THEN CASE WHEN sp.tier = 'arch' THEN CASE sp.class WHEN 0 THEN 1222 WHEN 1 THEN 1357 WHEN 2 THEN 1516 ELSE 1657 END
                          ELSE CASE sp.class WHEN 0 THEN 3803 WHEN 1 THEN 3823 WHEN 2 THEN 3843 ELSE 3863 END END
         WHEN 4 THEN CASE WHEN sp.tier = 'arch' THEN CASE sp.class WHEN 0 THEN 1223 WHEN 1 THEN 1358 WHEN 2 THEN 1517 ELSE 1658 END
                          ELSE CASE sp.class WHEN 0 THEN 3804 WHEN 1 THEN 3824 WHEN 2 THEN 3844 ELSE 3864 END END
         WHEN 5 THEN CASE WHEN sp.tier = 'arch' THEN CASE sp.class WHEN 0 THEN 1224 WHEN 1 THEN 1359 WHEN 2 THEN 1518 ELSE 1659 END
                          ELSE CASE sp.class WHEN 0 THEN 3805 WHEN 1 THEN 3825 WHEN 2 THEN 3845 ELSE 3865 END END
         WHEN 6 THEN CASE WHEN sp.tier = 'arch' THEN CASE WHEN sp.class = 0 THEN 2734 ELSE 2898 END
                          WHEN sp.class = 0 THEN 3604 WHEN sp.class = 1 THEN 3728
                          WHEN sp.class = 2 THEN 3764 ELSE 3624 END
         WHEN 7 THEN CASE WHEN sp.class = 0 AND sp.tier = 'arch' THEN 2734 ELSE 3604 END
         WHEN 8 THEN 591 WHEN 9 THEN 570 WHEN 10 THEN 633 WHEN 11 THEN 633
         WHEN 12 THEN 508 WHEN 13 THEN 769
         WHEN 14 THEN CASE WHEN sp.login = (SELECT login FROM seed_staff WHERE ordem = 1)
                                AND sp.slot = 0 AND sp.oficial THEN 3988
                           WHEN sp.class IN (1, 2) THEN 3991 ELSE 3990 END
         WHEN 15 THEN 1771
       END,
       1,
       CASE
         WHEN v.slot BETWEEN 1 AND 7 AND NOT (sp.tier = 'arch' AND v.slot = 1) THEN 11
         WHEN v.slot IN (8, 15) THEN 11
         WHEN v.slot IN (9, 10, 11, 12) THEN 9
         ELSE 0 END,
       CASE WHEN v.slot BETWEEN 1 AND 7 AND NOT (sp.tier = 'arch' AND v.slot = 1)
             THEN TRUE ELSE FALSE END,
       CASE WHEN v.slot BETWEEN 1 AND 7 AND NOT (sp.tier = 'arch' AND v.slot = 1)
             THEN 4 ELSE 0 END,
       CASE WHEN v.slot BETWEEN 1 AND 7 AND NOT (sp.tier = 'arch' AND v.slot = 1)
             THEN 10 ELSE 0 END,
       pg_temp.adicionais_do_equipamento(sp.class, sp.tier, sp.build, v.slot::SMALLINT)
  FROM seed_personagem sp
  CROSS JOIN generate_series(0, 15) AS v(slot)
 WHERE sp.character_id IS NOT NULL
   AND NOT (v.slot = 7 AND sp.class <> 0)
   AND NOT (v.slot = 1 AND sp.tier = 'arch')
ON CONFLICT (character_id, slot) DO UPDATE SET
    item_index = EXCLUDED.item_index, qty = EXCLUDED.qty, refine = EXCLUDED.refine,
    ancient = EXCLUDED.ancient, gem_effect = EXCLUDED.gem_effect,
    gem_value = EXCLUDED.gem_value, flags = EXCLUDED.flags;

DELETE FROM game.refine_pity rp USING seed_personagem sp
 WHERE rp.character_id = sp.character_id AND sp.character_id IS NOT NULL;

INSERT INTO game.refine_pity (character_id, slot, pity)
SELECT sp.character_id, v.slot, 3::SMALLINT
  FROM seed_personagem sp
  CROSS JOIN (VALUES (1::SMALLINT),(2),(3),(4),(5),(6),(7),(8),(15)) AS v(slot)
 WHERE sp.character_id IS NOT NULL
   AND NOT (v.slot = 7 AND sp.class <> 0)
   AND NOT (v.slot = 1 AND sp.tier = 'arch')
ON CONFLICT (character_id, slot) DO NOTHING;

-- 9. Baú das contas admin: 12 slots (consumíveis, montarias, pedras 633 +9 e materiais).
DELETE FROM game.vault_item v USING seed_staff s, game.account a
 WHERE v.account_id = a.id AND a.login_fold = lower(s.login);

INSERT INTO game.vault_item
    (account_id, slot, item_index, qty, flags, refine)
SELECT a.id, v.slot, v.item_index, v.qty, v.flags, v.refine
  FROM seed_staff s
  JOIN game.account a ON a.login_fold = lower(s.login)
  CROSS JOIN (VALUES
    (0::SMALLINT, 401, 200, 0, 0), (1::SMALLINT, 408, 200, 0, 0),
    (2::SMALLINT, 405, 200, 0, 0), (3::SMALLINT, 2961, 1, 0, 0),
    (4::SMALLINT, 2328, 1, 0, 0),  (5::SMALLINT, 633, 1, 5189, 9),
    (6::SMALLINT, 633, 1, 5190, 9), (7::SMALLINT, 428, 200, 0, 0),
    (8::SMALLINT, 2960, 1, 0, 0),  (9::SMALLINT, 2326, 1, 0, 0),
    (10::SMALLINT, 3315, 5, 0, 0), (11::SMALLINT, 3383, 5, 0, 0)
  ) AS v(slot, item_index, qty, flags, refine)
ON CONFLICT (account_id, slot) DO NOTHING;

-- 10. Guildas: 4 guildas, 8 relações e torres 1/2.
INSERT INTO game.guild (name)
VALUES ('[GM] Staff'), ('Guardiões'), ('Mercadores'), ('Forasteiros')
ON CONFLICT (name_fold) DO NOTHING;

DELETE FROM game.guild_member gm USING seed_personagem sp
 WHERE gm.character_id = sp.character_id AND sp.character_id IS NOT NULL;

INSERT INTO game.guild_member (guild_id, character_id, role, joined_at)
SELECT g.id, sp.character_id,
       CASE
         WHEN sp.oficial AND sp.slot = 0
              AND sp.login = (SELECT login FROM seed_staff WHERE ordem = 1) THEN 'leader'
         WHEN sp.oficial AND sp.slot = 0 THEN 'member'
         WHEN sp.oficial AND sp.slot = 1 THEN 'sub_leader'
         WHEN NOT sp.oficial AND sp.slot = 0 AND sp.login = 'admin7' THEN 'leader'
         WHEN NOT sp.oficial AND sp.slot = 1 AND sp.login = 'admin7' THEN 'leader'
         ELSE 'member' END,
       TIMESTAMPTZ '2026-11-01 12:00+00'
  FROM seed_personagem sp
  JOIN game.guild g ON g.name = CASE
      WHEN sp.oficial THEN CASE WHEN sp.slot = 0 THEN '[GM] Staff' ELSE 'Guardiões' END
      ELSE CASE WHEN sp.slot = 0 THEN 'Mercadores' ELSE 'Forasteiros' END END
 WHERE sp.character_id IS NOT NULL
ON CONFLICT (guild_id, character_id) DO NOTHING;

INSERT INTO game.guild_relation (guild_id, target_guild_id, kind)
SELECT g.id, t.id, v.kind
  FROM (VALUES
    ('[GM] Staff', 'Guardiões', 'ally'), ('Guardiões', '[GM] Staff', 'ally'),
    ('[GM] Staff', 'Mercadores', 'hostile'), ('Mercadores', '[GM] Staff', 'hostile'),
    ('Guardiões', 'Forasteiros', 'hostile'), ('Forasteiros', 'Guardiões', 'hostile'),
    ('Mercadores', 'Forasteiros', 'ally'), ('Forasteiros', 'Mercadores', 'ally')
  ) AS v(guild, target, kind)
  JOIN game.guild g ON g.name = v.guild
  JOIN game.guild t ON t.name = v.target
ON CONFLICT (guild_id, target_guild_id) DO NOTHING;

INSERT INTO game.guild_tower (id, owner_guild_id)
SELECT 1, g.id FROM game.guild g WHERE g.name = '[GM] Staff'
ON CONFLICT (id) DO NOTHING;

-- 11. Banner de home aponta para personagem oficial existente.
UPDATE portal.banner b
   SET featured_character_id = sp.character_id
  FROM seed_personagem sp
 WHERE (b.slot = 'home_hero' AND sp.nome = 'Aegis' AND sp.slot = 0 AND sp.oficial)
    OR (b.slot = 'home_side' AND sp.nome = 'Artemis' AND sp.slot = 1 AND sp.oficial);
