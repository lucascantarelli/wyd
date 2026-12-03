-- DEV-ONLY: seed de desenvolvimento, fora da série de migrations.
-- Não roda no boot e não entra em produção; hosts são loopback justamente para não
-- inventar endereço de produção. O host real de cada canal é dado de operação por ambiente.
--
-- Grupo 1 = uma instalação; canal 0 é a linha de status do `serv00.htm`, canal 1 é o
-- normal e canal 2 é o verde/novato (papel do processo, não rótulo que o cliente desenha).
-- Hosts de dev, todos loopback distintos: .1 = status do grupo, .2 = canal 1, .3 = canal 2.
-- Forma herdada de `deprecated/crates/wyd-db/migrations/0029`, `0040` e `0041`, sem copiar
-- hash, segredo ou endereço de produção.

INSERT INTO game.server_channel
    (group_id, channel, host, status_url, enabled, max_players, maintenance, role, note)
VALUES
    (1, 0, '127.0.0.1', 'http://127.0.0.1:7101/serv00.htm', TRUE, NULL, NULL, NULL,
     'status do grupo 1: .1:7101'),
    (1, 1, '127.0.0.2', '', TRUE, 1000, FALSE, 'normal',
     'canal normal: .2:7101, 1000 sessões, sem manutenção'),
    (1, 2, '127.0.0.3', '', TRUE, 1000, FALSE, 'verde',
     'canal verde (novato): .3:7102, 1000 sessões, sem manutenção')
-- `db-init` roda este arquivo em volume existente: host/status precisam convergir,
-- não ficar presos ao valor antigo. O resto da linha (lotação/manutenção) não é
-- sobrescrito por um `db-init`.
ON CONFLICT (group_id, channel) DO UPDATE SET
    host = EXCLUDED.host,
    status_url = EXCLUDED.status_url,
    role = EXCLUDED.role,
    note = EXCLUDED.note;

-- Conta principal de testes (`teste01`), DEV-ONLY: pessoa do portal + conta de jogo.
-- Só hashes argon2id entram aqui; senha e PIN não são versionados em texto plano.
-- PIN de teste = 1234 (hash abaixo). O valor da senha fica fora do repositório, no briefing
-- de teste local; trocar a senha exige gerar outro hash e atualizar este arquivo.
INSERT INTO portal.person (email, password_hash, role, status, email_verified_at)
VALUES (
    'teste01@teste.invalid',
    '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A',
    'member',
    'active',
    now()
)
ON CONFLICT (email_fold) DO NOTHING;

INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash, role)
SELECT id, 1, 'teste01',
       '$argon2id$v=19$m=65536,t=3,p=4$lg553aN1UlJMsOBCzDW7vA$/Vti5Kgp+2AOTNZapITrQU6r/R7PKA/1jjCVeRo2F5A',
       '$argon2id$v=19$m=65536,t=3,p=4$iid1bJh90wnqinAO5I0XHA$ud+ofjGIakMOXMKXlWiwx3DIsSklVbDuZfg4fKopMrA',
       'player'
FROM portal.person
WHERE email_fold = 'teste01@teste.invalid'
ON CONFLICT (login_fold) DO NOTHING;
