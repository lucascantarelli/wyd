-- SEED: canais e servidores de desenvolvimento (`game.server_channel`). Fora da série de migrations.
-- Grupo 1 = uma instalação; canal 0 é a linha de status do `serv00.htm`, canal 1 é o normal
-- e canal 2 é o verde/novato. Hosts de dev no eth0 do WSL: .142 = status/canal 1,
-- .143 = canal 2. O cliente 7662 disca 8281 fixo nos dois hosts; o override publica o
-- canal 2 em .143:8281 -> 8282.
--
-- Idempotente: a chave natural é (group_id, channel). Host, status_url, papel e nota convergem
-- a cada execução; lotação e manutenção locais não são sobrescritas.

INSERT INTO game.server_channel
    (group_id, channel, host, status_url, enabled, max_players, maintenance, role, note)
VALUES
    (1, 0, '172.25.163.142', 'http://172.25.163.142/serv00.htm', TRUE, NULL, NULL, NULL,
     'status do grupo 1: 172.25.163.142:80'),
    (1, 1, '172.25.163.142', '', TRUE, 1000, FALSE, 'normal',
     'canal normal: 172.25.163.142:8281, 1000 sessões, sem manutenção'),
    (1, 2, '172.25.163.143', '', TRUE, 1000, FALSE, 'verde',
     'canal verde (novato): 172.25.163.143:8281, 1000 sessões, sem manutenção')
ON CONFLICT (group_id, channel) DO UPDATE SET
    host = EXCLUDED.host,
    status_url = EXCLUDED.status_url,
    role = EXCLUDED.role,
    note = EXCLUDED.note;
