-- 0036_portal_gateway: escrita do gateway no portal (`G2`/`G4`).
-- O `wyd-admin` passa a ser o dono da conta do portal, do CMS, do painel e do mercado. A leitura
-- pública (`G1`) e a sessão (`G3`) já têm grant próprio. Este arquivo só acrescenta privilégio; não
-- cria tabela nem view.

-- migrate:up
-- Cadastro, login, troca de senha, consentimento e segundo fator.
GRANT INSERT, UPDATE ON portal.person TO wyd_admin;
GRANT INSERT ON portal.person_profile TO wyd_admin;
GRANT SELECT, INSERT ON portal.person_consent TO wyd_admin;
GRANT SELECT, INSERT, UPDATE ON portal.person_token TO wyd_admin;
GRANT SELECT, UPDATE ON portal.person_authenticator TO wyd_admin;

-- CMS: publicar e voltar para rascunho.
GRANT INSERT, UPDATE ON portal.news, portal.guide, portal.launcher_release TO wyd_admin;

-- Views que o painel e a conta leem.
GRANT SELECT ON portal.v_account, portal.v_character, portal.v_character_item,
    portal.v_admin_stats, portal.v_server_channel, portal.v_account_wallet,
    portal.v_account_ledger
    TO wyd_admin;

-- Mercado: anúncio, lance, carteira, transação, avaliação, notificação e disputa.
GRANT SELECT, INSERT, UPDATE ON portal.market_wallet, portal.market_listing,
    portal.market_transaction, portal.market_review, portal.market_reputation,
    portal.market_notification, portal.market_dispute
    TO wyd_admin;
GRANT SELECT, INSERT ON portal.market_ledger TO wyd_admin;
GRANT SELECT ON portal.market_fee_rule TO wyd_admin;
GRANT SELECT, INSERT ON portal.market_bid TO wyd_admin;
GRANT UPDATE (status) ON portal.market_bid TO wyd_admin;

-- Trilha lida pelo painel e escrita pela decisão de disputa; tentativa de login.
GRANT SELECT, INSERT ON ops.audit_log TO wyd_admin;
GRANT INSERT ON ops.login_attempt TO wyd_admin;
GRANT SELECT ON ops.config_revision, ops.config_change TO wyd_admin;

-- migrate:down
REVOKE SELECT ON ops.config_revision, ops.config_change FROM wyd_admin;
REVOKE INSERT ON ops.login_attempt FROM wyd_admin;
REVOKE SELECT, INSERT ON ops.audit_log FROM wyd_admin;
REVOKE UPDATE (status) ON portal.market_bid FROM wyd_admin;
REVOKE SELECT, INSERT ON portal.market_bid FROM wyd_admin;
REVOKE SELECT ON portal.market_fee_rule FROM wyd_admin;
REVOKE SELECT, INSERT ON portal.market_ledger FROM wyd_admin;
REVOKE SELECT, INSERT, UPDATE ON portal.market_wallet, portal.market_listing,
    portal.market_transaction, portal.market_review, portal.market_reputation,
    portal.market_notification, portal.market_dispute
    FROM wyd_admin;
REVOKE SELECT ON portal.v_account, portal.v_character, portal.v_character_item,
    portal.v_admin_stats, portal.v_server_channel, portal.v_account_wallet,
    portal.v_account_ledger
    FROM wyd_admin;
REVOKE INSERT, UPDATE ON portal.news, portal.guide, portal.launcher_release FROM wyd_admin;
REVOKE SELECT, UPDATE ON portal.person_authenticator FROM wyd_admin;
REVOKE SELECT, INSERT, UPDATE ON portal.person_token FROM wyd_admin;
REVOKE SELECT, INSERT ON portal.person_consent FROM wyd_admin;
REVOKE INSERT ON portal.person_profile FROM wyd_admin;
REVOKE INSERT, UPDATE ON portal.person FROM wyd_admin;
