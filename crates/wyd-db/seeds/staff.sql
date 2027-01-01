-- STAFF-ONLY: pessoas e contas de staff para desenvolvimento e testes.
-- Fora da série de migrations; não roda no boot de produção.
--
-- Os valores vêm do `.env` (o `db-init` os repassa ao `psql`):
--   WYD_ADMIN_EMAIL              e-mail da primeira pessoa staff (autor do portal);
--   WYD_ADMIN_EMAILS             lista JSON com um e-mail por pessoa (até 5 contas cada);
--   WYD_ADMIN_PASSWORD           senha das pessoas staff;
--   WYD_ADMIN_ACCOUNTS           lista JSON de logins de jogo (`admin1`..`admin30`);
--   WYD_ADMIN_ACCOUNTS_PASSWORD  senha das contas de jogo;
--   WYD_ADMIN_ACCOUNTS_PIN       PIN das contas de jogo.
-- O `db-init` calcula os hashes argon2id e exporta `WYD_ADMIN_PASSWORD_HASH`,
-- `WYD_ADMIN_ACCOUNTS_PASSWORD_HASH` e `WYD_ADMIN_ACCOUNTS_PIN_HASH`; este arquivo
-- nunca guarda senha, PIN nem hash.
--
-- Papel: `portal.person.role` aceita só `member`, `moderator` e `admin` (`ck_person_role`); staff
-- entra como `admin`. As contas oficiais de teste usam `game.account.role = 'moderator'`: além de
-- jogar, podem executar os comandos de GM de teste (`+comando` por sussurro ao alvo `gm`) quando a
-- flag `WYD_SERVER_GM_COMMANDS=1` está ligada.
--
-- Divisão: `game.account.slot` aceita 1..5 por pessoa. As contas são distribuídas em blocos de
-- cinco: ordem 1..5 na pessoa 1 (e-mail 1), ordem 6..10 na pessoa 2 (e-mail 2), e assim por diante.
-- A lista `WYD_ADMIN_EMAILS` precisa ter `ceil(total / 5)` e-mails; o primeiro deve ser
-- `WYD_ADMIN_EMAIL`. `admin6` continua sem personagem; a matriz usa `admin7`..`admin30`.
-- Idempotente: pessoa pelo e-mail normalizado e conta pelo login; a segunda execução atualiza em
-- vez de inserir linha.

\getenv admin_email WYD_ADMIN_EMAIL
\getenv admin_password_hash WYD_ADMIN_PASSWORD_HASH
\getenv admin_accounts WYD_ADMIN_ACCOUNTS
\getenv accounts_password_hash WYD_ADMIN_ACCOUNTS_PASSWORD_HASH
\getenv accounts_pin_hash WYD_ADMIN_ACCOUNTS_PIN_HASH
\set admin_emails ''
\getenv admin_emails WYD_ADMIN_EMAILS

CREATE TEMP TABLE seed_staff (ordem SMALLINT PRIMARY KEY, login TEXT NOT NULL);
INSERT INTO seed_staff
SELECT ordem::SMALLINT, login
  FROM jsonb_array_elements_text(:'admin_accounts'::JSONB)
       WITH ORDINALITY AS t(login, ordem);

-- Sem `WYD_ADMIN_EMAILS` (scripts de aceite com uma pessoa só), vale a lista de um e-mail.
CREATE TEMP TABLE seed_emails (indice INTEGER PRIMARY KEY, email TEXT NOT NULL);
INSERT INTO seed_emails
SELECT (ordem - 1)::INTEGER, email
  FROM jsonb_array_elements_text(
    COALESCE(NULLIF(:'admin_emails', '')::JSONB, jsonb_build_array(:'admin_email'))
  ) WITH ORDINALITY AS t(email, ordem);

-- Cada pessoa tem no máximo 5 contas (`game.account.slot` 1..5).
SELECT 1 / (CASE WHEN (SELECT count(*) FROM seed_staff)
                    <= 5 * (SELECT count(*) FROM seed_emails) THEN 1 ELSE 0 END)
       AS contas_cabem_em_5_por_pessoa;

-- Pessoas: `WYD_ADMIN_EMAIL` é o autor do portal; as contas usam `WYD_ADMIN_EMAILS`
-- (com o primeiro e-mail igual a `WYD_ADMIN_EMAIL`).
INSERT INTO portal.person (email, password_hash, role, status, email_verified_at)
VALUES (:'admin_email', :'admin_password_hash', 'admin', 'active', now())
ON CONFLICT (email_fold) DO UPDATE SET
    password_hash = EXCLUDED.password_hash,
    role = EXCLUDED.role,
    status = EXCLUDED.status;

INSERT INTO portal.person (email, password_hash, role, status, email_verified_at)
SELECT email, :'admin_password_hash', 'admin', 'active', now()
  FROM seed_emails
ON CONFLICT (email_fold) DO UPDATE SET
    password_hash = EXCLUDED.password_hash,
    role = EXCLUDED.role,
    status = EXCLUDED.status;

-- Contas de jogo: grupo = (ordem - 1) / 5; vaga = ((ordem - 1) % 5) + 1.
INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash, role, status)
SELECT p.id,
       (((s.ordem - 1) % 5) + 1)::SMALLINT,
       s.login, :'accounts_password_hash', :'accounts_pin_hash', 'moderator', 'active'
  FROM seed_staff s
  JOIN seed_emails e ON e.indice = (s.ordem - 1) / 5
  JOIN portal.person p ON p.email_fold = lower(e.email)
ON CONFLICT (login_fold) DO UPDATE SET
    person_id = EXCLUDED.person_id,
    slot = EXCLUDED.slot,
    password_hash = EXCLUDED.password_hash,
    pin_hash = EXCLUDED.pin_hash,
    role = EXCLUDED.role,
    status = EXCLUDED.status;

-- Carteira: cinco primeiras contas com 1.000.000.000; as demais com 0.
INSERT INTO game.account_wallet (account_id, coin)
SELECT a.id, CASE WHEN s.ordem <= 5 THEN 1000000000 ELSE 0 END
  FROM seed_staff s
  JOIN game.account a ON a.login_fold = lower(s.login)
ON CONFLICT (account_id) DO UPDATE SET coin = EXCLUDED.coin;
