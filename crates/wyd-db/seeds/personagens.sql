-- SEED: personagens. Fora da série de migrations.
-- Dez personagens sobre as contas de `staff.sql` e `dev.sql`: cinco GMs de nível 400,
-- quatro personagens da conta de `WYD_SERVER_LOGIN_USER` (níveis 1/50/120/250) e um extra na
-- vaga 1 da primeira conta.
-- Os logins vêm de `WYD_SERVER_LOGIN_USER` e `WYD_ADMIN_ACCOUNTS`, nunca de nome fixo.
\getenv admin_accounts WYD_ADMIN_ACCOUNTS
\getenv login_account WYD_SERVER_LOGIN_USER

CREATE TEMP TABLE seed_staff (ordem SMALLINT PRIMARY KEY, login TEXT NOT NULL);
INSERT INTO seed_staff
SELECT ordem::SMALLINT, login
  FROM jsonb_array_elements_text(:'admin_accounts'::JSONB)
       WITH ORDINALITY AS t(login, ordem);
-- Depende de `portal.sql` (banner) e de `conteudo.sql` (classe, skill e item).
-- Idempotente: personagem pela chave de conta/vaga/nome, filhos pela PK e por `ON CONFLICT DO NOTHING`.

-- Identidade das linhas semeadas, definida uma única vez. As seções seguintes usam o id da
-- linha semeada (conta, vaga e nome), não o nome sozinho, para não atingir homônimo de jogador.
CREATE TEMP TABLE seed_personagem (
    nome TEXT PRIMARY KEY,
    login TEXT NOT NULL,
    slot SMALLINT NOT NULL,
    class SMALLINT NOT NULL,
    tier TEXT NOT NULL,
    level INTEGER NOT NULL,
    exp BIGINT NOT NULL,
    coin BIGINT NOT NULL,
    mask BIGINT NOT NULL,
    lineage TEXT NOT NULL,
    character_id BIGINT
);

-- 1. Personagens. `class` segue a ordem do cliente: 0 TK, 1 Foema, 2 BeastMaster, 3 Huntress.
-- `exp` é o limiar cumulativo oficial `g_pNextLevel[level - 1]` (`Basedef.cpp:625`; o jogo usa
-- nível 0-based no fio e o banco 1-based): nível 1 = 0, 50 = 568215, 60 = 1068035,
-- 120 = 14764995, 250 = 164046770, 400 = 4000000000 (teto do nível 400 = 4100000000).
INSERT INTO seed_personagem (nome, login, slot, class, tier, level, exp, coin, mask, lineage)
VALUES
    ('[GM] Artur',  (SELECT login FROM seed_staff WHERE ordem = 1),  0, 0::SMALLINT, 'nightmare', 400, 4000000000::BIGINT, 1000000::BIGINT, 4294967295::BIGINT, 'magic_sword'),
    ('[GM] Selene', (SELECT login FROM seed_staff WHERE ordem = 2),  0, 1::SMALLINT, 'nightmare', 400, 4000000000::BIGINT, 1000000::BIGINT, 4294967295::BIGINT, 'black_magic'),
    ('[GM] Brutus', (SELECT login FROM seed_staff WHERE ordem = 3),  0, 2::SMALLINT, 'nightmare', 400, 4000000000::BIGINT, 1000000::BIGINT, 4294967295::BIGINT, 'nature'),
    ('[GM] Diana',  (SELECT login FROM seed_staff WHERE ordem = 4),  0, 3::SMALLINT, 'nightmare', 400, 4000000000::BIGINT, 1000000::BIGINT, 4294967295::BIGINT, 'survival'),
    ('[GM] Merlin', (SELECT login FROM seed_staff WHERE ordem = 5),  0, 1::SMALLINT, 'nightmare', 400, 4000000000::BIGINT, 1000000::BIGINT, 4294967295::BIGINT, 'special_magic'),
    ('Aprendiz',    :'login_account', 0, 0::SMALLINT, 'mortal', 1,   0::BIGINT,          10000::BIGINT,   0::BIGINT,          'magic_sword'),
    ('Cavaleiro',   :'login_account', 1, 0::SMALLINT, 'mortal', 50,  568215::BIGINT,     50000::BIGINT,   1023::BIGINT,       'magic_sword'),
    ('Feiticeira',  :'login_account', 2, 1::SMALLINT, 'mortal', 120, 14764995::BIGINT,   250000::BIGINT,  65535::BIGINT,      'black_magic'),
    ('Caçadora',    :'login_account', 3, 3::SMALLINT, 'mortal', 250, 164046770::BIGINT,  500000::BIGINT,  65535::BIGINT,      'survival'),
    ('Guardião',    (SELECT login FROM seed_staff WHERE ordem = 1),  1, 2::SMALLINT, 'mortal', 60,  1068035::BIGINT,    75000::BIGINT,   1023::BIGINT,       'nature');

INSERT INTO game.character
    (account_id, slot, name, class, tier, level, exp, coin, magic,
     learned_skill_mask, content_version)
SELECT a.id, sp.slot, sp.nome, sp.class, sp.tier, sp.level, sp.exp, sp.coin,
       CASE WHEN sp.class IN (1, 2) THEN 1000 ELSE 0 END,
       sp.mask,
       (SELECT max(id) FROM content.content_version)
  FROM seed_personagem sp
  JOIN game.account a ON a.login = sp.login
ON CONFLICT DO NOTHING;

-- Mapeia o id da linha semeada (conta, vaga e nome, ativa).
UPDATE seed_personagem sp
   SET character_id = c.id
  FROM game.character c
  JOIN game.account a ON a.id = c.account_id
 WHERE a.login = sp.login
   AND c.slot = sp.slot
   AND c.name = sp.nome
   AND c.deleted_at IS NULL;

-- 3. Atributos: base igual ao corrente, como o save grava no primeiro login.
-- Todos usam AttackRun 82 (nibble baixo 2 = velocidade), Direction 204 e ChaosRate 75 do template;
-- o Aprendiz usa a ficha BaseMob do TK nível 1 (AC 4, Damage 5, FOR/INT/DES/CON 8/4/7/6).
WITH calc AS (
    SELECT c.id,
           CASE WHEN sp.nome = 'Aprendiz' THEN 4 ELSE c.level * 2 END AS ac,
           CASE WHEN sp.nome = 'Aprendiz' THEN 5 ELSE c.level * 3 END AS damage,
           CASE WHEN sp.nome = 'Aprendiz' THEN 8
                ELSE 10 + c.level / CASE c.class WHEN 1 THEN 6 WHEN 2 THEN 3 WHEN 3 THEN 4 ELSE 2 END END AS forca,
           CASE WHEN sp.nome = 'Aprendiz' THEN 4
                ELSE 10 + c.level / CASE c.class WHEN 1 THEN 2 ELSE 5 END END AS inteligencia,
           CASE WHEN sp.nome = 'Aprendiz' THEN 7
                ELSE 10 + c.level / CASE c.class WHEN 3 THEN 2 WHEN 2 THEN 4 ELSE 5 END END AS destreza,
           CASE WHEN sp.nome = 'Aprendiz' THEN 6
                ELSE 10 + c.level / CASE c.class WHEN 2 THEN 4 WHEN 1 THEN 6 ELSE 3 END END AS constituicao
      FROM game.character c
      JOIN seed_personagem sp ON sp.character_id = c.id
)
INSERT INTO game.character_scores
    (character_id, base_ac, base_damage, base_attack_run, base_direction, base_chaos_rate,
     base_str, base_int, base_dex, base_con,
     current_ac, current_damage, current_attack_run, current_direction, current_chaos_rate,
     current_str, current_int, current_dex, current_con)
SELECT id, ac, damage, 82::SMALLINT, 204::SMALLINT, 75::SMALLINT,
       forca::SMALLINT, inteligencia::SMALLINT, destreza::SMALLINT, constituicao::SMALLINT,
       ac, damage, 82::SMALLINT, 204::SMALLINT, 75::SMALLINT,
       forca::SMALLINT, inteligencia::SMALLINT, destreza::SMALLINT, constituicao::SMALLINT
  FROM calc
ON CONFLICT (character_id) DO NOTHING;

-- 4. Estado de combate. HP e MP máximos seguem `BASE_GetHpMp` (`Basedef.cpp:1214`):
-- `BaseSIDCHM[cls][4..5] + (Con/Int - BaseCon/Int) * 2 + nível * g_pIncrementHp/Mp[cls]`,
-- com a classe, o nível 1-based e os atributos do seed (`character_scores`).
-- Aprendiz (nível 1, TK) espelha a criação CPSock do BaseMob: 83/46, sem PvP/regen e resist -11.
-- GM tem PvP e resistência no teto.
WITH calc AS (
    SELECT c.id, sp.nome AS name, c.tier, c.level,
           CASE c.class
             WHEN 0 THEN 80 + (sc.base_con - 6) * 2 + c.level * 3
             WHEN 1 THEN 60 + (sc.base_con - 5) * 2 + c.level * 1
             WHEN 2 THEN 70 + (sc.base_con - 5) * 2 + c.level * 1
             ELSE 75 + (sc.base_con - 6) * 2 + c.level * 2
           END AS hp_max,
           CASE c.class
             WHEN 0 THEN 45 + (sc.base_int - 4) * 2 + c.level * 1
             WHEN 1 THEN 65 + (sc.base_int - 8) * 2 + c.level * 3
             WHEN 2 THEN 55 + (sc.base_int - 6) * 2 + c.level * 2
             ELSE 60 + (sc.base_int - 9) * 2 + c.level * 1
           END AS mp_max
      FROM game.character c
      JOIN seed_personagem sp ON sp.character_id = c.id
      JOIN game.character_scores sc ON sc.character_id = c.id
)
INSERT INTO game.character_status
    (character_id, hp, mp, hp_max, mp_max, pvp_points,
     regen_hp, regen_mp, resist_fire, resist_ice, resist_thunder, resist_magic)
SELECT id, hp_max, mp_max, hp_max, mp_max,
       CASE WHEN tier = 'nightmare' THEN 500 WHEN name = 'Aprendiz' THEN 0 ELSE level END,
       CASE WHEN name = 'Aprendiz' THEN 0 WHEN tier = 'nightmare' THEN 10 ELSE 5 END,
       CASE WHEN name = 'Aprendiz' THEN 0 WHEN tier = 'nightmare' THEN 10 ELSE 5 END,
       CASE WHEN name = 'Aprendiz' THEN -11 WHEN tier = 'nightmare' THEN 50 ELSE 0 END,
       CASE WHEN name = 'Aprendiz' THEN -11 WHEN tier = 'nightmare' THEN 50 ELSE 0 END,
       CASE WHEN name = 'Aprendiz' THEN -11 WHEN tier = 'nightmare' THEN 50 ELSE 0 END,
       CASE WHEN name = 'Aprendiz' THEN -11 WHEN tier = 'nightmare' THEN 50 ELSE 0 END
  FROM calc
ON CONFLICT (character_id) DO NOTHING;

-- 5. Especiais e atalhos de skill. O Aprendiz inicial sai com os quatro atalhos vazios (255),
-- como a criação CPSock (`BaseMob.SkillBar` sem skills).
INSERT INTO game.character_special (character_id, special_1, special_2, special_3, special_4)
SELECT c.id,
       CASE WHEN c.tier = 'nightmare' THEN 1000 WHEN c.level >= 250 THEN 100 ELSE 0 END,
       CASE WHEN c.tier = 'nightmare' THEN 1000 ELSE 0 END,
       CASE WHEN c.tier = 'nightmare' THEN 1000 ELSE 0 END,
       CASE WHEN c.tier = 'nightmare' THEN 1000 ELSE 0 END
  FROM game.character c
  JOIN seed_personagem sp ON sp.character_id = c.id
ON CONFLICT (character_id) DO NOTHING;

INSERT INTO game.character_short_skill (character_id, slot_1, slot_2, slot_3, slot_4)
SELECT sp.character_id,
       CASE WHEN sp.nome = 'Aprendiz' THEN 255 ELSE CASE c.class WHEN 0 THEN 1 WHEN 1 THEN 27 WHEN 2 THEN 48 ELSE 24 END END,
       CASE WHEN sp.nome = 'Aprendiz' THEN 255 ELSE CASE c.class WHEN 0 THEN 5 WHEN 1 THEN 29 WHEN 2 THEN 49 ELSE 72 END END,
       CASE WHEN sp.nome = 'Aprendiz' THEN 255 ELSE CASE c.class WHEN 0 THEN 8 WHEN 1 THEN 32 WHEN 2 THEN 53 ELSE 80 END END,
       CASE WHEN sp.nome = 'Aprendiz' THEN 255 ELSE CASE c.class WHEN 0 THEN 12 WHEN 1 THEN 33 WHEN 2 THEN 56 ELSE 81 END END
  FROM game.character c
  JOIN seed_personagem sp ON sp.character_id = c.id
ON CONFLICT (character_id) DO NOTHING;

-- 6. Skills aprendidas: toda skill de catálogo da classe dos personagens de teste; o Aprendiz
-- inicial não tem skills (sem linhas).
INSERT INTO game.character_skill (character_id, skill_index, mastery)
SELECT c.id, s.skill_index, LEAST(300, c.level)::SMALLINT
  FROM game.character c
  JOIN seed_personagem sp ON sp.character_id = c.id
  JOIN content.skill_catalog s
    ON s.class_slug = CASE c.class
                        WHEN 0 THEN 'transknight'
                        WHEN 1 THEN 'foema'
                        WHEN 2 THEN 'beastmaster'
                        WHEN 3 THEN 'huntress'
                      END
 WHERE sp.nome <> 'Aprendiz'
ON CONFLICT (character_id, skill_index) DO NOTHING;

-- Aprendizado por página: quatro categorias para os personagens de teste; o Aprendiz inicial fica
-- sem linhas e com learned_skill_mask=0.
INSERT INTO game.character_learned_skill (character_id, category, mask)
SELECT c.id, v.category,
       CASE WHEN c.tier = 'nightmare' OR c.level >= 250 THEN 255
            WHEN c.level >= 120 THEN 63
            WHEN c.level >= 50 THEN 15
            ELSE 3 END
  FROM game.character c
  JOIN seed_personagem sp ON sp.character_id = c.id
 CROSS JOIN (VALUES (0::SMALLINT), (1::SMALLINT), (2::SMALLINT), (3::SMALLINT)) AS v(category)
 WHERE sp.nome <> 'Aprendiz'
ON CONFLICT (character_id, category) DO NOTHING;

-- O Aprendiz é o personagem inicial: em banco já semeado, reaplicar o seed precisa convergir
-- mask/atalhos e remover as linhas de skill de versões antigas. A convergência atinge apenas a
-- linha semeada (conta de `WYD_SERVER_LOGIN_USER`, vaga 0, ativa), não um homônimo de jogador.
UPDATE game.character c
   SET learned_skill_mask = 0
  FROM seed_personagem s
 WHERE s.nome = 'Aprendiz' AND c.id = s.character_id;

UPDATE game.character_short_skill ss
   SET slot_1 = 255, slot_2 = 255, slot_3 = 255, slot_4 = 255
  FROM seed_personagem s
 WHERE s.nome = 'Aprendiz' AND ss.character_id = s.character_id;

DELETE FROM game.character_skill cs
 USING seed_personagem s
 WHERE s.nome = 'Aprendiz' AND cs.character_id = s.character_id;

DELETE FROM game.character_learned_skill cl
 USING seed_personagem s
 WHERE s.nome = 'Aprendiz' AND cl.character_id = s.character_id;

-- 7. Linhagem: uma por personagem, coerente com a classe.
INSERT INTO game.character_lineage (character_id, lineage_code, mastery)
SELECT c.id, sp.lineage, CASE WHEN c.tier = 'nightmare' THEN 300 ELSE c.level END
  FROM seed_personagem sp
  JOIN game.character c ON c.id = sp.character_id
ON CONFLICT (character_id, lineage_code) DO NOTHING;

-- 8. Efeitos: 1–2 por personagem. Só um expirado (`remaining_ticks = 0`) para testar limpeza.
INSERT INTO game.character_affect (character_id, affect_type, value, level, remaining_ticks)
SELECT sp.character_id, v.affect_type, v.value, v.level, v.remaining_ticks
  FROM (VALUES
    ('[GM] Artur',  1::SMALLINT, 20::SMALLINT, 400, 3600::BIGINT),
    ('[GM] Artur',  2::SMALLINT, 15::SMALLINT, 400, 3600::BIGINT),
    ('[GM] Selene', 1::SMALLINT, 20::SMALLINT, 400, 3600::BIGINT),
    ('[GM] Selene', 3::SMALLINT, 10::SMALLINT, 400, 0::BIGINT),
    ('[GM] Brutus', 1::SMALLINT, 20::SMALLINT, 400, 3600::BIGINT),
    ('[GM] Brutus', 4::SMALLINT, 10::SMALLINT, 400, 3600::BIGINT),
    ('[GM] Diana',  1::SMALLINT, 20::SMALLINT, 400, 3600::BIGINT),
    ('[GM] Merlin', 3::SMALLINT, 15::SMALLINT, 400, 3600::BIGINT),
    ('Aprendiz',    1::SMALLINT,  5::SMALLINT,   1, 600::BIGINT),
    ('Cavaleiro',   1::SMALLINT,  5::SMALLINT,  50, 600::BIGINT),
    ('Feiticeira',  2::SMALLINT,  5::SMALLINT, 120, 600::BIGINT),
    ('Caçadora',    1::SMALLINT,  5::SMALLINT, 250, 600::BIGINT),
    ('Caçadora',    3::SMALLINT,  5::SMALLINT, 250, 3600::BIGINT),
    ('Guardião',    1::SMALLINT,  5::SMALLINT,  60, 600::BIGINT),
    ('Guardião',    2::SMALLINT,  5::SMALLINT,  60, 3600::BIGINT)
  ) AS v(name, affect_type, value, level, remaining_ticks)
  JOIN seed_personagem sp ON sp.nome = v.name
ON CONFLICT (character_id, affect_type) DO NOTHING;

-- 9. Caos: GMs zerados, jogadores numa faixa de 0 a 75.
INSERT INTO game.character_chaos (character_id, cp)
SELECT sp.character_id,
       CASE sp.nome
         WHEN '[GM] Artur' THEN 0 WHEN '[GM] Selene' THEN 0 WHEN '[GM] Brutus' THEN 0
         WHEN '[GM] Diana' THEN 0 WHEN '[GM] Merlin' THEN 0
         WHEN 'Aprendiz' THEN 0 WHEN 'Cavaleiro' THEN 25 WHEN 'Feiticeira' THEN 50
         WHEN 'Caçadora' THEN 75 ELSE 5 END
  FROM seed_personagem sp
ON CONFLICT (character_id) DO NOTHING;

-- 10. Kit: GMs com conjunto Mortal/Anct; mortais com o equipamento inicial da classe.
-- Slots do cliente (TMFieldScene.cpp:1627-1733): 0 rosto, 1 capacete, 2 armadura, 3 calça,
-- 4 luva, 5 bota, 6 arma; 11 brinco, 15 capa; 16..19 mochila do BaseMob (Carry[0..3]);
-- 79 kill mark 547 (Carry[63]). Mortais usam o kit BaseMob da classe (sem capa/brinco).
INSERT INTO game.character_item
    (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value)
SELECT c.id, v.slot,
       CASE v.slot
         WHEN 0 THEN CASE c.class WHEN 0 THEN 1 WHEN 1 THEN 11 WHEN 2 THEN 21 ELSE 31 END
         WHEN 1 THEN CASE WHEN c.tier = 'nightmare' THEN 1225
                          ELSE CASE c.class WHEN 0 THEN 1103 WHEN 1 THEN 1251 WHEN 2 THEN 1403 ELSE 1553 END END
         WHEN 2 THEN CASE WHEN c.tier = 'nightmare' THEN 1226
                          ELSE CASE c.class WHEN 0 THEN 1115 WHEN 1 THEN 1265 WHEN 2 THEN 1406 ELSE 1556 END END
         WHEN 3 THEN CASE WHEN c.tier = 'nightmare' THEN 1227
                          ELSE CASE c.class WHEN 0 THEN 1127 WHEN 1 THEN 1277 WHEN 2 THEN 1409 ELSE 1559 END END
         WHEN 4 THEN CASE WHEN c.tier = 'nightmare' THEN 1228
                          ELSE CASE c.class WHEN 0 THEN 1139 WHEN 1 THEN 1289 WHEN 2 THEN 1412 ELSE 1562 END END
         WHEN 5 THEN CASE WHEN c.tier = 'nightmare' THEN 1229
                          ELSE CASE c.class WHEN 0 THEN 1151 WHEN 1 THEN 1301 WHEN 2 THEN 1415 ELSE 1565 END END
         WHEN 6 THEN CASE
                        WHEN c.tier = 'nightmare' THEN
                          CASE c.class WHEN 0 THEN 2730 WHEN 1 THEN 2858 WHEN 2 THEN 2610 ELSE 2550 END
                        ELSE CASE c.class WHEN 0 THEN 861 WHEN 1 THEN 816 WHEN 2 THEN 861 ELSE 816 END
                      END
         WHEN 11 THEN 591
         WHEN 15 THEN 572
         WHEN 16 THEN 401
         WHEN 17 THEN 406
         WHEN 18 THEN 4130
         WHEN 19 THEN 4144
         ELSE 547
       END,
       CASE WHEN v.slot IN (16, 17) THEN 120 ELSE 1 END,
       CASE WHEN c.tier = 'nightmare' AND v.slot BETWEEN 1 AND 6 THEN 11
            WHEN c.tier = 'nightmare' AND v.slot = 11 THEN 10 ELSE 0 END,
       CASE WHEN c.tier = 'nightmare' AND v.slot = 6 THEN TRUE ELSE FALSE END,
       CASE WHEN c.tier = 'nightmare' AND v.slot = 6 THEN 1 ELSE 0 END,
       CASE WHEN c.tier = 'nightmare' AND v.slot = 6 THEN 10 ELSE 0 END
  FROM game.character c
  JOIN seed_personagem sp ON sp.character_id = c.id
 CROSS JOIN (VALUES (0::SMALLINT), (1::SMALLINT), (2::SMALLINT), (3::SMALLINT),
                    (4::SMALLINT), (5::SMALLINT), (6::SMALLINT), (11::SMALLINT),
                    (15::SMALLINT), (16::SMALLINT), (17::SMALLINT), (18::SMALLINT),
                    (19::SMALLINT), (79::SMALLINT)) AS v(slot)
 WHERE (c.tier = 'nightmare' OR v.slot NOT IN (11, 15))
ON CONFLICT (character_id, slot) DO NOTHING;

-- 11. Baú: duas pilhas de consumível por conta (seis contas, 12 linhas).
INSERT INTO game.vault_item (account_id, slot, item_index, qty)
SELECT a.id, v.slot, v.item_index, 20
  FROM (VALUES (0::SMALLINT, 402), (1::SMALLINT, 408)) AS v(slot, item_index)
  JOIN game.account a
    ON a.login IN (SELECT login FROM seed_staff UNION ALL SELECT :'login_account')
ON CONFLICT (account_id, slot) DO NOTHING;

-- 12. Piedade de refino: uma linha por personagem, no slot da arma (6).
INSERT INTO game.refine_pity (character_id, slot, pity)
SELECT c.id, 6, CASE WHEN c.tier = 'nightmare' THEN 3 ELSE 0 END
  FROM game.character c
  JOIN seed_personagem sp ON sp.character_id = c.id
ON CONFLICT (character_id, slot) DO NOTHING;

-- 13. Guildas: a do staff, a dos jogadores e uma terceira de fixture para a guerra.
INSERT INTO game.guild (name)
SELECT v.name
  FROM (VALUES ('[GM] Staff'), ('Guardiões'), ('Mercadores')) AS v(name)
ON CONFLICT (name_fold) DO NOTHING;

-- 14. Membros: cinco GMs na primeira guilda e três jogadores na segunda.
INSERT INTO game.guild_member (guild_id, character_id, role, joined_at)
SELECT g.id, sp.character_id, v.role, TIMESTAMPTZ '2026-11-01 12:00+00'
  FROM (VALUES
    ('[GM] Staff', '[GM] Artur',  'leader'),
    ('[GM] Staff', '[GM] Selene', 'sub_leader'),
    ('[GM] Staff', '[GM] Brutus', 'member'),
    ('[GM] Staff', '[GM] Diana',  'member'),
    ('[GM] Staff', '[GM] Merlin', 'member'),
    ('Guardiões',  'Aprendiz',    'leader'),
    ('Guardiões',  'Cavaleiro',   'member'),
    ('Guardiões',  'Caçadora',    'member')
  ) AS v(guild, personagem, role)
  JOIN game.guild g ON g.name = v.guild
  JOIN seed_personagem sp ON sp.nome = v.personagem
ON CONFLICT (guild_id, character_id) DO NOTHING;

-- 15. Relações: aliança entre as duas guildas de dev e guerra contra a terceira.
INSERT INTO game.guild_relation (guild_id, target_guild_id, kind)
SELECT g.id, t.id, v.kind
  FROM (VALUES ('[GM] Staff', 'Guardiões', 'ally'), ('[GM] Staff', 'Mercadores', 'hostile')) AS v(guild, target, kind)
  JOIN game.guild g ON g.name = v.guild
  JOIN game.guild t ON t.name = v.target
ON CONFLICT (guild_id, target_guild_id) DO NOTHING;

-- 16. Torre de guilda: o DDL tem linha única (`id = 1`), então uma torre para a guilda do staff.
INSERT INTO game.guild_tower (id, owner_guild_id)
SELECT 1, g.id
  FROM game.guild g
 WHERE g.name = '[GM] Staff'
ON CONFLICT (id) DO NOTHING;

-- 17. Banner de home aponta para personagem que já existe agora.
UPDATE portal.banner b
   SET featured_character_id = sp.character_id
  FROM seed_personagem sp
 WHERE (b.slot = 'home_hero' AND sp.nome = '[GM] Artur')
    OR (b.slot = 'home_side' AND sp.nome = 'Caçadora');
