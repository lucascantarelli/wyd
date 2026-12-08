-- 0037_portal_read_views: leitura pública do jogo com o papel do portal.
-- `wyd_portal` não tem `USAGE` em `game` (`P-17`; `0029` §10 mediu 42501 até em `game.v_live_session`).
-- As duas views vivem em `portal` e correm com os direitos do dono (`wyd_migrator`), então o BFF lê
-- contagem e ranking sem conexão ao schema de jogo. Não cria tabela: só duas views e o `GRANT`.

-- migrate:up
-- Estatística da home: três contagens, nenhuma tabela interna do jogo exposta.
CREATE VIEW portal.v_home_stats AS
SELECT (SELECT count(*) FROM game.character WHERE deleted_at IS NULL)::int AS characters,
       (SELECT count(*) FROM game.account WHERE status = 'active')::int  AS accounts,
       (SELECT count(*) FROM game.v_live_session)::int                   AS online;

-- Ranking público: só as colunas que a página mostra, sem e-mail, IP ou id de conta.
CREATE VIEW portal.v_ranking AS
SELECT c.id,
       c.name,
       c.class,
       c.level,
       c.exp,
       g.name AS guild_name
FROM game.character c
LEFT JOIN game.guild_member gm ON gm.character_id = c.id
LEFT JOIN game.guild g ON g.id = gm.guild_id
WHERE c.deleted_at IS NULL;

GRANT SELECT ON portal.v_home_stats, portal.v_ranking TO wyd_portal, wyd_read;

-- migrate:down
DROP VIEW portal.v_ranking;
DROP VIEW portal.v_home_stats;
