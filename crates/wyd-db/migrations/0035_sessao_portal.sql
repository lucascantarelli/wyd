-- 0035_sessao_portal: sessão do portal no gateway (`G3`).
-- A sessão revogável deixa de ser SQL do BFF: `POST`, `GET` e `DELETE` de `/portal-sessions` rodam
-- no `wyd-admin`. Para devolver a sessão viva ele lê a pessoa e o perfil; escreve só a linha de
-- `portal.person_session` (criação, `last_seen_at` e `revoked_at`). Nenhuma outra tabela de
-- `portal` ganha escrita.

-- migrate:up
GRANT SELECT ON portal.person, portal.person_profile TO wyd_admin;
GRANT SELECT, INSERT, UPDATE ON portal.person_session TO wyd_admin;

-- migrate:down
REVOKE SELECT, INSERT, UPDATE ON portal.person_session FROM wyd_admin;
REVOKE SELECT ON portal.person_profile FROM wyd_admin;
REVOKE SELECT ON portal.person FROM wyd_admin;
