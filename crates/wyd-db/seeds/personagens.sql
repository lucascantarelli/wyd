-- SEED: equipe oficial de testes. Fora da série de migrations.
--
-- Fonte única da equipe: as contas de `WYD_ADMIN_ACCOUNTS` (staff.sql). Cada conta
-- recebe dois personagens prontos e imutáveis para teste:
--   * vaga 0: Mortal nível 400, completo (equipamento/refino/gemas, todas as skills,
--     quests, linhagem e montarias na mochila);
--   * vaga 1: Arch nível 400 do mesmo mortal, completo e pronto para Celestial
--     (skills completas, refinos, itens e montarias);
--   * vagas 2 e 3: vazias, reservadas a `CreateCharacter` e progressão.
-- Os cinco corpos cobrem as quatro classes (TK, Foema, BeastMaster, Huntress) e o
-- quinto repete TK com outro conjunto de linhagens; as skills de todas as linhagens
-- entram nos GMs para cobrir o catálogo inteiro de skills.
-- A conta de desenvolvimento (`WYD_SERVER_LOGIN_USER`) fica SEM personagens: os
-- quatro personagens antigos (`Aprendiz`, `Cavaleiro`, `Feiticeira`, `Caçadora`) são
-- aposentados por soft-delete.
--
-- Idempotente: personagem por (conta, vaga, nome); filhos por PK/ON CONFLICT.
\getenv admin_accounts WYD_ADMIN_ACCOUNTS
\getenv login_account WYD_SERVER_LOGIN_USER

CREATE TEMP TABLE seed_staff (ordem SMALLINT PRIMARY KEY, login TEXT NOT NULL);
INSERT INTO seed_staff
SELECT ordem::SMALLINT, login
  FROM jsonb_array_elements_text(:'admin_accounts'::JSONB)
       WITH ORDINALITY AS t(login, ordem);

-- Aposenta fixtures antigas para liberar as vagas 0/1 e esvaziar a conta dev.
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

-- Remove vínculos de guilda das fixtures aposentadas: sem isso, a liderança antiga
-- continua ocupando `ux_guild_member_lider` e a inserção da equipe oficial falha.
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
    level INTEGER NOT NULL,
    exp BIGINT NOT NULL,
    coin BIGINT NOT NULL,
    mask BIGINT NOT NULL,
    lineage TEXT NOT NULL,
    character_id BIGINT,
    PRIMARY KEY (login, slot)
);

-- 1. Personagens oficiais: mortal (vaga 0) + arch (vaga 1) por conta admin.
-- O Arch compartilha o nome do Mortal e é ligado por `arch_of_id` (`classes.md` §4
-- e migration 0043). Por isso o Mortal entra primeiro, com `arch_of_id` nulo, e o
-- Arch entra depois resolvendo o id do Mortal da mesma conta.
INSERT INTO seed_personagem (nome, login, slot, class, tier, level, exp, coin, mask, lineage)
VALUES
    ('Aegis',   (SELECT login FROM seed_staff WHERE ordem = 1), 0, 0::SMALLINT, 'mortal', 400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'magic_sword'),
    ('Aegis',   (SELECT login FROM seed_staff WHERE ordem = 1), 1, 0::SMALLINT, 'arch',   400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'faith'),
    ('Sylph',   (SELECT login FROM seed_staff WHERE ordem = 2), 0, 1::SMALLINT, 'mortal', 400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'black_magic'),
    ('Sylph',   (SELECT login FROM seed_staff WHERE ordem = 2), 1, 1::SMALLINT, 'arch',   400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'white_magic'),
    ('Fenrir',  (SELECT login FROM seed_staff WHERE ordem = 3), 0, 2::SMALLINT, 'mortal', 400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'nature'),
    ('Fenrir',  (SELECT login FROM seed_staff WHERE ordem = 3), 1, 2::SMALLINT, 'arch',   400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'evocation'),
    ('Artemis', (SELECT login FROM seed_staff WHERE ordem = 4), 0, 3::SMALLINT, 'mortal', 400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'survival'),
    ('Artemis', (SELECT login FROM seed_staff WHERE ordem = 4), 1, 3::SMALLINT, 'arch',   400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'capture'),
    ('Hercules',(SELECT login FROM seed_staff WHERE ordem = 5), 0, 0::SMALLINT, 'mortal', 400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'special_magic'),
    ('Hercules',(SELECT login FROM seed_staff WHERE ordem = 5), 1, 0::SMALLINT, 'arch',   400, 4000000000::BIGINT, 1000000000::BIGINT, 4294967295::BIGINT, 'trade');

INSERT INTO game.character
    (account_id, slot, name, class, tier, level, exp, coin, magic,
     learned_skill_mask, content_version)
SELECT a.id, sp.slot, sp.nome, sp.class, sp.tier, sp.level, sp.exp, sp.coin,
       CASE WHEN sp.class IN (1, 2) THEN 1000 ELSE 0 END,
       sp.mask, (SELECT max(id) FROM content.content_version)
  FROM seed_personagem sp
  JOIN game.account a ON a.login = sp.login
 WHERE sp.slot = 0
ON CONFLICT DO NOTHING;

INSERT INTO game.character
    (account_id, slot, name, class, tier, level, exp, coin, magic,
     learned_skill_mask, content_version, arch_of_id)
SELECT a.id, sp.slot, sp.nome, sp.class, sp.tier, sp.level, sp.exp, sp.coin,
       CASE WHEN sp.class IN (1, 2) THEN 1000 ELSE 0 END,
       sp.mask, (SELECT max(id) FROM content.content_version), m.id
  FROM seed_personagem sp
  JOIN game.account a ON a.login = sp.login
  JOIN game.character m ON m.account_id = a.id AND m.slot = 0 AND m.deleted_at IS NULL
 WHERE sp.slot = 1
ON CONFLICT DO NOTHING;

UPDATE seed_personagem sp
   SET character_id = c.id
  FROM game.character c
  JOIN game.account a ON a.id = c.account_id
 WHERE a.login = sp.login AND c.slot = sp.slot AND c.name = sp.nome
   AND c.deleted_at IS NULL;

-- Pontos disponíveis para distribuir no nível atual: 5 de atributo e 3 de skill por
-- nível (classes.md `_MSG_ApplyBonus`), sem nenhum ponto gasto nos personagens seed.
-- `special_bonus` (maestria) fica zerado como no template novo.
UPDATE game.character c
   SET coin = sp.coin,
       magic = CASE WHEN sp.class IN (1, 2) THEN 1000 ELSE 0 END,
       score_bonus = GREATEST(sp.level - 1, 0) * 5,
       special_bonus = 0,
       skill_bonus = GREATEST(sp.level - 1, 0) * 3
  FROM seed_personagem sp
 WHERE c.id = sp.character_id;

-- 2. Atributos = BaseMob do personagem novo (STR/INT/DEX/CON 8/4/7/6, 5/8/5/5,
-- 6/6/9/5 e 8/9/13/6); HP/MP e PvP no teto para o nível 400; GMs com resistência.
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
    SELECT 2000 AS ac, 4000 AS damage, 82::SMALLINT AS attack_run,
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

INSERT INTO game.character_status
    (character_id, hp, mp, hp_max, mp_max, pvp_points,
     regen_hp, regen_mp, resist_fire, resist_ice, resist_thunder, resist_magic)
SELECT sp.character_id, a.hp, a.mp, a.hp, a.mp,
       500, 10, 10, 50, 50, 50, 50
  FROM seed_personagem sp
  CROSS JOIN LATERAL (
    SELECT CASE sp.class WHEN 0 THEN 60000 WHEN 1 THEN 25000 WHEN 2 THEN 40000 ELSE 35000 END AS hp,
           CASE sp.class WHEN 0 THEN 30000 WHEN 1 THEN 60000 WHEN 2 THEN 45000 ELSE 40000 END AS mp
  ) a
 WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id) DO NOTHING;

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
ON CONFLICT (character_id) DO NOTHING;

-- 3. Skills universais (class_slug nulo: Sephira, alma, ressurreição, vinhas,
-- canhão, spectral etc.) + todas as skills da classe do personagem. Outras
-- classes não são aprendidas; a máscara sai dos índices realmente aprendidos.
DELETE FROM game.character_skill cs
 USING seed_personagem sp
 WHERE cs.character_id = sp.character_id AND sp.character_id IS NOT NULL;

INSERT INTO game.character_skill (character_id, skill_index, mastery)
SELECT sp.character_id, s.skill_index, 300::SMALLINT
  FROM seed_personagem sp
  JOIN content.skill_catalog s
    ON s.enabled
   AND (s.class_slug IS NULL OR s.class_slug = CASE sp.class
         WHEN 0 THEN 'transknight'
         WHEN 1 THEN 'foema'
         WHEN 2 THEN 'beastmaster'
         ELSE 'huntress'
       END)
 WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id, skill_index) DO UPDATE SET mastery = EXCLUDED.mastery;

DELETE FROM game.character_learned_skill cls
 USING seed_personagem sp
 WHERE cls.character_id = sp.character_id AND sp.character_id IS NOT NULL;

INSERT INTO game.character_learned_skill (character_id, category, mask)
SELECT sp.character_id, cat::SMALLINT, 255
  FROM seed_personagem sp
  CROSS JOIN generate_series(0, 3) AS cat
 WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id, category) DO UPDATE SET mask = EXCLUDED.mask;

UPDATE game.character c
   SET learned_skill_mask = aprendido.mascara
  FROM seed_personagem sp
  JOIN LATERAL (
    SELECT COALESCE(bit_or(1::BIGINT << (s.skill_index % 24)), 0) AS mascara
      FROM content.skill_catalog s
     WHERE s.enabled
       AND (s.class_slug IS NULL OR s.class_slug = CASE sp.class
             WHEN 0 THEN 'transknight'
             WHEN 1 THEN 'foema'
             WHEN 2 THEN 'beastmaster'
             ELSE 'huntress'
           END)
  ) aprendido ON TRUE
 WHERE c.id = sp.character_id;

-- 4. Linhagem principal + linhagem do mix do Arch.
INSERT INTO game.character_lineage (character_id, lineage_code, mastery)
SELECT sp.character_id, sp.lineage, 300::SMALLINT
  FROM seed_personagem sp WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id, lineage_code) DO NOTHING;

INSERT INTO game.character_lineage (character_id, lineage_code, mastery)
SELECT sp.character_id, v.lineage, 300::SMALLINT
  FROM seed_personagem sp
  CROSS JOIN (VALUES ('faith'), ('black_magic'), ('white_magic'), ('evocation'),
                     ('survival'), ('capture'), ('trade'), ('magic_sword'),
                     ('trans'), ('special_magic'), ('elemental'), ('nature'), ('common')) AS v(lineage)
 WHERE sp.character_id IS NOT NULL AND sp.tier = 'arch' AND v.lineage <> sp.lineage
ON CONFLICT (character_id, lineage_code) DO NOTHING;

-- 5. Efeitos ativos de teste (um expirado para limpeza).
INSERT INTO game.character_affect (character_id, affect_type, value, level, remaining_ticks)
SELECT sp.character_id, v.affect_type, v.value, 400, v.remaining_ticks
  FROM (VALUES
    (1::SMALLINT, 20::SMALLINT, 3600::BIGINT),
    (2::SMALLINT, 15::SMALLINT, 3600::BIGINT),
    (3::SMALLINT, 10::SMALLINT, 0::BIGINT)
  ) AS v(affect_type, value, remaining_ticks)
  JOIN seed_personagem sp ON sp.slot = 0 AND sp.character_id IS NOT NULL
 WHERE v.affect_type <> 3 OR sp.nome = 'Aegis'
ON CONFLICT (character_id, affect_type) DO NOTHING;

INSERT INTO game.character_chaos (character_id, cp)
SELECT sp.character_id, 0
  FROM seed_personagem sp WHERE sp.character_id IS NOT NULL
ON CONFLICT (character_id) DO NOTHING;

-- 6. Equipamento por classe e tier (classes.md §4, itens.md, quests.md Cythera):
--   * Mortal: set Le da classe com elmo (Mortal 3801..3805, Templário 3821..3825,
--     Corvo 3841..3845, Legionário 3861..3865), arma E/Anct grau 8 por classe
--     (TK físico usa 2 Asa_Draconiana(Anct) em 6 e 7);
--   * Arch: slot 1 vazio (Arch não usa elmo; 132..136 de Archie não são o set Arch e
--     3502 Cythera Mística é armadura de Celestial, não elmo), set E de 4 peças sem elmo
--     (Flamejante 1221..1224, Guardiã 1356..1359, Dríade 1515..1518, Rake 1656..1659),
--     arma Arch Anct (Caliburn 2734 em 6 e 7 no TK; Thrasytes 2898 nas demais) e rosto evoluído (+5);
--   * todos os slots de equipamento preenchidos: Brinco_de_Athena (591) no slot 8
--     (acessório; o slot 11 antigo era o lugar errado), Amuleto Arcano (570) no 9,
--     Orb Sagrada (604) no 10, Amuleto dos Amantes (1738) no 11, Medalha (508) no 12,
--     Nyerdes (769) no 13, montaria no 14 e Capa dos Campeões (1771) no 15;
--   * refino no teto: +11 em set/armas/capa/brinco; +9 em amuletos/orbe/medalha;
--     Nyerdes e montaria sem refino; Ancient + gema 4/10 no set e nas armas;
--   * adicionais em `flags` (dois pares EF_*, ver `modelo::adicionais`): tops de
--     dano/defesa/HP/resistência/ataque mágico/velocidade de ataque por classe;
--   * Montaria no slot 14 (pos 0x4000): Klazedale(30dias) 3988 só no Mortal de admin1
--     (ordem 1; temporária, loja de Perzen_Mistico junto de Esfera_da_Sorte(M)); o Arch
--     não herda item do Mortal. Demais personagens: 3991 Dragão_Vermelho em Foema/BM e
--     3990 Tigre_de_Fogo em TK/Huntress — escolha provisória H, não validada por dano/dano mágico.
-- Mochila 16–78 preenchida (montarias, ovos, consumíveis, segundo conjunto, acessórios,
-- gemas, materiais e Bolsa_do_Andarilho 3467); slot 79 é o kill mark 547.
-- Limpa equipamento e mochila dos personagens oficiais antes de recriar.
CREATE OR REPLACE FUNCTION pg_temp.adicionais_do_equipamento(classe SMALLINT, slot SMALLINT)
RETURNS INTEGER LANGUAGE sql IMMUTABLE AS $fn$
  SELECT CASE WHEN slot NOT IN (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15)
              THEN 0 ELSE (
    (CASE WHEN classe IN (1, 2) THEN
      CASE slot
        WHEN 1 THEN 60 WHEN 2 THEN 3 WHEN 3 THEN 60 WHEN 4 THEN 60 WHEN 5 THEN 60
        WHEN 6 THEN 60 WHEN 7 THEN 60 WHEN 8 THEN 60 ELSE 54 END
     ELSE
      CASE slot
        WHEN 1 THEN 26 WHEN 2 THEN 3 WHEN 3 THEN 2 WHEN 4 THEN 2 WHEN 5 THEN 2
        WHEN 6 THEN 2 WHEN 7 THEN 2 WHEN 8 THEN 26 ELSE 54 END
     END)::BIGINT
    | ((CASE WHEN classe IN (1, 2) THEN
      CASE slot
        WHEN 1 THEN 18 WHEN 2 THEN 50 WHEN 3 THEN 10 WHEN 4 THEN 10 WHEN 5 THEN 10
        WHEN 6 THEN 10 WHEN 7 THEN 10 WHEN 8 THEN 10 ELSE 10 END
       ELSE
      CASE slot
        WHEN 1 THEN 22 WHEN 2 THEN 50 WHEN 3 THEN 30 WHEN 4 THEN 30 WHEN 5 THEN 30
        WHEN 6 THEN 30 WHEN 7 THEN 30 WHEN 8 THEN 22 ELSE 10 END
       END)::BIGINT << 8)
    | ((CASE WHEN classe IN (1, 2) THEN
      CASE slot
        WHEN 1 THEN 3 WHEN 2 THEN 60 WHEN 3 THEN 3 WHEN 4 THEN 4 WHEN 5 THEN 3
        WHEN 6 THEN 2 WHEN 7 THEN 2 WHEN 8 THEN 54 WHEN 9 THEN 4 WHEN 10 THEN 3
        WHEN 11 THEN 4 WHEN 12 THEN 3 WHEN 13 THEN 4 WHEN 15 THEN 54 ELSE 0 END
       ELSE
      CASE slot
        WHEN 1 THEN 4 WHEN 2 THEN 2 WHEN 3 THEN 4 WHEN 4 THEN 3 WHEN 5 THEN 3
        WHEN 6 THEN 26 WHEN 7 THEN 26 WHEN 8 THEN 2 WHEN 9 THEN 4 WHEN 10 THEN 3
        WHEN 11 THEN 4 WHEN 12 THEN 3 WHEN 13 THEN 4 WHEN 15 THEN 54 ELSE 0 END
       END)::BIGINT << 16)
    | ((CASE WHEN classe IN (1, 2) THEN
      CASE slot
        WHEN 1 THEN 30 WHEN 2 THEN 10 WHEN 3 THEN 30 WHEN 4 THEN 50 WHEN 5 THEN 30
        WHEN 6 THEN 30 WHEN 7 THEN 30 WHEN 8 THEN 10 WHEN 9 THEN 50 WHEN 10 THEN 30
        WHEN 11 THEN 50 WHEN 12 THEN 30 WHEN 13 THEN 50 WHEN 15 THEN 10 ELSE 0 END
       ELSE
      CASE slot
        WHEN 1 THEN 50 WHEN 2 THEN 30 WHEN 3 THEN 50 WHEN 4 THEN 30 WHEN 5 THEN 30
        WHEN 6 THEN 22 WHEN 7 THEN 22 WHEN 8 THEN 30 WHEN 9 THEN 50 WHEN 10 THEN 30
        WHEN 11 THEN 50 WHEN 12 THEN 30 WHEN 13 THEN 50 WHEN 15 THEN 10 ELSE 0 END
       END)::BIGINT << 24)
  ) END::INTEGER
$fn$;

DELETE FROM game.character_item i
 USING seed_personagem sp
 WHERE i.character_id = sp.character_id AND sp.character_id IS NOT NULL
   AND i.slot BETWEEN 0 AND 79;

INSERT INTO game.character_item
    (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
SELECT sp.character_id, v.slot,
       CASE v.slot
         WHEN 0 THEN CASE sp.class WHEN 0 THEN 1 WHEN 1 THEN 11 WHEN 2 THEN 21 ELSE 31 END
                    + CASE WHEN sp.tier = 'arch' THEN 5 ELSE 0 END
         WHEN 1 THEN CASE WHEN sp.class = 0 THEN 3801 WHEN sp.class = 1 THEN 3821
                          WHEN sp.class = 2 THEN 3841 ELSE 3861 END
         WHEN 2 THEN CASE
                       WHEN sp.class = 0 AND sp.tier = 'arch' THEN 1221 WHEN sp.class = 0 THEN 3802
                       WHEN sp.class = 1 AND sp.tier = 'arch' THEN 1356 WHEN sp.class = 1 THEN 3822
                       WHEN sp.class = 2 AND sp.tier = 'arch' THEN 1515 WHEN sp.class = 2 THEN 3842
                       WHEN sp.tier = 'arch' THEN 1656 ELSE 3862 END
         WHEN 3 THEN CASE
                       WHEN sp.class = 0 AND sp.tier = 'arch' THEN 1222 WHEN sp.class = 0 THEN 3803
                       WHEN sp.class = 1 AND sp.tier = 'arch' THEN 1357 WHEN sp.class = 1 THEN 3823
                       WHEN sp.class = 2 AND sp.tier = 'arch' THEN 1516 WHEN sp.class = 2 THEN 3843
                       WHEN sp.tier = 'arch' THEN 1657 ELSE 3863 END
         WHEN 4 THEN CASE
                       WHEN sp.class = 0 AND sp.tier = 'arch' THEN 1223 WHEN sp.class = 0 THEN 3804
                       WHEN sp.class = 1 AND sp.tier = 'arch' THEN 1358 WHEN sp.class = 1 THEN 3824
                       WHEN sp.class = 2 AND sp.tier = 'arch' THEN 1517 WHEN sp.class = 2 THEN 3844
                       WHEN sp.tier = 'arch' THEN 1658 ELSE 3864 END
         WHEN 5 THEN CASE
                       WHEN sp.class = 0 AND sp.tier = 'arch' THEN 1224 WHEN sp.class = 0 THEN 3805
                       WHEN sp.class = 1 AND sp.tier = 'arch' THEN 1359 WHEN sp.class = 1 THEN 3825
                       WHEN sp.class = 2 AND sp.tier = 'arch' THEN 1518 WHEN sp.class = 2 THEN 3845
                       WHEN sp.tier = 'arch' THEN 1659 ELSE 3865 END
         WHEN 6 THEN CASE
                       WHEN sp.tier = 'arch' THEN CASE WHEN sp.class = 0 THEN 2734 ELSE 2898 END
                       WHEN sp.class = 0 THEN 3604 WHEN sp.class = 1 THEN 3728
                       WHEN sp.class = 2 THEN 3764 ELSE 3624 END
         WHEN 7 THEN CASE WHEN sp.class = 0 AND sp.tier = 'arch' THEN 2734 ELSE 3604 END
         WHEN 8 THEN 591
         WHEN 9 THEN 570
         WHEN 10 THEN 604
         WHEN 11 THEN 1738
         WHEN 12 THEN 508
         WHEN 13 THEN 769
         WHEN 14 THEN CASE
                        WHEN sp.login = (SELECT login FROM seed_staff WHERE ordem = 1)
                             AND sp.slot = 0 THEN 3988
                        WHEN sp.class IN (1, 2) THEN 3991
                        ELSE 3990
                      END
         WHEN 15 THEN 1771
         WHEN 16 THEN 2961 WHEN 17 THEN 2960 WHEN 18 THEN 2328 WHEN 19 THEN 2326
         WHEN 20 THEN 2325 WHEN 21 THEN 2324 WHEN 22 THEN 2323 WHEN 23 THEN 2322
         WHEN 24 THEN 2321 WHEN 25 THEN 2320 WHEN 26 THEN 2319 WHEN 27 THEN 2318
         WHEN 28 THEN 2317 WHEN 29 THEN 2316
         WHEN 30 THEN 401 WHEN 31 THEN 405 WHEN 32 THEN 428 WHEN 33 THEN 4130 WHEN 34 THEN 4144
         WHEN 35 THEN 3467
         WHEN 36 THEN CASE
                       WHEN sp.class = 0 AND sp.tier = 'arch' THEN 1221 WHEN sp.class = 0 THEN 3802
                       WHEN sp.class = 1 AND sp.tier = 'arch' THEN 1356 WHEN sp.class = 1 THEN 3822
                       WHEN sp.class = 2 AND sp.tier = 'arch' THEN 1515 WHEN sp.class = 2 THEN 3842
                       WHEN sp.tier = 'arch' THEN 1656 ELSE 3862 END
         WHEN 37 THEN CASE
                       WHEN sp.class = 0 AND sp.tier = 'arch' THEN 1222 WHEN sp.class = 0 THEN 3803
                       WHEN sp.class = 1 AND sp.tier = 'arch' THEN 1357 WHEN sp.class = 1 THEN 3823
                       WHEN sp.class = 2 AND sp.tier = 'arch' THEN 1516 WHEN sp.class = 2 THEN 3843
                       WHEN sp.tier = 'arch' THEN 1657 ELSE 3863 END
         WHEN 38 THEN CASE
                       WHEN sp.class = 0 AND sp.tier = 'arch' THEN 1223 WHEN sp.class = 0 THEN 3804
                       WHEN sp.class = 1 AND sp.tier = 'arch' THEN 1358 WHEN sp.class = 1 THEN 3824
                       WHEN sp.class = 2 AND sp.tier = 'arch' THEN 1517 WHEN sp.class = 2 THEN 3844
                       WHEN sp.tier = 'arch' THEN 1658 ELSE 3864 END
         WHEN 39 THEN CASE
                       WHEN sp.class = 0 AND sp.tier = 'arch' THEN 1224 WHEN sp.class = 0 THEN 3805
                       WHEN sp.class = 1 AND sp.tier = 'arch' THEN 1359 WHEN sp.class = 1 THEN 3825
                       WHEN sp.class = 2 AND sp.tier = 'arch' THEN 1518 WHEN sp.class = 2 THEN 3845
                       WHEN sp.tier = 'arch' THEN 1659 ELSE 3865 END
         WHEN 40 THEN CASE WHEN sp.class = 0 THEN 3801 WHEN sp.class = 1 THEN 3821
                          WHEN sp.class = 2 THEN 3841 ELSE 3861 END
         WHEN 41 THEN CASE
                       WHEN sp.tier = 'arch' THEN CASE WHEN sp.class = 0 THEN 2734 ELSE 2898 END
                       WHEN sp.class = 0 THEN 3604 WHEN sp.class = 1 THEN 3728
                       WHEN sp.class = 2 THEN 3764 ELSE 3624 END
         WHEN 42 THEN CASE
                       WHEN sp.class = 0 AND sp.tier = 'arch' THEN 2734
                       WHEN sp.class = 0 THEN 3604
                       WHEN sp.tier = 'arch' THEN 2898
                       WHEN sp.class = 1 THEN 3728
                       WHEN sp.class = 2 THEN 3764 ELSE 3624 END
         WHEN 43 THEN 591 WHEN 44 THEN 1771 WHEN 45 THEN 1738 WHEN 46 THEN 570
         WHEN 47 THEN 604 WHEN 48 THEN 508 WHEN 49 THEN 769
         WHEN 50 THEN 1774 WHEN 51 THEN 3386 WHEN 52 THEN 3387 WHEN 53 THEN 3388
         WHEN 54 THEN 3389 WHEN 55 THEN 412 WHEN 56 THEN 413 WHEN 57 THEN 414
         WHEN 58 THEN 408 WHEN 59 THEN 402 WHEN 60 THEN 404 WHEN 61 THEN 409
         WHEN 62 THEN 3315 WHEN 63 THEN 3383 WHEN 64 THEN 3384 WHEN 65 THEN 699
         WHEN 66 THEN 700 WHEN 67 THEN 3021 WHEN 68 THEN 3022 WHEN 69 THEN 3023
         WHEN 70 THEN 3024 WHEN 71 THEN 3025 WHEN 72 THEN 470 WHEN 73 THEN 575
         WHEN 74 THEN 576 WHEN 75 THEN 577 WHEN 76 THEN 578 WHEN 77 THEN 579
         WHEN 78 THEN 658 WHEN 79 THEN 547
         ELSE 0
       END,
       CASE
         WHEN v.slot BETWEEN 30 AND 34 THEN 120
         WHEN v.slot BETWEEN 51 AND 54 THEN 10
         WHEN v.slot BETWEEN 55 AND 64 THEN 120
         WHEN v.slot IN (50, 65, 66) THEN 50
         WHEN v.slot = 72 THEN 20
         WHEN v.slot BETWEEN 67 AND 71 THEN 5
         WHEN v.slot BETWEEN 73 AND 78 THEN 10
         ELSE 1 END,
       CASE
         WHEN v.slot BETWEEN 1 AND 7 AND NOT (sp.tier = 'arch' AND v.slot = 1) THEN 11
         WHEN v.slot BETWEEN 36 AND 42 THEN 11
         WHEN v.slot IN (8, 15, 43, 44) THEN 11
         WHEN v.slot IN (9, 10, 11, 12, 45, 46, 47, 48) THEN 9
         ELSE 0 END,
       CASE WHEN (v.slot BETWEEN 1 AND 7 AND NOT (sp.tier = 'arch' AND v.slot = 1))
              OR v.slot BETWEEN 36 AND 42 THEN TRUE ELSE FALSE END,
       CASE WHEN (v.slot BETWEEN 1 AND 7 AND NOT (sp.tier = 'arch' AND v.slot = 1))
              OR v.slot BETWEEN 36 AND 42 THEN 4 ELSE 0 END,
       CASE WHEN (v.slot BETWEEN 1 AND 7 AND NOT (sp.tier = 'arch' AND v.slot = 1))
              OR v.slot BETWEEN 36 AND 42 THEN 10 ELSE 0 END,
       pg_temp.adicionais_do_equipamento(
         sp.class,
         (CASE v.slot
           WHEN 36 THEN 2 WHEN 37 THEN 3 WHEN 38 THEN 4 WHEN 39 THEN 5 WHEN 40 THEN 1
           WHEN 41 THEN 6 WHEN 42 THEN 7 WHEN 43 THEN 8 WHEN 44 THEN 15 WHEN 45 THEN 11
           WHEN 46 THEN 9 WHEN 47 THEN 10 WHEN 48 THEN 12 WHEN 49 THEN 13
           ELSE v.slot END)::SMALLINT)
  FROM seed_personagem sp
  CROSS JOIN generate_series(0, 79) AS v(slot)
 WHERE sp.character_id IS NOT NULL
   AND NOT (v.slot = 7 AND sp.class <> 0)
   AND NOT (v.slot = 1 AND sp.tier = 'arch')
ON CONFLICT (character_id, slot) DO UPDATE SET
    item_index = EXCLUDED.item_index,
    qty = EXCLUDED.qty,
    refine = EXCLUDED.refine,
    ancient = EXCLUDED.ancient,
    gem_effect = EXCLUDED.gem_effect,
    gem_value = EXCLUDED.gem_value,
    flags = EXCLUDED.flags;

DELETE FROM game.refine_pity rp
 USING seed_personagem sp
 WHERE rp.character_id = sp.character_id AND sp.character_id IS NOT NULL;

INSERT INTO game.refine_pity (character_id, slot, pity)
SELECT sp.character_id, v.slot, 3::SMALLINT
  FROM seed_personagem sp
  CROSS JOIN (VALUES (1::SMALLINT),(2),(3),(4),(5),(6),(7),(8),(15)) AS v(slot)
 WHERE sp.character_id IS NOT NULL
   AND NOT (v.slot = 7 AND sp.class <> 0)
   AND NOT (v.slot = 1 AND sp.tier = 'arch')
ON CONFLICT (character_id, slot) DO NOTHING;

-- 7. Baú oficial: consumíveis e montarias extras.
INSERT INTO game.vault_item (account_id, slot, item_index, qty)
SELECT a.id, v.slot, v.item_index, v.qty
  FROM seed_staff s
  JOIN game.account a ON a.login = s.login
  CROSS JOIN (VALUES (0::SMALLINT, 401, 200), (1::SMALLINT, 408, 200),
                     (2::SMALLINT, 2961, 1), (3::SMALLINT, 2328, 1)) AS v(slot, item_index, qty)
ON CONFLICT (account_id, slot) DO NOTHING;

-- 8. Guildas de teste: mortais na guilda staff, Archs na guilda de apoio.
INSERT INTO game.guild (name)
VALUES ('[GM] Staff'), ('Guardiões'), ('Mercadores')
ON CONFLICT (name_fold) DO NOTHING;

INSERT INTO game.guild_member (guild_id, character_id, role, joined_at)
SELECT g.id, sp.character_id,
       CASE WHEN sp.slot = 0 AND sp.login = (SELECT login FROM seed_staff WHERE ordem = 1) THEN 'leader'
            WHEN sp.slot = 0 THEN 'member' ELSE 'sub_leader' END,
       TIMESTAMPTZ '2026-11-01 12:00+00'
  FROM seed_personagem sp
  JOIN game.guild g ON g.name = CASE WHEN sp.slot = 0 THEN '[GM] Staff' ELSE 'Guardiões' END
 WHERE sp.character_id IS NOT NULL
ON CONFLICT (guild_id, character_id) DO NOTHING;

INSERT INTO game.guild_relation (guild_id, target_guild_id, kind)
SELECT g.id, t.id, v.kind
  FROM (VALUES ('[GM] Staff', 'Guardiões', 'ally'), ('[GM] Staff', 'Mercadores', 'hostile')) AS v(guild, target, kind)
  JOIN game.guild g ON g.name = v.guild
  JOIN game.guild t ON t.name = v.target
ON CONFLICT (guild_id, target_guild_id) DO NOTHING;

INSERT INTO game.guild_tower (id, owner_guild_id)
SELECT 1, g.id FROM game.guild g WHERE g.name = '[GM] Staff'
ON CONFLICT (id) DO NOTHING;

-- 9. Banner de home aponta para personagem oficial existente.
UPDATE portal.banner b
   SET featured_character_id = sp.character_id
  FROM seed_personagem sp
 WHERE (b.slot = 'home_hero' AND sp.nome = 'Aegis' AND sp.slot = 0)
    OR (b.slot = 'home_side' AND sp.nome = 'Artemis' AND sp.slot = 1);
