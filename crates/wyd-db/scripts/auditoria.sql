-- Auditoria do banco da 0.1.0: ledger, integridade referencial, privilégios e leituras críticas.
-- Roda como `wyd` (superusuário de desenvolvimento) depois de `db-init`; qualquer violação
-- levanta exceção e faz o `psql` sair diferente de zero.
\set ON_ERROR_STOP on
\pset tuples_only on
\pset format unaligned

SELECT 'ledger', count(*), max(version) FROM public.schema_migrations;
SELECT 'tabelas', count(*) FROM pg_tables
 WHERE schemaname NOT IN ('pg_catalog', 'information_schema')
   AND NOT (schemaname = 'public' AND tablename = 'schema_migrations');
SELECT 'fks_nao_validadas', count(*) FROM pg_constraint
 WHERE contype = 'f' AND NOT convalidated;
SELECT 'indices_invalidos', count(*) FROM pg_index WHERE NOT indisvalid;
SELECT 'tabelas_sem_pk', count(*) FROM pg_tables t
 WHERE t.schemaname NOT IN ('pg_catalog', 'information_schema')
   AND NOT EXISTS (
     SELECT 1 FROM pg_constraint c
      WHERE c.contype = 'p'
        AND c.conrelid = format('%I.%I', t.schemaname, t.tablename)::regclass
   );
SELECT 'auditoria_update_game', has_table_privilege('wyd_game', 'ops.audit_log', 'UPDATE');
SELECT 'auditoria_delete_game', has_table_privilege('wyd_game', 'ops.audit_log', 'DELETE');
SELECT 'auditoria_update_portal', has_table_privilege('wyd_portal', 'ops.audit_log', 'UPDATE');
SELECT 'public_create_public', has_schema_privilege('public', 'public', 'CREATE');

DO $$
DECLARE
  fk record;
  total bigint := 0;
  n bigint;
  nao_nulos text;
  juncao text;
  i integer;
BEGIN
  FOR fk IN
    SELECT con.conname,
           cn.nspname AS child_schema,
           cl.relname AS child_table,
           pn.nspname AS parent_schema,
           pl.relname AS parent_table,
           array_agg(ca.attname ORDER BY k.ord) AS child_cols,
           array_agg(pa.attname ORDER BY k.ord) AS parent_cols
      FROM pg_constraint con
      JOIN pg_class cl ON cl.oid = con.conrelid
      JOIN pg_namespace cn ON cn.oid = cl.relnamespace
      JOIN pg_class pl ON pl.oid = con.confrelid
      JOIN pg_namespace pn ON pn.oid = pl.relnamespace
      JOIN unnest(con.conkey, con.confkey) WITH ORDINALITY AS k(cnum, pnum, ord) ON true
      JOIN pg_attribute ca ON ca.attrelid = con.conrelid AND ca.attnum = k.cnum
      JOIN pg_attribute pa ON pa.attrelid = con.confrelid AND pa.attnum = k.pnum
     WHERE con.contype = 'f'
       AND cn.nspname NOT IN ('pg_catalog', 'information_schema')
     GROUP BY con.conname, cn.nspname, cl.relname, pn.nspname, pl.relname
  LOOP
    nao_nulos := '';
    juncao := '';
    FOR i IN 1..array_length(fk.child_cols, 1) LOOP
      nao_nulos := nao_nulos || format('%sc.%I IS NOT NULL', CASE WHEN i = 1 THEN '' ELSE ' AND ' END, fk.child_cols[i]);
      juncao := juncao || format('%sp.%I = c.%I', CASE WHEN i = 1 THEN '' ELSE ' AND ' END, fk.parent_cols[i], fk.child_cols[i]);
    END LOOP;
    EXECUTE format(
      'SELECT count(*) FROM %I.%I c WHERE %s AND NOT EXISTS (SELECT 1 FROM %I.%I p WHERE %s)',
      fk.child_schema, fk.child_table, nao_nulos, fk.parent_schema, fk.parent_table, juncao
    ) INTO n;
    IF n > 0 THEN
      RAISE WARNING 'FK % (%.%) com % linha(s) órfã(s)', fk.conname, fk.child_schema, fk.child_table, n;
      total := total + n;
    END IF;
  END LOOP;
  IF total > 0 THEN
    RAISE EXCEPTION 'integridade referencial violada: % linha(s) órfã(s)', total;
  END IF;
END $$;

DO $$
DECLARE
  n bigint;
BEGIN
  SELECT count(*) INTO n FROM public.schema_migrations;
  IF n <> 38 THEN
    RAISE EXCEPTION 'ledger deveria ter 38 migrations; tem %', n;
  END IF;
  SELECT count(*) INTO n FROM pg_tables
   WHERE schemaname NOT IN ('pg_catalog', 'information_schema')
   AND NOT (schemaname = 'public' AND tablename = 'schema_migrations');
  IF n <> 109 THEN
    RAISE EXCEPTION 'catálogo deveria ter 109 tabelas; tem %', n;
  END IF;
  SELECT count(*) INTO n FROM pg_constraint
   WHERE contype = 'f' AND NOT convalidated;
  IF n <> 0 THEN
    RAISE EXCEPTION 'há % FK(s) não validada(s)', n;
  END IF;
  SELECT count(*) INTO n FROM pg_index WHERE NOT indisvalid;
  IF n <> 0 THEN
    RAISE EXCEPTION 'há % índice(s) inválido(s)', n;
  END IF;
  IF has_table_privilege('wyd_game', 'ops.audit_log', 'UPDATE')
     OR has_table_privilege('wyd_game', 'ops.audit_log', 'DELETE')
     OR has_table_privilege('wyd_portal', 'ops.audit_log', 'UPDATE')
     OR has_table_privilege('wyd_portal', 'ops.audit_log', 'DELETE') THEN
    RAISE EXCEPTION 'papel de aplicação pode alterar a auditoria';
  END IF;
  IF has_schema_privilege('public', 'public', 'CREATE') THEN
    RAISE EXCEPTION 'PUBLIC ainda pode criar no schema public';
  END IF;
END $$;

-- Contagens dos seeds e coerência de domínio.
SELECT 'pessoas', count(*) FROM portal.person;
SELECT 'contas', count(*) FROM game.account;
SELECT 'personagens', count(*) FROM game.character;
SELECT 'anuncios', count(*) FROM portal.market_listing;
SELECT 'custodias', count(*) FROM game.market_escrow;
SELECT 'carteiras_mercado', count(*) FROM portal.market_wallet;
SELECT 'carteiras_jogo', count(*) FROM game.account_wallet;
SELECT 'extratos', count(*) FROM portal.market_ledger;
SELECT 'lances', count(*) FROM portal.market_bid;
SELECT 'transacoes', count(*) FROM portal.market_transaction;
SELECT 'notificacoes', count(*) FROM portal.market_notification;
SELECT 'reputacoes', count(*) FROM portal.market_reputation;
SELECT 'auditoria', count(*) FROM ops.audit_log;

SELECT 'personagem_sem_conta', count(*) FROM game.character c
  LEFT JOIN game.account a ON a.id = c.account_id WHERE a.id IS NULL;
SELECT 'personagem_sem_linhagem', count(*) FROM game.character c
 WHERE NOT EXISTS (SELECT 1 FROM game.character_lineage l WHERE l.character_id = c.id);
SELECT 'item_sem_catalogo', count(*) FROM game.character_item i
 WHERE NOT EXISTS (SELECT 1 FROM content.item_catalog c WHERE c.item_index = i.item_index);
SELECT 'item_acima_do_nivel', count(*) FROM game.character_item i
  JOIN game.character c ON c.id = i.character_id
  JOIN content.item_catalog k ON k.item_index = i.item_index
 WHERE k.req_level > c.level;
SELECT 'anuncio_sem_custodia', count(*) FROM portal.market_listing l
 WHERE l.escrow_ref IS NOT NULL
   AND NOT EXISTS (SELECT 1 FROM game.market_escrow e WHERE e.id = l.escrow_ref);
SELECT 'custodia_sem_anuncio', count(*) FROM game.market_escrow e
 WHERE NOT EXISTS (SELECT 1 FROM portal.market_listing l WHERE l.escrow_ref = e.id);
SELECT 'saldo_carteira_divergente', count(*) FROM (
  SELECT w.account_id, w.coin, COALESCE((
    SELECT l.balance_after FROM game.account_ledger l
     WHERE l.account_id = w.account_id ORDER BY l.id DESC LIMIT 1
  ), 0) AS saldo_ledger
    FROM game.account_wallet w
   WHERE EXISTS (SELECT 1 FROM game.account_ledger l WHERE l.account_id = w.account_id)
) s WHERE s.coin <> s.saldo_ledger;

-- Leituras críticas: plano real, sem alterar dados.
SELECT id AS cid, account_id AS caid FROM game.character ORDER BY id LIMIT 1 \gset
SELECT COALESCE((SELECT id FROM game.session ORDER BY id LIMIT 1), 0) AS sid \gset
SELECT COALESCE((SELECT character_id FROM game.character_item ORDER BY character_id, slot LIMIT 1), 0) AS iid,
       COALESCE((SELECT slot FROM game.character_item ORDER BY character_id, slot LIMIT 1), 0) AS islot \gset
SELECT id AS lid FROM portal.market_listing ORDER BY id LIMIT 1 \gset
SELECT account_id AS wid FROM game.account_wallet ORDER BY account_id LIMIT 1 \gset
SELECT id AS aid, person_id AS pid FROM game.account ORDER BY id LIMIT 1 \gset

EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)
SELECT id, account_id, name, class, tier, level, exp, coin, magic, learned_skill_mask,
       score_bonus, special_bonus, skill_bonus, critical, save_mana, recall_x, recall_y,
       pos_x, pos_y, content_version, version,
       (extract(epoch FROM deleted_at) * 1000)::bigint AS deleted_at_millis
  FROM game.character
 WHERE id = :cid AND account_id = :caid AND deleted_at IS NULL;

EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)
SELECT id, account_id, character_id, group_id, channel, client_version,
       (extract(epoch FROM opened_at) * 1000)::bigint AS opened_at_millis,
       (extract(epoch FROM released_at) * 1000)::bigint AS released_at_millis,
       released_reason
  FROM game.session WHERE id = :sid;

EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)
SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags
  FROM game.character_item WHERE character_id = :iid AND slot = :islot;

EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)
SELECT id, seller_account_id, escrow_ref, status, price, created_at
  FROM portal.market_listing
 WHERE seller_account_id = (SELECT seller_account_id FROM portal.market_listing WHERE id = :lid)
 ORDER BY created_at DESC;

EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)
SELECT coin FROM game.account_wallet WHERE account_id = :wid FOR UPDATE;

EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)
SELECT id, person_id, login FROM game.account WHERE person_id = :pid ORDER BY id;
