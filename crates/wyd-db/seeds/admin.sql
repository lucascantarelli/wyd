\getenv admin_email WYD_ADMIN_EMAIL
\getenv admin_accounts WYD_ADMIN_ACCOUNTS
\getenv login_account WYD_SERVER_LOGIN_USER

CREATE TEMP TABLE seed_staff (ordem SMALLINT PRIMARY KEY, login TEXT NOT NULL);
INSERT INTO seed_staff
SELECT ordem::SMALLINT, login
  FROM jsonb_array_elements_text(:'admin_accounts'::JSONB)
       WITH ORDINALITY AS t(login, ordem);

-- SEED: admin. Fora da série de migrations.
-- Operação do gateway: fila de entrega, idempotência, auditoria, tentativa de login e
-- histórico de configuração. Depende de `personagens.sql` (conta e personagem).
-- Idempotente: fila e idempotência pela chave única; auditoria, login, revisão e mudança de
-- configuração usam checagem por linha, então uma tabela parcialmente apagada é completada.

-- 1. Fila de entrega: 10 pedidos, entre aplicados, pendentes e falhos.
-- O personagem é a linha semeada da conta, vaga e nome ativos (`personagens.sql`), não homônimo.
INSERT INTO ops.delivery_queue
    (idempotency_key, kind, account_id, character_id, item_index, qty, gold_amount, level_delta,
     status, attempt_count, claimed_at, closed_at, failure_reason, created_by_person_id, created_at)
SELECT v.idem::UUID, v.kind, a.id, c.id, v.item_index, v.qty, v.gold_amount, v.level_delta,
       v.status, v.attempts, v.claimed_at, v.closed_at, v.failure_reason, p.id, v.created_at
  FROM (VALUES
    ('aaaaaaaa-0000-4000-8000-000000000001', 'item',  (SELECT login FROM seed_staff WHERE ordem = 1),  'Aegis', 0::SMALLINT, 591::INTEGER, 1::INTEGER, NULL::BIGINT,  NULL::INTEGER,
     'applied', 1::SMALLINT, TIMESTAMPTZ '2026-12-10 10:00+00', TIMESTAMPTZ '2026-12-10 10:05+00', NULL, TIMESTAMPTZ '2026-12-10 09:59+00'),
    ('aaaaaaaa-0000-4000-8000-000000000002', 'item',  (SELECT login FROM seed_staff WHERE ordem = 2),  'Sylph', 0, 400::INTEGER, 5::INTEGER, NULL::BIGINT,  NULL::INTEGER,
     'pending', 0::SMALLINT, NULL::TIMESTAMPTZ, NULL::TIMESTAMPTZ, NULL, TIMESTAMPTZ '2026-12-11 09:00+00'),
    ('aaaaaaaa-0000-4000-8000-000000000003', 'gold',  (SELECT login FROM seed_staff WHERE ordem = 3),  NULL,          NULL::SMALLINT, NULL::INTEGER, NULL::INTEGER, 500000::BIGINT, NULL::INTEGER,
     'applied', 1::SMALLINT, TIMESTAMPTZ '2026-12-09 10:00+00', TIMESTAMPTZ '2026-12-09 10:01+00', NULL, TIMESTAMPTZ '2026-12-09 09:59+00'),
    ('aaaaaaaa-0000-4000-8000-000000000004', 'gold',  :'login_account', NULL,          NULL, NULL::INTEGER, NULL::INTEGER, 250000::BIGINT, NULL::INTEGER,
     'pending', 0::SMALLINT, NULL::TIMESTAMPTZ, NULL::TIMESTAMPTZ, NULL, TIMESTAMPTZ '2026-12-11 10:00+00'),
    ('aaaaaaaa-0000-4000-8000-000000000005', 'level', (SELECT login FROM seed_staff WHERE ordem = 1), 'Aegis',       1, NULL::INTEGER, NULL::INTEGER, NULL::BIGINT,   5::INTEGER,
     'applied', 1::SMALLINT, TIMESTAMPTZ '2026-12-08 10:00+00', TIMESTAMPTZ '2026-12-08 10:02+00', NULL, TIMESTAMPTZ '2026-12-08 09:59+00'),
    ('aaaaaaaa-0000-4000-8000-000000000006', 'level', (SELECT login FROM seed_staff WHERE ordem = 1),  'Aegis',       1, NULL::INTEGER, NULL::INTEGER, NULL::BIGINT,  10::INTEGER,
     'failed',  2::SMALLINT, TIMESTAMPTZ '2026-12-08 11:00+00', TIMESTAMPTZ '2026-12-08 11:03+00', 'limite de nível do personagem', TIMESTAMPTZ '2026-12-08 10:59+00'),
    ('aaaaaaaa-0000-4000-8000-000000000007', 'item',  (SELECT login FROM seed_staff WHERE ordem = 4),  'Artemis',  0, 428::INTEGER, 1::INTEGER, NULL::BIGINT,  NULL::INTEGER,
     'failed',  1::SMALLINT, TIMESTAMPTZ '2026-12-09 12:00+00', TIMESTAMPTZ '2026-12-09 12:01+00', 'item recusado pelo save', TIMESTAMPTZ '2026-12-09 11:59+00'),
    ('aaaaaaaa-0000-4000-8000-000000000008', 'gold',  (SELECT login FROM seed_staff WHERE ordem = 5),  NULL,          NULL, NULL::INTEGER, NULL::INTEGER, 100000::BIGINT, NULL::INTEGER,
     'pending', 0::SMALLINT, NULL::TIMESTAMPTZ, NULL::TIMESTAMPTZ, NULL, TIMESTAMPTZ '2026-12-12 09:00+00'),
    ('aaaaaaaa-0000-4000-8000-000000000009', 'item',  (SELECT login FROM seed_staff WHERE ordem = 3), 'Fenrir',      1, 591::INTEGER, 1::INTEGER, NULL::BIGINT,  NULL::INTEGER,
     'applied', 1::SMALLINT, TIMESTAMPTZ '2026-12-10 14:00+00', TIMESTAMPTZ '2026-12-10 14:01+00', NULL, TIMESTAMPTZ '2026-12-10 13:59+00'),
    ('aaaaaaaa-0000-4000-8000-00000000000a', 'gold',  (SELECT login FROM seed_staff WHERE ordem = 4),  NULL,          NULL, NULL::INTEGER, NULL::INTEGER, 75000::BIGINT,  NULL::INTEGER,
     'applied', 1::SMALLINT, TIMESTAMPTZ '2026-12-11 14:00+00', TIMESTAMPTZ '2026-12-11 14:01+00', NULL, TIMESTAMPTZ '2026-12-11 13:59+00')
  ) AS v(idem, kind, login, personagem, slot, item_index, qty, gold_amount, level_delta,
         status, attempts, claimed_at, closed_at, failure_reason, created_at)
  JOIN game.account a ON a.login = v.login
  LEFT JOIN game.character c ON c.account_id = a.id
                            AND c.slot = v.slot
                            AND c.name = v.personagem
                            AND c.deleted_at IS NULL
  JOIN portal.person p ON p.email_fold = lower(:'admin_email')
ON CONFLICT (idempotency_key) DO NOTHING;

-- 2. Idempotência do `wyd-admin`: três concluídas e duas em andamento.
INSERT INTO ops.idempotency_record
    (caller, method, route, key, body_sha256, state, status_code, response_body, created_at, closed_at)
SELECT v.caller, v.method, v.route, v.key, v.body_sha256, v.state, v.status_code,
       v.response_body, v.created_at, v.closed_at
  FROM (VALUES
    ('wyd-admin', 'POST', '/accounts',
     'idem-conta-teste01-0001', '943c464aabe2caf5d4a1c3dded32f419932af953d7efc287c93f8828635b8a2a',
     'completed', 201::SMALLINT, '{"ok": true}'::jsonb,
     TIMESTAMPTZ '2026-12-01 09:00+00', TIMESTAMPTZ '2026-12-01 09:05+00'),
    ('wyd-admin', 'POST', '/news',
     'idem-noticia-inverno-001', '5d9fedd869f0135ca62152f73facb4ebae9d8289ef34503e8bf82a0ab67893ba',
     'completed', 201::SMALLINT, '{"slug": "temporada-de-inverno-comeca"}'::jsonb,
     TIMESTAMPTZ '2026-12-10 08:00+00', TIMESTAMPTZ '2026-12-10 08:05+00'),
    ('wyd-admin', 'POST', '/deliveries',
     'idem-entrega-artur-0001', '27f2a9d9ad334705005053cc007a84db136fa2c8a0589b18738d695694caac5b',
     'completed', 202::SMALLINT, '{"ok": true}'::jsonb,
     TIMESTAMPTZ '2026-12-10 09:59+00', TIMESTAMPTZ '2026-12-10 10:00+00'),
    ('wyd-admin', 'POST', '/deliveries',
     'idem-entrega-selene-0002', '62ee3d08675e5a4f4a98ee6950b4ab5638fa502d33c86fecece2028b093e4aeb',
     'in_progress', NULL::SMALLINT, NULL::jsonb,
     TIMESTAMPTZ '2026-12-11 09:00+00', NULL::TIMESTAMPTZ),
    ('wyd-admin', 'PUT', '/config',
     'idem-config-taxa-0003', '5af8e0e30c774a6bb3421abad179462117ad72b4081b5f4850e92866344b0785',
     'in_progress', NULL::SMALLINT, NULL::jsonb,
     TIMESTAMPTZ '2026-12-11 10:00+00', NULL::TIMESTAMPTZ)
  ) AS v(caller, method, route, key, body_sha256, state, status_code, response_body, created_at, closed_at)
ON CONFLICT (caller, method, route, key) DO NOTHING;

-- 3. Auditoria: 20 eventos do staff, das contas e do sistema.
INSERT INTO ops.audit_log (occurred_at, actor_kind, actor_id, actor_ref, action, target, detail)
SELECT v.occurred_at, v.actor_kind,
       CASE v.actor_kind
         WHEN 'person'  THEN p.id
         WHEN 'account' THEN a.id
         ELSE NULL
       END,
       CASE WHEN v.actor_kind = 'system' THEN v.actor_key ELSE NULL END,
       v.action, v.target, v.detail
  FROM (VALUES
    (TIMESTAMPTZ '2026-12-01 09:00+00', 'person',  'staff', 'login',              'portal',        'login do staff no portal'),
    (TIMESTAMPTZ '2026-12-01 09:05+00', 'person',  'staff', 'news.publish',       'temporada-de-inverno-comeca', 'notícia publicada'),
    (TIMESTAMPTZ '2026-12-02 10:00+00', 'person',  'staff', 'login',              'portal',        'login do staff no portal'),
    (TIMESTAMPTZ '2026-12-02 10:10+00', 'person',  'staff', 'guide.publish',      'escolha-de-classe', 'guia publicado'),
    (TIMESTAMPTZ '2026-12-03 11:00+00', 'person',  'staff', 'credit.adjust',      'conta staff 1', 'crédito de 5000 na conta'),
    (TIMESTAMPTZ '2026-12-04 09:00+00', 'person',  'staff', 'login',              'portal',        'login do staff no portal'),
    (TIMESTAMPTZ '2026-12-04 09:20+00', 'person',  'staff', 'guide.publish',      'refino-de-item', 'guia publicado'),
    (TIMESTAMPTZ '2026-12-05 12:00+00', 'person',  'staff', 'ban.apply',          'ContaSuspeita', 'conta de teste suspensa por 24 horas'),
    (TIMESTAMPTZ '2026-12-06 13:00+00', 'person',  'staff', 'unban',              'ContaSuspeita', 'suspensão revertida'),
    (TIMESTAMPTZ '2026-12-07 14:00+00', 'person',  'staff', 'login',              'portal',        'login do staff no portal'),
    (TIMESTAMPTZ '2026-12-08 15:00+00', 'account', :'login_account',          'game.login',         'canal 1',       'entrada no canal normal'),
    (TIMESTAMPTZ '2026-12-08 15:05+00', 'account', (SELECT login FROM seed_staff WHERE ordem = 1), 'character.select',   'Aegis',          'personagem carregado'),
    (TIMESTAMPTZ '2026-12-09 09:00+00', 'person',  'staff', 'news.update',        'rebalanceamento-de-refino', 'resumo ajustado'),
    (TIMESTAMPTZ '2026-12-09 10:00+00', 'person',  'staff', 'delivery.enqueue',   'gold:conta staff 3', 'entrega de 500000 de ouro'),
    (TIMESTAMPTZ '2026-12-10 10:00+00', 'person',  'staff', 'delivery.enqueue',   'item:Aegis', 'entrega do Brinco de Athena'),
    (TIMESTAMPTZ '2026-12-10 12:00+00', 'account', (SELECT login FROM seed_staff WHERE ordem = 4), 'market.sell',        'anuncio:428',   'venda direta concluída'),
    (TIMESTAMPTZ '2026-12-11 15:00+00', 'account', (SELECT login FROM seed_staff WHERE ordem = 2), 'market.buy',         'anuncio:1103',  'compra direta concluída'),
    (TIMESTAMPTZ '2026-12-11 18:00+00', 'account', (SELECT login FROM seed_staff WHERE ordem = 2), 'market.dispute',     'transacao:1103', 'disputa aberta por item divergente'),
    (TIMESTAMPTZ '2026-12-12 03:00+00', 'system',  'ops:scheduler',    'maintenance.start',  'servidor',      'manutenção programada iniciada'),
    (TIMESTAMPTZ '2026-12-12 05:00+00', 'system',  'ops:scheduler',    'maintenance.end',    'servidor',      'manutenção programada concluída')
  ) AS v(occurred_at, actor_kind, actor_key, action, target, detail)
  LEFT JOIN portal.person p ON v.actor_kind = 'person'
  LEFT JOIN game.account a ON v.actor_kind = 'account' AND a.login = v.actor_key
 WHERE (v.actor_kind <> 'account' OR a.id IS NOT NULL)
   AND NOT EXISTS (
       SELECT 1 FROM ops.audit_log x
        WHERE x.occurred_at = v.occurred_at AND x.actor_kind = v.actor_kind
          AND x.action = v.action AND x.target = v.target);

-- 4. Tentativa de login: 8 linhas com o sha256 do identificador, nunca o valor em claro.
INSERT INTO ops.login_attempt (occurred_at, surface, identifier_hash, ip, result)
SELECT v.occurred_at, v.surface, v.identifier_hash, v.ip::INET, v.result
  FROM (VALUES
    (TIMESTAMPTZ '2026-12-10 08:00+00', 'portal', '943c464aabe2caf5d4a1c3dded32f419932af953d7efc287c93f8828635b8a2a', '127.0.0.1', 'bad_secret'),
    (TIMESTAMPTZ '2026-12-10 08:01+00', 'portal', '943c464aabe2caf5d4a1c3dded32f419932af953d7efc287c93f8828635b8a2a', '127.0.0.1', 'bad_secret'),
    (TIMESTAMPTZ '2026-12-10 08:05+00', 'portal', '27f2a9d9ad334705005053cc007a84db136fa2c8a0589b18738d695694caac5b', '127.0.0.1', 'unknown_identifier'),
    (TIMESTAMPTZ '2026-12-10 08:10+00', 'portal', '5d9fedd869f0135ca62152f73facb4ebae9d8289ef34503e8bf82a0ab67893ba', '127.0.0.1', 'bad_secret'),
    (TIMESTAMPTZ '2026-12-11 09:00+00', 'game',   '62ee3d08675e5a4f4a98ee6950b4ab5638fa502d33c86fecece2028b093e4aeb', '127.0.0.2', 'bad_secret'),
    (TIMESTAMPTZ '2026-12-11 09:01+00', 'game',   '62ee3d08675e5a4f4a98ee6950b4ab5638fa502d33c86fecece2028b093e4aeb', '127.0.0.2', 'locked'),
    (TIMESTAMPTZ '2026-12-11 09:05+00', 'game',   '5af8e0e30c774a6bb3421abad179462117ad72b4081b5f4850e92866344b0785', '127.0.0.2', 'unknown_identifier'),
    (TIMESTAMPTZ '2026-12-11 09:10+00', 'portal', '943c464aabe2caf5d4a1c3dded32f419932af953d7efc287c93f8828635b8a2a', '127.0.0.1', 'blocked')
  ) AS v(occurred_at, surface, identifier_hash, ip, result)
 WHERE NOT EXISTS (
       SELECT 1 FROM ops.login_attempt x
        WHERE x.occurred_at = v.occurred_at AND x.surface = v.surface
          AND x.identifier_hash = v.identifier_hash AND x.ip = v.ip::INET
          AND x.result = v.result);

-- 5. Revisão de configuração: duas revisões aplicadas, com autor.
INSERT INTO ops.config_revision (author_kind, author_id, note, created_at, applied_at)
SELECT 'person', p.id, v.note, v.created_at, v.applied_at
  FROM (VALUES
    ('dev: taxa do mercado e refino de inverno', TIMESTAMPTZ '2026-12-01 08:00+00', TIMESTAMPTZ '2026-12-01 08:05+00'),
    ('dev: ajuste de drop e imposto de Noatun',  TIMESTAMPTZ '2026-12-10 08:00+00', TIMESTAMPTZ '2026-12-10 08:05+00')
  ) AS v(note, created_at, applied_at)
  JOIN portal.person p ON p.email_fold = lower(:'admin_email')
 WHERE NOT EXISTS (
       SELECT 1 FROM ops.config_revision x
        WHERE x.note = v.note AND x.created_at = v.created_at);

-- 6. Mudanças das duas revisões: três por revisão, chave única dentro da revisão.
INSERT INTO ops.config_change
    (revision_id, target_schema, target_table, target_key, old_value, new_value)
SELECT r.id, v.target_schema, v.target_table, v.target_key, v.old_value, v.new_value
  FROM (VALUES
    ('dev: taxa do mercado e refino de inverno', 'content', 'refine_rate', 'dust:10',        '2800', '3000'),
    ('dev: taxa do mercado e refino de inverno', 'content', 'game_setting', 'drop:rate',     '100',  '110'),
    ('dev: taxa do mercado e refino de inverno', 'portal',  'market_fee_rule', 'effective_from=2026-12-01', '500', '300'),
    ('dev: ajuste de drop e imposto de Noatun',  'content', 'refine_rate', 'compose:12',       '350',  '400'),
    ('dev: ajuste de drop e imposto de Noatun',  'content', 'game_setting', 'drop:rate',       '110',  '120'),
    ('dev: ajuste de drop e imposto de Noatun',  'game',    'city',         'noatun:tax_rate_bps', '1000', '1200')
  ) AS v(revision_note, target_schema, target_table, target_key, old_value, new_value)
  JOIN ops.config_revision r ON r.note = v.revision_note
 WHERE NOT EXISTS (
       SELECT 1 FROM ops.config_change x
        WHERE x.revision_id = r.id AND x.target_schema = v.target_schema
          AND x.target_table = v.target_table AND x.target_key = v.target_key);
