-- 0029_views: presença para o portal e identidade da pessoa para o jogo.
-- As duas views existem para que nenhum domínio leia a tabela interna do outro (P-17, padrao-banco §7).
-- Não usa COMMENT ON: a série documenta semântica nas páginas de migration.
-- Nenhum GRANT neste arquivo: permissão de leitura é decisão própria (ver página §7 e §10).

-- migrate:up
-- Presença viva por sessão: sem IP, sem e-mail e sem tabela interna do jogo exposta.
-- LEFT JOIN porque a sessão nasce no handshake, antes da seleção de personagem.
CREATE VIEW game.v_live_session AS
SELECT s.id             AS session_id,
       s.account_id     AS account_id,
       s.character_id   AS character_id,
       c.name           AS character_name,
       s.group_id       AS group_id,
       s.channel        AS channel,
       s.client_version AS client_version,
       s.opened_at      AS opened_at,
       s.renewed_at     AS renewed_at
FROM game.session s
LEFT JOIN game.character c ON c.id = s.character_id
WHERE s.released_at IS NULL;

-- Identidade mínima da pessoa para o jogo: id, papel e estado; nunca e-mail, hash ou PIN.
CREATE VIEW portal.v_person_identity AS
SELECT p.id     AS person_id,
       p.role   AS role,
       p.status AS status
FROM portal.person p;

-- Armaria (F7–F11 do portal): quatro views de leitura, sem tabela nova.
-- O perfil é público: nenhuma coluna de conta, e-mail, IP, sessão ou moeda sai daqui.
CREATE VIEW game.v_character_armory AS
SELECT c.id              AS character_id,
       c.name            AS name,
       c.class           AS class,
       c.level           AS level,
       c.tier            AS tier,
       c.content_version AS content_version,
       gm.guild_id       AS guild_id,
       g.name            AS guild_name,
       gm.role           AS guild_role
FROM game.character c
LEFT JOIN game.guild_member gm ON gm.character_id = c.id
LEFT JOIN game.guild g ON g.id = gm.guild_id
WHERE c.deleted_at IS NULL;

-- Slots 0–15 são equipamento; 16–79 são mochila e não entram no retrato público.
CREATE VIEW game.v_character_equipment AS
SELECT character_id,
       slot,
       item_index,
       qty,
       refine,
       ancient,
       gem_effect,
       gem_value,
       flags
FROM game.character_item
WHERE slot BETWEEN 0 AND 15;

-- Habilidades aprendidas. `character_skill` é a fonte viva do save; `category` agrupa os
-- índices de 64 em 64 sem inventar dado de catálogo.
CREATE VIEW game.v_character_skill AS
SELECT character_id,
       (skill_index / 64)::SMALLINT AS category,
       skill_index,
       mastery
FROM game.character_skill;

-- Ficha pública: sem `base_price` (preço de NPC) e sem `name_fold` (busca interna).
-- Enquanto dano/alcance não tiverem captura, a origem declarada é o nome do efeito.
CREATE VIEW content.v_item_sheet AS
SELECT item_index,
       name,
       kind_slug,
       grade,
       effect_names,
       req_level,
       req_str,
       req_int,
       req_dex,
       req_con,
       'effect_names'::TEXT AS stat_source
FROM content.item_catalog
WHERE enabled;
-- migrate:down
-- Reversão de 0029: as views caem antes das tabelas que leem (`0007`, `0003`, `0009`, `0010`, `0015`, `0014`).
DROP VIEW content.v_item_sheet;
DROP VIEW game.v_character_skill;
DROP VIEW game.v_character_equipment;
DROP VIEW game.v_character_armory;
DROP VIEW game.v_live_session;
DROP VIEW portal.v_person_identity;
