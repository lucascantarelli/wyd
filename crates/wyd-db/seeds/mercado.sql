\getenv admin_email WYD_ADMIN_EMAIL
\getenv admin_accounts WYD_ADMIN_ACCOUNTS
\set login_account admin6

CREATE TEMP TABLE seed_staff (ordem SMALLINT PRIMARY KEY, login TEXT NOT NULL);
INSERT INTO seed_staff
SELECT ordem::SMALLINT, login
  FROM jsonb_array_elements_text(:'admin_accounts'::JSONB)
       WITH ORDINALITY AS t(login, ordem);

-- SEED: mercado. Fora da série de migrations.
-- Carteira, extrato, anúncio, custódia, lance, transação, avaliação, notificação e disputa.
-- Depende de `portal.sql` (crédito e débito de doação), `personagens.sql` (personagem e item)
-- e de `conteudo.sql` (catálogo de item).
-- Idempotente: chave natural em carteira, extrato, taxa, transação e reputação; os blocos sem
-- chave natural usam checagem por linha. Antes de recarregar, remove anúncio de fixture órfão
-- (personagem ou conta inexistente) e as linhas que dependem dele. O arquivo roda numa transação.

-- 1. Regra de taxa: 500 bps até 30 de novembro, 300 bps desde 1 de dezembro.
INSERT INTO portal.market_fee_rule (fee_bps, effective_from, created_by_person_id, note)
SELECT v.fee_bps, v.effective_from, p.id, v.note
  FROM (VALUES
    (500, TIMESTAMPTZ '2026-11-01 00:00+00', 'taxa de lançamento do mercado'),
    (300, TIMESTAMPTZ '2026-12-01 00:00+00', 'redução da taxa na temporada de inverno')
  ) AS v(fee_bps, effective_from, note)
  JOIN portal.person p ON p.email_fold = lower(:'admin_email')
ON CONFLICT (effective_from) DO NOTHING;

-- 2. Carteira: saldo = crédito de doação menos débito de doação.
INSERT INTO portal.market_wallet (account_id, balance)
SELECT a.id, v.balance
  FROM (VALUES
    ((SELECT login FROM seed_staff WHERE ordem = 1),  3800::BIGINT),
    ((SELECT login FROM seed_staff WHERE ordem = 2),  2500::BIGINT),
    ((SELECT login FROM seed_staff WHERE ordem = 3),  2000::BIGINT),
    ((SELECT login FROM seed_staff WHERE ordem = 4),     0::BIGINT),
    ((SELECT login FROM seed_staff WHERE ordem = 5),     0::BIGINT),
    (:'login_account', 7500::BIGINT)
  ) AS v(login, balance)
  JOIN game.account a ON a.login_fold = lower(v.login)
ON CONFLICT (account_id) DO NOTHING;

-- 2.1 Remove o fixture órfão de uma execução anterior. `market_listing` não tem FK para
-- personagem nem conta; sem esta limpeza, um `person` apagado deixa anúncio apontando para
-- `character_id` que não existe e a custódia falha na FK.
DELETE FROM portal.market_dispute d
 USING portal.market_transaction t, portal.market_listing l
 WHERE d.transaction_id = t.id AND t.listing_id = l.id
   AND (NOT EXISTS (SELECT 1 FROM game.character c WHERE c.id = l.character_id)
        OR NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = l.seller_account_id));
DELETE FROM portal.market_review r
 USING portal.market_transaction t, portal.market_listing l
 WHERE r.transaction_id = t.id AND t.listing_id = l.id
   AND (NOT EXISTS (SELECT 1 FROM game.character c WHERE c.id = l.character_id)
        OR NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = l.seller_account_id));
DELETE FROM portal.market_transaction t
 USING portal.market_listing l
 WHERE t.listing_id = l.id
   AND (NOT EXISTS (SELECT 1 FROM game.character c WHERE c.id = l.character_id)
        OR NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = l.seller_account_id));
DELETE FROM portal.market_bid b
 USING portal.market_listing l
 WHERE b.listing_id = l.id
   AND (NOT EXISTS (SELECT 1 FROM game.character c WHERE c.id = l.character_id)
        OR NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = l.seller_account_id));
DELETE FROM portal.market_notification n
 WHERE n.ref_kind = 'anuncio'
   AND NOT EXISTS (SELECT 1 FROM portal.market_listing l WHERE l.id = n.ref_id);
DELETE FROM portal.market_notification n
 WHERE n.ref_kind = 'transacao'
   AND NOT EXISTS (SELECT 1 FROM portal.market_transaction t WHERE t.id = n.ref_id);
DELETE FROM portal.market_review r
 WHERE NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = r.reviewer_account_id)
    OR NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = r.seller_account_id);
DELETE FROM portal.market_dispute d
 WHERE NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = d.opened_by_account_id);
DELETE FROM portal.market_transaction t
 WHERE NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = t.buyer_account_id)
    OR NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = t.seller_account_id);
DELETE FROM portal.market_bid b
 WHERE NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = b.bidder_account_id);
DELETE FROM portal.market_notification n
 WHERE NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = n.account_id);
DELETE FROM portal.market_reputation r
 WHERE NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = r.account_id);
DELETE FROM portal.market_ledger l
 WHERE NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = l.account_id);
DELETE FROM portal.market_wallet w
 WHERE NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = w.account_id);
DELETE FROM game.market_escrow e
 WHERE NOT EXISTS (SELECT 1 FROM portal.market_listing l WHERE l.id = e.listing_ref);
DELETE FROM portal.market_listing l
 WHERE NOT EXISTS (SELECT 1 FROM game.character c WHERE c.id = l.character_id)
    OR NOT EXISTS (SELECT 1 FROM game.account a WHERE a.id = l.seller_account_id);

-- 3. Anúncios: 6 de venda (3 ativos, 1 vendido, 1 cancelado, 1 em disputa)
-- e 4 de leilão (3 ativos, 1 vendido). Nascem em rascunho para receber a custódia.
-- O personagem é a linha semeada da conta, vaga e nome ativos (`personagens.sql`), não homônimo.
INSERT INTO portal.market_listing
    (seller_account_id, character_id, item_index, item_kind_slug, qty, refine, ancient,
     gem_effect, gem_value, flags, kind, price, buyout_price, fee_bps, ends_at,
     status, view_count, created_at)
SELECT a.id, c.id, v.item_index, cat.kind_slug, 1,
       CASE WHEN v.item_index = 591 THEN 10 WHEN v.item_index = 1103 THEN 11 ELSE 0 END,
       FALSE, 0, 0, 0,
       v.kind, v.price, v.buyout, 300,
       v.ends_at, 'rascunho', v.views,
       v.created_at
  FROM (VALUES
    ((SELECT login FROM seed_staff WHERE ordem = 5),  'Hercules', 1::SMALLINT, 400,  'venda',  120000::BIGINT, NULL::BIGINT,        NULL::TIMESTAMPTZ, 12, TIMESTAMPTZ '2026-12-01 09:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 2),  'Sylph', 0, 401,  'venda',  150000::BIGINT, NULL::BIGINT,        NULL::TIMESTAMPTZ,  7, TIMESTAMPTZ '2026-12-02 09:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 3),  'Fenrir', 0, 405,  'venda',   90000::BIGINT, NULL::BIGINT,        NULL::TIMESTAMPTZ,  3, TIMESTAMPTZ '2026-12-03 09:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 4),  'Artemis',  0, 428,  'venda',  250000::BIGINT, NULL::BIGINT,        NULL::TIMESTAMPTZ, 25, TIMESTAMPTZ '2026-12-04 09:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 5),  'Hercules', 0, 572,  'venda',  500000::BIGINT, NULL::BIGINT,        NULL::TIMESTAMPTZ,  4, TIMESTAMPTZ '2026-12-05 09:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 1),  'Aegis',  0, 1103, 'venda',  300000::BIGINT, NULL::BIGINT,        NULL::TIMESTAMPTZ, 18, TIMESTAMPTZ '2026-12-06 09:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 2),  'Sylph', 0, 591,  'leilao', 400000::BIGINT, 700000::BIGINT,      TIMESTAMPTZ '2026-12-20 18:00+00', 40, TIMESTAMPTZ '2026-12-07 09:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 3),  'Fenrir', 0, 1225, 'leilao', 350000::BIGINT, 600000::BIGINT,      TIMESTAMPTZ '2026-12-20 18:30+00', 15, TIMESTAMPTZ '2026-12-08 09:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 5),  'Hercules', 1, 2694, 'leilao', 200000::BIGINT, 450000::BIGINT,      TIMESTAMPTZ '2026-12-21 18:00+00',  9, TIMESTAMPTZ '2026-12-09 09:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 4),  'Artemis',  0, 1115, 'leilao', 450000::BIGINT, 800000::BIGINT,      TIMESTAMPTZ '2026-12-10 18:00+00', 30, TIMESTAMPTZ '2026-12-10 09:00+00')
  ) AS v(seller, personagem, slot, item_index, kind, price, buyout, ends_at, views, created_at)
  JOIN game.account a ON a.login_fold = lower(v.seller)
  JOIN game.character c ON c.account_id = a.id
                       AND c.slot = v.slot
                       AND c.name = v.personagem
                       AND c.deleted_at IS NULL
  JOIN content.item_catalog cat ON cat.item_index = v.item_index
 WHERE NOT EXISTS (
       SELECT 1 FROM portal.market_listing x
        WHERE x.item_index = v.item_index AND x.created_at = v.created_at);

-- 4. Custódia: uma por anúncio. O estado acompanha o desfecho do anúncio.
-- O anúncio 1103 diz refino 11, mas a custódia guarda o item real com refino 10:
-- é essa diferença que sustenta a disputa descrita no bloco 11.
INSERT INTO game.market_escrow
    (character_id, item_index, qty, refine, ancient, gem_effect, gem_value, flags,
     state, listing_ref, idempotency_key, created_at, closed_at)
SELECT l.character_id, l.item_index, l.qty,
       CASE WHEN l.item_index = 1103 THEN 10 ELSE l.refine END,
       l.ancient, l.gem_effect, l.gem_value,
       l.flags, v.state, l.id, 'dev-escrow-' || l.id, l.created_at, v.closed_at
  FROM portal.market_listing l
  JOIN (VALUES
    (400,  'retido',    NULL::TIMESTAMPTZ),
    (401,  'retido',    NULL::TIMESTAMPTZ),
    (405,  'retido',    NULL::TIMESTAMPTZ),
    (428,  'entregue',  TIMESTAMPTZ '2026-12-10 12:00+00'),
    (572,  'devolvido', TIMESTAMPTZ '2026-12-11 09:00+00'),
    (1103, 'entregue',  TIMESTAMPTZ '2026-12-11 15:00+00'),
    (591,  'retido',    NULL::TIMESTAMPTZ),
    (1225, 'retido',    NULL::TIMESTAMPTZ),
    (2694, 'retido',    NULL::TIMESTAMPTZ),
    (1115, 'entregue',  TIMESTAMPTZ '2026-12-12 12:00+00')
  ) AS v(item_index, state, closed_at) ON v.item_index = l.item_index
 WHERE NOT EXISTS (
       SELECT 1 FROM game.market_escrow e WHERE e.listing_ref = l.id)
ON CONFLICT (idempotency_key) DO NOTHING;

-- 5. Desfecho de cada anúncio: status final e referência da custódia.
UPDATE portal.market_listing l
   SET status = v.status,
       escrow_ref = e.id
  FROM (VALUES
    (400, 'ativo'), (401, 'ativo'), (405, 'ativo'),
    (428, 'vendido'), (572, 'cancelado'), (1103, 'disputa'),
    (591, 'ativo'), (1225, 'ativo'), (2694, 'ativo'), (1115, 'vendido')
  ) AS v(item_index, status),
  game.market_escrow e
 WHERE l.item_index = v.item_index
   AND e.item_index = v.item_index
   AND e.listing_ref = l.id;

-- 6. Extrato: a soma por conta bate com o saldo da carteira. As chaves de idempotência da
-- conta de dev são estáveis (não derivam do login): trocar `WYD_SERVER_LOGIN_USER` preserva a
-- mesma conta e o mesmo extrato. Chaves antigas derivadas do login são removidas antes para
-- não duplicar linhas.
DELETE FROM portal.market_ledger l
 USING game.account a
 WHERE l.account_id = a.id
   AND a.login_fold = lower(:'login_account')
   AND l.idempotency_key LIKE 'dev-ledger-%'
   AND l.idempotency_key NOT IN (
       'dev-ledger-dev-recarga',
       'dev-ledger-dev-venda',
       'dev-ledger-dev-compra',
       'dev-ledger-dev-taxa',
       'dev-ledger-dev-retencao'
   );

INSERT INTO portal.market_ledger
    (account_id, kind, amount, balance_after, ref_kind, ref_id, idempotency_key, created_at)
SELECT a.id, v.kind, v.amount, v.balance_after,
       CASE WHEN l.id IS NULL THEN NULL ELSE 'anuncio' END,
       l.id, v.idem, v.created_at
  FROM (VALUES
    ((SELECT login FROM seed_staff WHERE ordem = 1),  'recarga',          5000::BIGINT, 5000::BIGINT, NULL::INTEGER, 'dev-ledger-staff1-recarga',   TIMESTAMPTZ '2026-12-01 11:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 1),  'compra',          -1000::BIGINT, 4000::BIGINT, 400::INTEGER,  'dev-ledger-staff1-compra',    TIMESTAMPTZ '2026-12-02 11:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 1),  'taxa',              -50::BIGINT, 3950::BIGINT, NULL::INTEGER, 'dev-ledger-staff1-taxa',      TIMESTAMPTZ '2026-12-02 11:01+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 1),  'retencao_lance',   -150::BIGINT, 3800::BIGINT, 591::INTEGER,  'dev-ledger-staff1-retencao',  TIMESTAMPTZ '2026-12-03 11:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 2),  'recarga',          3000::BIGINT, 3000::BIGINT, NULL::INTEGER, 'dev-ledger-staff2-recarga',   TIMESTAMPTZ '2026-12-02 11:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 2),  'compra',           -400::BIGINT, 2600::BIGINT, 401::INTEGER,  'dev-ledger-staff2-compra',    TIMESTAMPTZ '2026-12-04 11:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 2),  'taxa',             -100::BIGINT, 2500::BIGINT, NULL::INTEGER, 'dev-ledger-staff2-taxa',      TIMESTAMPTZ '2026-12-04 11:01+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 3),  'recarga',          2000::BIGINT, 2000::BIGINT, NULL::INTEGER, 'dev-ledger-staff3-recarga',   TIMESTAMPTZ '2026-12-04 11:00+00'),
    (:'login_account', 'recarga',         10000::BIGINT, 10000::BIGINT, NULL::INTEGER, 'dev-ledger-dev-recarga',  TIMESTAMPTZ '2026-12-03 11:00+00'),
    (:'login_account', 'venda',            1500::BIGINT, 11500::BIGINT, NULL::INTEGER, 'dev-ledger-dev-venda',    TIMESTAMPTZ '2026-12-05 11:00+00'),
    (:'login_account', 'compra',          -2000::BIGINT, 9500::BIGINT, 428::INTEGER,  'dev-ledger-dev-compra',   TIMESTAMPTZ '2026-12-06 11:00+00'),
    (:'login_account', 'taxa',             -100::BIGINT, 9400::BIGINT, NULL::INTEGER, 'dev-ledger-dev-taxa',     TIMESTAMPTZ '2026-12-06 11:01+00'),
    (:'login_account', 'retencao_lance',  -1900::BIGINT, 7500::BIGINT, 2694::INTEGER, 'dev-ledger-dev-retencao', TIMESTAMPTZ '2026-12-07 11:00+00')
  ) AS v(login, kind, amount, balance_after, ref_item, idem, created_at)
  JOIN game.account a ON a.login_fold = lower(v.login)
  LEFT JOIN portal.market_listing l ON l.item_index = v.ref_item
ON CONFLICT (idempotency_key) DO NOTHING;

-- 7. Lances: 8 no total — 7 nos três leilões ativos (dois no mais caro) e 1 no vendido.
INSERT INTO portal.market_bid (listing_id, bidder_account_id, amount, status, created_at)
SELECT l.id, a.id, v.amount, v.status, v.created_at
  FROM (VALUES
    (591::INTEGER,  (SELECT login FROM seed_staff WHERE ordem = 1),  420000::BIGINT, 'superado', TIMESTAMPTZ '2026-12-08 10:00+00'),
    (591::INTEGER,  :'login_account', 440000::BIGINT, 'ativo',    TIMESTAMPTZ '2026-12-09 10:00+00'),
    (1225::INTEGER, (SELECT login FROM seed_staff WHERE ordem = 1),  370000::BIGINT, 'superado', TIMESTAMPTZ '2026-12-09 11:00+00'),
    (1225::INTEGER, :'login_account', 390000::BIGINT, 'ativo',    TIMESTAMPTZ '2026-12-10 11:00+00'),
    (2694::INTEGER, (SELECT login FROM seed_staff WHERE ordem = 2),  220000::BIGINT, 'superado', TIMESTAMPTZ '2026-12-09 12:00+00'),
    (2694::INTEGER, (SELECT login FROM seed_staff WHERE ordem = 4),  240000::BIGINT, 'superado', TIMESTAMPTZ '2026-12-10 12:00+00'),
    (2694::INTEGER, (SELECT login FROM seed_staff WHERE ordem = 5),  260000::BIGINT, 'ativo',    TIMESTAMPTZ '2026-12-11 12:00+00'),
    (1115::INTEGER, (SELECT login FROM seed_staff WHERE ordem = 2),  450000::BIGINT, 'vencedor', TIMESTAMPTZ '2026-12-10 17:00+00')
  ) AS v(item_index, bidder, amount, status, created_at)
  JOIN portal.market_listing l ON l.item_index = v.item_index
  JOIN game.account a ON a.login_fold = lower(v.bidder)
 WHERE NOT EXISTS (
       SELECT 1 FROM portal.market_bid b
        WHERE b.listing_id = l.id AND b.bidder_account_id = a.id
          AND b.amount = v.amount AND b.created_at = v.created_at);

-- 8. Cada anúncio conta os lances; o ativo aponta para o maior lance ainda de pé.
UPDATE portal.market_listing l
   SET bid_count = (SELECT count(*) FROM portal.market_bid b WHERE b.listing_id = l.id),
       current_bid_id = (SELECT b.id FROM portal.market_bid b
                          WHERE b.listing_id = l.id AND b.status = 'ativo'
                          ORDER BY b.amount DESC LIMIT 1)
 WHERE EXISTS (SELECT 1 FROM portal.market_bid b WHERE b.listing_id = l.id);

-- 9. Transações: duas vendas diretas e um leilão encerrado.
INSERT INTO portal.market_transaction
    (listing_id, buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount,
     fee_bps, escrow_ref, settled_at, idempotency_key)
SELECT l.id, b.id, l.seller_account_id, v.price, v.fee, v.price - v.fee,
       300, e.id, v.settled_at, v.idem
  FROM (VALUES
    (428::INTEGER,  :'login_account',  250000::BIGINT, 7500::BIGINT,  TIMESTAMPTZ '2026-12-10 12:00+00', 'dev-tx-428'),
    (1103::INTEGER, (SELECT login FROM seed_staff WHERE ordem = 2),   300000::BIGINT, 9000::BIGINT,  TIMESTAMPTZ '2026-12-11 15:00+00', 'dev-tx-1103'),
    (1115::INTEGER, (SELECT login FROM seed_staff WHERE ordem = 2),   450000::BIGINT, 13500::BIGINT, TIMESTAMPTZ '2026-12-12 12:00+00', 'dev-tx-1115')
  ) AS v(item_index, buyer, price, fee, settled_at, idem)
  JOIN portal.market_listing l ON l.item_index = v.item_index
  JOIN game.account b ON b.login_fold = lower(v.buyer)
  JOIN game.market_escrow e ON e.listing_ref = l.id
ON CONFLICT (listing_id) DO NOTHING;

-- 10. A custódia entregue aponta para a transação que a fechou.
UPDATE game.market_escrow e
   SET transaction_ref = t.id
  FROM portal.market_transaction t
 WHERE t.escrow_ref = e.id;

-- 11. Disputa: o comprador do anúncio 1103 abriu disputa por item divergente.
INSERT INTO portal.market_dispute
    (transaction_id, opened_by_account_id, reason_code, description, state, created_at)
SELECT t.id, a.id, 'divergente',
       'O elmo recebido veio com refino 10, e o anúncio dizia 11.',
       'aberta', TIMESTAMPTZ '2026-12-11 18:00+00'
  FROM portal.market_transaction t
  JOIN portal.market_listing l ON l.id = t.listing_id AND l.item_index = 1103
  JOIN game.account a ON a.login = (SELECT login FROM seed_staff WHERE ordem = 2)
 WHERE NOT EXISTS (
       SELECT 1 FROM portal.market_dispute d
        WHERE d.transaction_id = t.id AND d.state = 'aberta')
ON CONFLICT (transaction_id) WHERE state = 'aberta' DO NOTHING;

-- 12. Avaliação: uma por transação. A do anúncio em disputa tem nota baixa.
INSERT INTO portal.market_review
    (transaction_id, reviewer_account_id, seller_account_id, rating, comment, created_at)
SELECT t.id, t.buyer_account_id, t.seller_account_id, v.rating, v.comment, v.created_at
  FROM (VALUES
    (428::INTEGER,  5::SMALLINT, 'Entrega rápida e item como anunciado.', TIMESTAMPTZ '2026-12-10 13:00+00'),
    (1103::INTEGER, 3::SMALLINT, 'Refino veio diferente do anúncio.',      TIMESTAMPTZ '2026-12-11 19:00+00'),
    (1115::INTEGER, 4::SMALLINT, 'Demorou um pouco, mas chegou certo.',    TIMESTAMPTZ '2026-12-12 13:00+00')
  ) AS v(item_index, rating, comment, created_at)
  JOIN portal.market_listing l ON l.item_index = v.item_index
  JOIN portal.market_transaction t ON t.listing_id = l.id
ON CONFLICT (transaction_id) DO NOTHING;

-- 13. Reputação: contadores iguais às transações e às notas acima.
INSERT INTO portal.market_reputation
    (account_id, sales_completed, sales_disputed, disputes_lost, rating_sum, rating_count)
SELECT a.id, v.sales, v.disputed, v.lost, v.rating_sum, v.rating_count
  FROM (VALUES
    ((SELECT login FROM seed_staff WHERE ordem = 1),  0, 1, 0, 3::BIGINT, 1),
    ((SELECT login FROM seed_staff WHERE ordem = 2),  0, 0, 0, 0::BIGINT, 0),
    ((SELECT login FROM seed_staff WHERE ordem = 3),  0, 0, 0, 0::BIGINT, 0),
    ((SELECT login FROM seed_staff WHERE ordem = 4),  2, 0, 0, 9::BIGINT, 2),
    ((SELECT login FROM seed_staff WHERE ordem = 5),  0, 0, 0, 0::BIGINT, 0),
    (:'login_account', 0, 0, 0, 0::BIGINT, 0)
  ) AS v(login, sales, disputed, lost, rating_sum, rating_count)
  JOIN game.account a ON a.login_fold = lower(v.login)
ON CONFLICT (account_id) DO NOTHING;

-- 14. Notificações: duas não lidas, quatro lidas. `ref_id` aponta para o anúncio ou
-- para a transação, nunca para o `item_index`.
INSERT INTO portal.market_notification (account_id, kind, ref_kind, ref_id, read_at, created_at)
SELECT a.id, v.kind, v.ref_kind,
       CASE v.ref_kind WHEN 'anuncio' THEN l.id ELSE t.id END,
       v.read_at, v.created_at
  FROM (VALUES
    ((SELECT login FROM seed_staff WHERE ordem = 2),  'lance_recebido',     'anuncio',   591,  NULL::TIMESTAMPTZ,                 TIMESTAMPTZ '2026-12-10 10:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 1),  'lance_superado',     'anuncio',   591,  NULL::TIMESTAMPTZ,                 TIMESTAMPTZ '2026-12-10 10:05+00'),
    (:'login_account', 'arrematado',         'anuncio',   428,  TIMESTAMPTZ '2026-12-10 12:05+00', TIMESTAMPTZ '2026-12-10 12:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 4),  'vendido',            'anuncio',   428,  TIMESTAMPTZ '2026-12-10 12:30+00', TIMESTAMPTZ '2026-12-10 12:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 1),  'disputa_aberta',     'transacao', 1103, TIMESTAMPTZ '2026-12-11 18:30+00', TIMESTAMPTZ '2026-12-11 18:00+00'),
    ((SELECT login FROM seed_staff WHERE ordem = 1),  'avaliacao_recebida', 'transacao', 1103, TIMESTAMPTZ '2026-12-11 19:30+00', TIMESTAMPTZ '2026-12-11 19:00+00')
  ) AS v(login, kind, ref_kind, item_index, read_at, created_at)
  JOIN game.account a ON a.login_fold = lower(v.login)
  JOIN portal.market_listing l ON l.item_index = v.item_index
  LEFT JOIN portal.market_transaction t ON t.listing_id = l.id
 WHERE (v.ref_kind = 'anuncio' OR t.id IS NOT NULL)
   AND NOT EXISTS (
       SELECT 1 FROM portal.market_notification n
        WHERE n.account_id = a.id AND n.kind = v.kind AND n.created_at = v.created_at);

-- 15. Preços-base do catálogo: `game.item_price` usa o override global `npc_id = 0`.
-- Itens com `base_price = 0` ficam sem linha (D-P9 do perfil-dos-personagens-admin).
INSERT INTO game.item_price (item_index, npc_id, buy_price, sell_price)
SELECT item_index, 0, base_price, base_price
  FROM content.item_catalog
 WHERE base_price > 0
ON CONFLICT (item_index, npc_id) DO NOTHING;
