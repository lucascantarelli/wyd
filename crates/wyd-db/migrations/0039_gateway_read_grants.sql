-- 0039_gateway_read_grants: leitura pública pelo gateway (`G1`).
-- O `wyd-admin` passa a ser o caminho único de leitura do portal (`proposta-gateway-central.md`,
-- G1). Ele já tinha `USAGE` em `game`/`ops` desde `0032`; faltam `portal` e `content`, mais o
-- `SELECT` nos objetos que as rotas de leitura consultam.
-- Não cria tabela nem view: só `GRANT`. O papel continua sem `INSERT`/`UPDATE` em `portal`.

-- migrate:up
GRANT USAGE ON SCHEMA portal  TO wyd_admin;
GRANT USAGE ON SCHEMA content TO wyd_admin;

-- Conteúdo editorial publicado: notícia, guia e release do launcher.
GRANT SELECT ON portal.news, portal.guide, portal.launcher_release TO wyd_admin;

-- Views de leitura de `game` que o portal consome (home, ranking e ficha pública).
GRANT SELECT ON portal.v_home_stats, portal.v_ranking,
    portal.v_character_armory, portal.v_character_equipment, portal.v_character_skill
    TO wyd_admin;

-- Catálogo: ficha do item, atlas, busca e nome de linhagem de skill.
GRANT SELECT ON content.item_catalog, content.v_item_sheet, content.map_definition,
    content.teleport_route, content.skill_catalog, content.skill_lineage, content.item_effect
    TO wyd_admin;

-- migrate:down
REVOKE SELECT ON content.item_catalog, content.v_item_sheet, content.map_definition,
    content.teleport_route, content.skill_catalog, content.skill_lineage, content.item_effect
    FROM wyd_admin;
REVOKE SELECT ON portal.v_home_stats, portal.v_ranking,
    portal.v_character_armory, portal.v_character_equipment, portal.v_character_skill
    FROM wyd_admin;
REVOKE SELECT ON portal.news, portal.guide, portal.launcher_release FROM wyd_admin;
REVOKE USAGE ON SCHEMA content FROM wyd_admin;
REVOKE USAGE ON SCHEMA portal  FROM wyd_admin;
