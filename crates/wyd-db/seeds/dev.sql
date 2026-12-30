-- DEV-ONLY: seed de desenvolvimento, fora da série de migrations.
-- Não roda no boot e não entra em produção; hosts são loopback justamente para não
-- inventar endereço de produção. O host real de cada canal é dado de operação por ambiente.
--
-- Grupo 1 = uma instalação; canal 0 é a linha de status do `serv00.htm`, canal 1 é o
-- normal e canal 2 é o verde/novato (papel do processo, não rótulo que o cliente desenha).
-- Hosts de dev no eth0 do WSL: .142 = status/canal 1, .143 = canal 2. O cliente 7662
-- disca 8281 fixo nos dois hosts; o override publica o canal 2 em .143:8281→8282.
-- Forma herdada de `deprecated/crates/wyd-db/migrations/0029`, `0040` e `0041`, sem copiar
-- hash, segredo ou endereço de produção.

INSERT INTO game.server_channel
    (group_id, channel, host, status_url, enabled, max_players, maintenance, role, note)
VALUES
    (1, 0, '172.25.163.142', 'http://172.25.163.142/serv00.htm', TRUE, NULL, NULL, NULL,
     'status do grupo 1: 172.25.163.142:80'),
    (1, 1, '172.25.163.142', '', TRUE, 1000, FALSE, 'normal',
     'canal normal: 172.25.163.142:8281, 1000 sessões, sem manutenção'),
    (1, 2, '172.25.163.143', '', TRUE, 1000, FALSE, 'verde',
     'canal verde (novato): 172.25.163.143:8281, 1000 sessões, sem manutenção')
-- `db-init` roda este arquivo em volume existente: host/status precisam convergir,
-- não ficar presos ao valor antigo. O resto da linha (lotação/manutenção) não é
-- sobrescrito por um `db-init`.
ON CONFLICT (group_id, channel) DO UPDATE SET
    host = EXCLUDED.host,
    status_url = EXCLUDED.status_url,
    role = EXCLUDED.role,
    note = EXCLUDED.note;

-- Conta principal de testes (`WYD_SERVER_LOGIN_USER`), DEV-ONLY: pessoa do portal + conta de jogo.
-- Login, e-mail, senha e PIN vêm do `.env` via `db-init` (`WYD_SERVER_LOGIN_*`); este arquivo
-- não guarda credencial nem hash literal.
--
-- Identidade estável: trocar `WYD_SERVER_LOGIN_USER` no `.env` e reaplicar as seeds atualiza o
-- login e o e-mail da MESMA pessoa e da MESMA conta, em vez de criar outra. Personagens,
-- anúncios, carteira e o resto do fixture preso a `person_id`/`account_id` continuam nela.
-- A pessoa é reconhecida, em ordem, pela posse dos personagens de fixture (`Aprendiz` e
-- irmãos), pelo perfil `Aprendiz de Teste`, pelo e-mail derivado do login atual e pelo e-mail
-- de dev legado (`%@teste.invalid`, papel `member`).
-- Um banco que trocou o login com a seed antiga pode ter a pessoa de fixture no login antigo
-- e uma pessoa/conta vazia (sobra da seed antiga) no e-mail/login novo. A seed detecta o
-- conflito, falha antes de escrever e mostra os ids; não apaga nem mescla dados sozinha.
\getenv login_account WYD_SERVER_LOGIN_USER
\getenv login_password_hash WYD_SERVER_LOGIN_PASSWORD_HASH
\getenv login_pin_hash WYD_SERVER_LOGIN_PIN_HASH

CREATE TEMP TABLE seed_dev_alvo ON COMMIT DROP AS
SELECT :'login_account'::TEXT AS login,
       lower(:'login_account') || '@teste.invalid' AS email;

CREATE TEMP TABLE seed_dev_pessoa (id BIGINT PRIMARY KEY) ON COMMIT DROP;
INSERT INTO seed_dev_pessoa (id)
SELECT candidata.id
  FROM (
    SELECT a.person_id AS id, 1 AS prioridade
      FROM game.character c
      JOIN game.account a ON a.id = c.account_id
      JOIN seed_dev_alvo alvo ON a.login_fold = lower(alvo.login)
     WHERE a.slot = 1
       AND c.deleted_at IS NULL
       AND (c.slot, c.name) IN (
             (0::SMALLINT, 'Aprendiz'),
             (1::SMALLINT, 'Cavaleiro'),
             (2::SMALLINT, 'Feiticeira'),
             (3::SMALLINT, 'Caçadora')
           )
    UNION ALL
    SELECT pr.person_id, 2
      FROM portal.person_profile pr
     WHERE pr.display_name = 'Aprendiz de Teste'
    UNION ALL
    SELECT p.id, 3
      FROM portal.person p
      JOIN seed_dev_alvo alvo ON p.email_fold = lower(alvo.email)
    UNION ALL
    SELECT p.id, 4
      FROM portal.person p
     WHERE p.email_fold LIKE '%@teste.invalid'
       AND p.role = 'member'
  ) AS candidata
 ORDER BY candidata.prioridade, candidata.id
 LIMIT 1;

-- Conflito com outra pessoa ou conta falha com mensagem clara antes de qualquer escrita.
-- A seed não apaga nem mescla pessoa/conta: aponta os ids em conflito e o operador decide.
DO $$
DECLARE
    v_login TEXT;
    v_email TEXT;
    v_pessoa BIGINT;
    v_conflitos TEXT;
    v_ids TEXT;
BEGIN
    SELECT login, email INTO v_login, v_email FROM seed_dev_alvo;
    SELECT id INTO v_pessoa FROM seed_dev_pessoa;

    WITH conflito AS (
        SELECT format(
                   'seed dev: e-mail %s já pertence à pessoa %s (contas: %s); a pessoa de dev reconhecida é %s',
                   v_email, p.id,
                   COALESCE((SELECT string_agg(format('%s [id=%s vaga=%s]', a.login, a.id, a.slot), ', ' ORDER BY a.slot)
                               FROM game.account a WHERE a.person_id = p.id), 'nenhuma'),
                   COALESCE(v_pessoa::TEXT, 'nenhuma')) AS detalhe,
               p.id AS pessoa_id
          FROM portal.person p
         WHERE p.email_fold = lower(v_email) AND p.id IS DISTINCT FROM v_pessoa
        UNION ALL
        SELECT format(
                   'seed dev: login %s já pertence à conta %s [id=%s vaga=%s] da pessoa %s',
                   v_login, a.login, a.id, a.slot, a.person_id),
               a.person_id
          FROM game.account a
         WHERE a.login_fold = lower(v_login)
           AND NOT (a.person_id IS NOT DISTINCT FROM v_pessoa AND a.slot = 1)
    )
    SELECT string_agg(detalhe, E'\n'),
           (SELECT string_agg(DISTINCT pessoa_id::TEXT, ', ' ORDER BY pessoa_id::TEXT) FROM conflito)
      INTO v_conflitos, v_ids
      FROM conflito;

    IF v_conflitos IS NOT NULL THEN
        RAISE EXCEPTION '%', format(
            E'%s\nResolução manual (a seed não apaga nem mescla dados): consulte os ids com '
            'SELECT p.id, p.email, a.id AS conta_id, a.login, a.slot '
            'FROM portal.person p LEFT JOIN game.account a ON a.person_id = p.id '
            'WHERE p.id IN (%s); se o conflito for sobra da seed antiga, '
            'remova ou renomeie a sobra em transação própria e reaplique as seeds.',
            v_conflitos, v_ids);
    END IF;
END
$$;

INSERT INTO portal.person (email, password_hash, role, status, email_verified_at)
SELECT alvo.email, :'login_password_hash', 'member', 'active', now()
  FROM seed_dev_alvo alvo
 WHERE NOT EXISTS (SELECT 1 FROM seed_dev_pessoa);

INSERT INTO seed_dev_pessoa (id)
SELECT p.id
  FROM portal.person p
  JOIN seed_dev_alvo alvo ON p.email_fold = lower(alvo.email)
 WHERE NOT EXISTS (SELECT 1 FROM seed_dev_pessoa);

UPDATE portal.person p
   SET email = alvo.email,
       password_hash = :'login_password_hash'
  FROM seed_dev_pessoa s, seed_dev_alvo alvo
 WHERE p.id = s.id;

UPDATE game.account a
   SET login = alvo.login,
       password_hash = :'login_password_hash',
       pin_hash = :'login_pin_hash',
       role = 'player',
       status = 'active',
       closed_at = NULL
  FROM seed_dev_pessoa s, seed_dev_alvo alvo
 WHERE a.person_id = s.id AND a.slot = 1;

INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash, role)
SELECT s.id, 1, alvo.login, :'login_password_hash', :'login_pin_hash', 'player'
  FROM seed_dev_pessoa s
 CROSS JOIN seed_dev_alvo alvo
 WHERE NOT EXISTS (
     SELECT 1 FROM game.account a WHERE a.person_id = s.id AND a.slot = 1
 );
