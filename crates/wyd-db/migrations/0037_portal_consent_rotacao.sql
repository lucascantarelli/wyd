-- 0037_portal_consent_rotacao: o gateway revoga o consentimento vivo antes de gravar a versão nova.
-- O índice `ux_person_consent_vivo` aceita uma linha viva por pessoa e tipo, então aceitar uma
-- versão nova exige `UPDATE` de `revoked_at` — a `0036` só deu leitura e inserção.

-- migrate:up
GRANT UPDATE (revoked_at) ON portal.person_consent TO wyd_admin;

-- migrate:down
REVOKE UPDATE (revoked_at) ON portal.person_consent FROM wyd_admin;
