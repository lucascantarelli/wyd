-- STAFF-ONLY: pessoas e contas de staff para desenvolvimento e testes.
-- Fora da série de migrations; não roda no boot de produção.
--
-- Papel: `portal.person.role` aceita só `member`, `moderator` e `admin` (`ck_person_role`); staff
-- entra como `admin`. A conta de jogo usa `role = 'player'`, porque `game.account.role` tem o mesmo
-- vocabulário e o staff joga como jogador (`proposta-auditoria-do-banco.md` §12, linhas 4 e 12).
--
-- Senha e PIN: hash argon2id fixo de desenvolvimento (a senha em texto não entra no repositório).
-- Trocar a senha do seed é trocar o hash; nenhum arquivo de produção lê este seed.

INSERT INTO portal.person (email, password_hash, role, status, email_verified_at)
VALUES
    ('admin1@wyd.local', '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A', 'admin', 'active', now()),
    ('admin2@wyd.local', '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A', 'admin', 'active', now()),
    ('admin3@wyd.local', '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A', 'admin', 'active', now()),
    ('admin4@wyd.local', '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A', 'admin', 'active', now()),
    ('admin5@wyd.local', '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A', 'admin', 'active', now())
ON CONFLICT (email_fold) DO NOTHING;

-- Uma conta de jogo por pessoa, na vaga 1, e a carteira da conta com o ouro inicial de dev.
WITH pessoa AS (
    SELECT id, email
      FROM portal.person
     WHERE email IN ('admin1@wyd.local', 'admin2@wyd.local', 'admin3@wyd.local',
                     'admin4@wyd.local', 'admin5@wyd.local')
)
INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash, role, status)
SELECT p.id,
       1,
       'admin' || substring(p.email FROM '^admin([1-5])@'),
       '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A',
       '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A',
       'player',
       'active'
  FROM pessoa p
ON CONFLICT (login_fold) DO NOTHING;

INSERT INTO game.account_wallet (account_id, coin)
SELECT a.id, 1000000
  FROM game.account a
 WHERE a.login IN ('admin1', 'admin2', 'admin3', 'admin4', 'admin5')
ON CONFLICT (account_id) DO NOTHING;
