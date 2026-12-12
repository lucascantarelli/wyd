-- 0038_portal_game_read_views: tudo o que o portal lê de `game` passa por view de `portal`.
-- `wyd_portal` não tem `USAGE` em `game` (`P-17`). `0037` fechou a home e o ranking; este arquivo
-- fecha o resto — a ficha pública (`/personagem/[id]`), a lista de contas do jogador, a armaria e o
-- mercado, a área de staff e o painel. Cada view corre com os direitos do dono (`wyd_migrator`), e o
-- papel continua sem `USAGE` em `game`.
-- Não cria tabela: dez views e dois `GRANT`.

-- migrate:up
-- Ficha: o mesmo retrato de `0029`, sem conta, e-mail, IP, sessão nem ouro.
CREATE VIEW portal.v_character_armory AS
SELECT character_id, name, class, level, tier, content_version, guild_id, guild_name, guild_role
FROM game.v_character_armory;

-- Equipamento público: só os slots 0–15, como a view de `game` recorta; a mochila não é pública.
CREATE VIEW portal.v_character_equipment AS
SELECT character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags
FROM game.v_character_equipment;

-- Habilidades: o `category` agrupa de 64 em 64 e não inventa dado de catálogo.
CREATE VIEW portal.v_character_skill AS
SELECT character_id, category, skill_index, mastery
FROM game.v_character_skill;

-- Conta do jogador para o próprio portal e para a área de staff. Sem hash, PIN, token e sessão;
-- `login` e `last_login_at` são pessoais, por isso esta view não vai para `wyd_read`.
CREATE VIEW portal.v_account AS
SELECT id, person_id, slot, login, status, role, created_at, last_login_at
FROM game.account;

-- Personagem sem as colunas de estado do jogo que o portal não mostra (save, magia, bônus).
-- `deleted_at` fica: a lista do jogador filtra e a ficha de staff precisa distinguir apagado.
CREATE VIEW portal.v_character AS
SELECT id, account_id, slot, name, class, level, tier, content_version, deleted_at
FROM game.character;

-- Item do personagem para o mercado e a armaria; a mochila entra aqui, ao contrário da view pública.
CREATE VIEW portal.v_character_item AS
SELECT character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags
FROM game.character_item;

-- Carteira e extrato: valores pessoais, só para `wyd_portal`. A escrita continua no `wyd-admin`.
CREATE VIEW portal.v_account_wallet AS
SELECT account_id, coin FROM game.account_wallet;

CREATE VIEW portal.v_account_ledger AS
SELECT account_id FROM game.account_ledger;

-- Canal de servidor: o portal exibe e pede a alteração ao `wyd-admin`; não escreve aqui.
CREATE VIEW portal.v_server_channel AS
SELECT group_id, channel, host, status_url, enabled, max_players, maintenance, role, note, updated_at
FROM game.server_channel;

-- Painel de staff: as três contagens do jogo numa linha, sem tabela interna exposta.
CREATE VIEW portal.v_admin_stats AS
SELECT (SELECT count(*) FROM game.account)::int                       AS accounts,
       (SELECT count(*) FROM game.character WHERE deleted_at IS NULL)::int AS characters,
       (SELECT count(*) FROM game.v_live_session)::int                AS online;

GRANT SELECT ON portal.v_character_armory, portal.v_character_equipment, portal.v_character_skill,
    portal.v_character, portal.v_character_item, portal.v_server_channel, portal.v_admin_stats
    TO wyd_portal, wyd_read;

GRANT SELECT ON portal.v_account, portal.v_account_wallet, portal.v_account_ledger TO wyd_portal;

-- migrate:down
DROP VIEW portal.v_admin_stats;
DROP VIEW portal.v_server_channel;
DROP VIEW portal.v_account_ledger;
DROP VIEW portal.v_account_wallet;
DROP VIEW portal.v_character_item;
DROP VIEW portal.v_character;
DROP VIEW portal.v_account;
DROP VIEW portal.v_character_skill;
DROP VIEW portal.v_character_equipment;
DROP VIEW portal.v_character_armory;
