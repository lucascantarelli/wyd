-- STAFF-ONLY: contas de staff para desenvolvimento e testes.
-- Fora da série de migrations; não roda no boot de produção.
-- Variáveis de ambiente: WYD_SEED_STAFF_PASSWORD, WYD_SEED_STAFF_PIN (opcionais).

INSERT INTO portal.person (email, password_hash, role, status, email_verified_at)
VALUES (
    'staff01@wyd.local',
    '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A',
    'staff',
    'active',
    now()
)
ON CONFLICT (email_fold) DO NOTHING;
