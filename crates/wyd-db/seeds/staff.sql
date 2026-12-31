-- STAFF-ONLY: pessoa e contas de staff para desenvolvimento e testes.
-- Fora da série de migrations; não roda no boot de produção.
--
-- Os valores vêm do `.env` (o `db-init` os repassa ao `psql`):
--   WYD_ADMIN_EMAIL              e-mail da pessoa staff;
--   WYD_ADMIN_PASSWORD           senha da pessoa staff;
--   WYD_ADMIN_ACCOUNTS           lista JSON de logins de jogo, ex. ["staff"];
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
-- Idempotente: pessoa pelo e-mail normalizado e conta pelo login; a segunda execução
-- atualiza a senha e o PIN em vez de inserir linha.

\getenv admin_email WYD_ADMIN_EMAIL
\getenv admin_password_hash WYD_ADMIN_PASSWORD_HASH
\getenv admin_accounts WYD_ADMIN_ACCOUNTS
\getenv accounts_password_hash WYD_ADMIN_ACCOUNTS_PASSWORD_HASH
\getenv accounts_pin_hash WYD_ADMIN_ACCOUNTS_PIN_HASH

-- `game.account.slot` aceita 1..5; a lista do `.env` precisa caber nesse intervalo.
SELECT CASE WHEN jsonb_array_length(:'admin_accounts'::JSONB) > 5
            THEN 1 / 0 ELSE 1 END AS lista_de_contas_cabe;

INSERT INTO portal.person (email, password_hash, role, status, email_verified_at)
VALUES (:'admin_email', :'admin_password_hash', 'admin', 'active', now())
ON CONFLICT (email_fold) DO UPDATE SET
    password_hash = EXCLUDED.password_hash,
    role = EXCLUDED.role,
    status = EXCLUDED.status;

-- Uma conta de jogo por login da lista, na ordem da lista (vaga 1, 2, ...), e a carteira
-- com o ouro inicial de dev.
WITH contas AS (
    SELECT login, ordem::SMALLINT AS slot
      FROM jsonb_array_elements_text(:'admin_accounts'::JSONB)
           WITH ORDINALITY AS t(login, ordem)
)
INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash, role, status)
SELECT p.id, c.slot, c.login, :'accounts_password_hash', :'accounts_pin_hash',
       'moderator', 'active'
  FROM contas c
  JOIN portal.person p ON p.email_fold = lower(:'admin_email')
ON CONFLICT (login_fold) DO UPDATE SET
    person_id = EXCLUDED.person_id,
    slot = EXCLUDED.slot,
    password_hash = EXCLUDED.password_hash,
    pin_hash = EXCLUDED.pin_hash,
    role = EXCLUDED.role,
    status = EXCLUDED.status;

INSERT INTO game.account_wallet (account_id, coin)
SELECT a.id, 1000000000
  FROM game.account a
  JOIN portal.person p ON p.id = a.person_id
 WHERE p.email_fold = lower(:'admin_email')
ON CONFLICT (account_id) DO UPDATE SET coin = EXCLUDED.coin;

-- Conta admin de apoio sem personagem (`admin6`): âncora das fixtures de portal, mercado
-- e operação que precisam de uma conta sem personagem. Usa a mesma senha e o mesmo PIN das
-- contas de `WYD_ADMIN_ACCOUNTS`; a pessoa tem e-mail próprio e papel `admin`.
INSERT INTO portal.person (email, password_hash, role, status, email_verified_at)
VALUES ('admin6@teste.invalid', :'admin_password_hash', 'admin', 'active', now())
ON CONFLICT (email_fold) DO UPDATE SET
    password_hash = EXCLUDED.password_hash,
    role = EXCLUDED.role,
    status = EXCLUDED.status;

INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash, role, status)
SELECT p.id, 1::SMALLINT, 'admin6', :'accounts_password_hash', :'accounts_pin_hash',
       'moderator', 'active'
  FROM portal.person p
 WHERE p.email_fold = 'admin6@teste.invalid'
ON CONFLICT (login_fold) DO UPDATE SET
    password_hash = EXCLUDED.password_hash,
    pin_hash = EXCLUDED.pin_hash,
    role = EXCLUDED.role,
    status = EXCLUDED.status;

INSERT INTO game.account_wallet (account_id, coin)
SELECT a.id, 0
  FROM game.account a
 WHERE a.login_fold = 'admin6'
ON CONFLICT (account_id) DO UPDATE SET coin = EXCLUDED.coin;
