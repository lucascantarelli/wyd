import type { PoolClient } from "pg";

import { db, withTransaction } from "@/banco/db";
import { deliverEscrow, escrowItem, returnEscrow } from "@/admin/client";
import { assert, DomainError } from "./erros";

const MAX_ACTIVE_LISTINGS = 50;
const MAX_BIDS_PER_MINUTE = 20;
const DEFAULT_FEE_BPS = 500;

export interface Wallet {
  accountId: string;
  balance: string;
  currency: string;
  ledgerSum: string;
}

function keyOf(value: string | null | undefined): string {
  assert(value && value.length >= 8 && value.length <= 128, "idempotencia_obrigatoria", "Idempotency-Key obrigatória");
  return value;
}

async function feeBps(client: PoolClient): Promise<number> {
  const result = await client.query<{ fee_bps: number }>(
    `SELECT fee_bps FROM portal.market_fee_rule
      WHERE effective_from <= now() ORDER BY effective_from DESC LIMIT 1`,
  );
  return result.rows[0]?.fee_bps ?? DEFAULT_FEE_BPS;
}

/** Saldo é cache do ledger; toda escrita passa por aqui dentro da mesma transação. */
async function move(
  client: PoolClient,
  accountId: string,
  amount: number,
  kind: string,
  idempotencyKey: string,
  ref: { kind: string; id: string | null } = { kind: "recarga", id: null },
): Promise<number> {
  assert(Number.isSafeInteger(amount) && amount !== 0, "valor_invalido", "valor do lançamento inválido");
  const wallet = await client.query<{ balance: string }>(
    "SELECT balance FROM portal.market_wallet WHERE account_id = $1 FOR UPDATE",
    [accountId],
  );
  if (wallet.rowCount === 0) {
    await client.query("INSERT INTO portal.market_wallet (account_id) VALUES ($1)", [accountId]);
  }
  const current = Number(wallet.rows[0]?.balance ?? 0);
  const next = current + amount;
  assert(next >= 0, "saldo_insuficiente", "saldo insuficiente", 409);
  await client.query("UPDATE portal.market_wallet SET balance = $2, updated_at = now() WHERE account_id = $1", [accountId, next]);
  await client.query(
    `INSERT INTO portal.market_ledger (account_id, kind, amount, balance_after, ref_kind, ref_id, idempotency_key)
     VALUES ($1, $2, $3, $4, $5, $6, $7)`,
    [accountId, kind, amount, next, ref.kind, ref.id, idempotencyKey],
  );
  return next;
}

async function feeSink(client: PoolClient, amount: number, idempotencyKey: string, refId: string) {
  assert(amount >= 0, "taxa_invalida", "taxa inválida");
  if (amount === 0) return;
  // Conta 0 é o sumidouro da taxa: não tem carteira e não devolve saldo a ninguém.
  await client.query(
    `INSERT INTO portal.market_ledger (account_id, kind, amount, balance_after, ref_kind, ref_id, idempotency_key)
     VALUES (0, 'taxa', $1, 0, 'transacao', $2, $3)`,
    [amount, refId, idempotencyKey],
  );
}

async function notify(client: PoolClient, accountId: string, kind: string, refKind: string, refId: string) {
  await client.query(
    `INSERT INTO portal.market_notification (account_id, kind, ref_kind, ref_id)
     SELECT $1, $2, $3, $4
      WHERE NOT EXISTS (
        SELECT 1 FROM portal.market_notification
         WHERE account_id = $1 AND kind = $2 AND ref_kind = $3 AND ref_id = $4)`,
    [accountId, kind, refKind, refId],
  );
}

async function bumpReputation(client: PoolClient, accountId: string, disputed = false) {
  await client.query(
    `INSERT INTO portal.market_reputation (account_id, sales_completed, sales_disputed)
     VALUES ($1, $2, $3)
     ON CONFLICT (account_id) DO UPDATE
       SET sales_completed = portal.market_reputation.sales_completed + $2,
           sales_disputed = portal.market_reputation.sales_disputed + $3,
           updated_at = now()`,
    [accountId, disputed ? 0 : 1, disputed ? 1 : 0],
  );
}

async function ownedCharacter(client: PoolClient, accountId: string, characterId: string) {
  const result = await client.query(
    "SELECT 1 FROM game.character WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
    [characterId, accountId],
  );
  assert(result.rowCount === 1, "personagem_invalido", "personagem não pertence à conta", 403);
}

export async function wallet(accountId: string): Promise<Wallet> {
  const result = await db().query<{ balance: string; currency: string; ledger_sum: string }>(
    `SELECT coalesce(w.balance, 0)::text AS balance, coalesce(w.currency, 'portal_credit') AS currency,
            coalesce((SELECT sum(l.amount) FROM portal.market_ledger l WHERE l.account_id = $1), 0)::text AS ledger_sum
       FROM (SELECT $1::bigint AS account_id) a
       LEFT JOIN portal.market_wallet w ON w.account_id = a.account_id`,
    [accountId],
  );
  const row = result.rows[0];
  return { accountId, balance: row.balance, currency: row.currency, ledgerSum: row.ledger_sum };
}

export async function ledger(accountId: string, limit = 50) {
  const result = await db().query(
    `SELECT id, kind, amount, balance_after, ref_kind, ref_id, created_at
       FROM portal.market_ledger WHERE account_id = $1 ORDER BY id DESC LIMIT $2`,
    [accountId, limit],
  );
  return result.rows;
}

export async function listMarket(filter: { kind?: string; q?: string; sort?: string } = {}) {
  const result = await db().query(
    `SELECT l.id, l.kind, l.item_index, l.qty, l.refine, l.ancient, l.price, l.buyout_price,
            l.fee_bps, l.ends_at, l.status, l.bid_count, l.created_at,
            s.name AS item_name, s.grade, s.effect_names, s.stat_source
       FROM portal.market_listing l
       LEFT JOIN content.v_item_sheet s ON s.item_index = l.item_index
      WHERE l.status = 'ativo'
        AND ($1::text IS NULL OR l.kind = $1)
        AND ($2::text IS NULL OR s.name ILIKE $2)
      ORDER BY
        CASE WHEN $3 = 'preco' THEN l.price END ASC NULLS LAST,
        CASE WHEN $3 = 'preco_desc' THEN l.price END DESC NULLS LAST,
        CASE WHEN $3 = 'termina' THEN l.ends_at END ASC NULLS LAST,
        l.created_at DESC
      LIMIT 100`,
    [filter.kind ?? null, filter.q ? `%${filter.q}%` : null, filter.sort ?? "recentes"],
  );
  return result.rows;
}

export async function getListing(id: string) {
  if (!/^\d+$/.test(id)) return null;
  const result = await db().query(
    `SELECT l.*, s.name AS item_name, s.grade, s.effect_names, s.stat_source
       FROM portal.market_listing l
       LEFT JOIN content.v_item_sheet s ON s.item_index = l.item_index
      WHERE l.id = $1`,
    [id],
  );
  return result.rows[0] ?? null;
}

export async function myListings(accountId: string) {
  const result = await db().query(
    `SELECT id, kind, item_index, price, status, escrow_ref, ends_at, created_at
       FROM portal.market_listing WHERE seller_account_id = $1 ORDER BY created_at DESC`,
    [accountId],
  );
  return result.rows;
}

export async function createListing(input: {
  accountId: string;
  characterId: string;
  slot: number;
  itemIndex: number;
  qty: number;
  price: number;
  kind: "venda" | "leilao";
  endsAt?: string | null;
  buyoutPrice?: number | null;
  idempotencyKey: string | null;
}) {
  const key = keyOf(input.idempotencyKey);
  assert(input.price > 0, "preco_invalido", "preço precisa ser positivo");
  assert(input.kind === "venda" || input.kind === "leilao", "tipo_invalido", "tipo de anúncio inválido");
  if (input.kind === "leilao") {
    assert(!!input.endsAt && new Date(input.endsAt).getTime() > Date.now(), "prazo_invalido", "leilão exige prazo futuro");
  }
  const character = await db().query<{ item_index: number; qty: number; refine: number; ancient: boolean; gem_effect: number; gem_value: number; flags: number }>(
    `SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags
       FROM game.character_item WHERE character_id = $1 AND slot = $2`,
    [input.characterId, input.slot],
  );
  const item = character.rows[0];
  assert(item, "item_ausente", "item não está no slot informado", 404);

  const escrowRef = await escrowItem(input.accountId, input.characterId, {
    slot: input.slot,
    item_index: item.item_index,
    qty: input.qty || item.qty,
    refine: item.refine,
    ancient: item.ancient,
    gem_effect: item.gem_effect,
    gem_value: item.gem_value,
    flags: item.flags,
  }, key);

  // A custódia é idempotente pela mesma chave; se o anúncio já existe para ela, não duplica.
  const existing = await db().query<{ id: string }>(
    "SELECT id FROM portal.market_listing WHERE seller_account_id = $1 AND escrow_ref::text = $2",
    [input.accountId, escrowRef],
  );
  if (existing.rows[0]) return { id: existing.rows[0].id, reused: true };

  try {
    const id = await withTransaction(async (client) => {
      const owned = await client.query(
        "SELECT 1 FROM game.character WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
        [input.characterId, input.accountId],
      );
      assert(owned.rowCount === 1, "personagem_invalido", "personagem não pertence à conta", 403);
      const active = await client.query<{ n: number }>(
        "SELECT count(*)::int AS n FROM portal.market_listing WHERE seller_account_id = $1 AND status = 'ativo'",
        [input.accountId],
      );
      assert(active.rows[0].n < MAX_ACTIVE_LISTINGS, "limite_anuncios", "limite de anúncios ativos atingido", 429);
      const fee = await feeBps(client);
      const inserted = await client.query<{ id: string }>(
        `INSERT INTO portal.market_listing
           (seller_account_id, character_id, item_index, item_kind_slug, qty, refine, ancient,
            gem_effect, gem_value, flags, kind, price, buyout_price, fee_bps, ends_at, status, escrow_ref)
         VALUES ($1,$2,$3,(SELECT kind_slug FROM content.item_catalog WHERE item_index = $3),
                 $4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,'ativo',$15)
         RETURNING id`,
        [input.accountId, input.characterId, item.item_index, input.qty || item.qty, item.refine,
          item.ancient, item.gem_effect, item.gem_value, item.flags, input.kind, input.price,
          input.buyoutPrice ?? null, fee, input.kind === "leilao" ? input.endsAt : null, escrowRef],
      );
      return inserted.rows[0].id;
    });
    return { id, reused: false };
  } catch (error) {
    await returnEscrow(input.accountId, escrowRef, `return-${key}`).catch(() => undefined);
    throw error;
  }
}

export async function buy(input: {
  accountId: string;
  listingId: string;
  characterId: string;
  idempotencyKey: string | null;
}) {
  const key = keyOf(input.idempotencyKey);
  return withTransaction(async (client) => {
    const previous = await client.query<{ id: string }>(
      "SELECT id FROM portal.market_transaction WHERE idempotency_key = $1",
      [key],
    );
    if (previous.rows[0]) return { transactionId: previous.rows[0].id, reused: true };

    const found = await client.query<{
      id: string; seller_account_id: string; character_id: string; price: string; fee_bps: number;
      status: string; kind: string; escrow_ref: string; item_index: number;
    }>("SELECT * FROM portal.market_listing WHERE id = $1 FOR UPDATE", [input.listingId]);
    const listing = found.rows[0];
    assert(listing, "anuncio_ausente", "anúncio não encontrado", 404);
    assert(listing.status === "ativo" && listing.kind === "venda", "anuncio_indisponivel", "anúncio não está à venda", 409);
    assert(listing.seller_account_id !== input.accountId, "auto_compra", "não é possível comprar da própria conta", 409);
    await ownedCharacter(client, input.accountId, input.characterId);

    const reverse = await client.query(
      `SELECT 1 FROM portal.market_transaction
        WHERE buyer_account_id = $1 AND seller_account_id = $2 AND settled_at > now() - interval '7 days'`,
      [listing.seller_account_id, input.accountId],
    );
    assert(reverse.rowCount === 0, "ciclo_suspeito", "ciclo de transferência entre as mesmas contas recusado", 409);

    const gross = Number(listing.price);
    const fee = Math.floor((gross * listing.fee_bps) / 10_000);
    const net = gross - fee;
    await move(client, input.accountId, -gross, "compra", `${key}:buyer`, { kind: "anuncio", id: listing.id });
    await move(client, listing.seller_account_id, net, "venda", `${key}:seller`, { kind: "anuncio", id: listing.id });
    await feeSink(client, fee, `${key}:fee`, listing.id);

    await deliverEscrow(input.accountId, listing.escrow_ref, input.characterId, `${key}:deliver`);
    const tx = await client.query<{ id: string }>(
      `INSERT INTO portal.market_transaction
         (listing_id, buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount,
          fee_bps, escrow_ref, idempotency_key, settled_at)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9, now()) RETURNING id`,
      [listing.id, input.accountId, listing.seller_account_id, gross, fee, net, listing.fee_bps, listing.escrow_ref, key],
    );
    await client.query("UPDATE portal.market_listing SET status = 'vendido', updated_at = now() WHERE id = $1", [listing.id]);
    await bumpReputation(client, listing.seller_account_id);
    await notify(client, listing.seller_account_id, "vendido", "transacao", tx.rows[0].id);
    await notify(client, input.accountId, "arrematado", "transacao", tx.rows[0].id);
    return { transactionId: tx.rows[0].id, gross, fee, net, reused: false };
  });
}

export async function bid(input: {
  accountId: string;
  listingId: string;
  amount: number;
  idempotencyKey: string | null;
}) {
  const key = keyOf(input.idempotencyKey);
  const repeated = await db().query<{ id: string; amount: string }>(
    `SELECT b.id, b.amount FROM portal.market_bid b
       JOIN portal.market_ledger l ON l.id = b.hold_ledger_id
      WHERE l.idempotency_key = $1`,
    [`${key}:hold`],
  );
  if (repeated.rows[0]) return { bidId: repeated.rows[0].id, amount: Number(repeated.rows[0].amount), reused: true };
  return withTransaction(async (client) => {
    const found = await client.query<{
      id: string; seller_account_id: string; price: string; status: string; kind: string;
      ends_at: Date | null; current_bid_id: string | null;
    }>("SELECT * FROM portal.market_listing WHERE id = $1 FOR UPDATE", [input.listingId]);
    const listing = found.rows[0];
    assert(listing, "anuncio_ausente", "anúncio não encontrado", 404);
    assert(listing.status === "ativo" && listing.kind === "leilao", "leilao_indisponivel", "leilão não está ativo", 409);
    assert(listing.ends_at && listing.ends_at.getTime() > Date.now(), "leilao_encerrado", "leilão já encerrou", 409);
    assert(listing.seller_account_id !== input.accountId, "auto_lance", "vendedor não pode dar lance", 409);
    assert(Number.isSafeInteger(input.amount) && input.amount > Number(listing.price), "lance_baixo", "lance precisa superar o valor atual", 409);

    const last = await client.query<{ amount: string }>(
      "SELECT amount FROM portal.market_bid WHERE listing_id = $1 AND status = 'ativo' ORDER BY amount DESC LIMIT 1",
      [listing.id],
    );
    if (last.rows[0]) assert(input.amount > Number(last.rows[0].amount), "lance_baixo", "lance precisa superar o maior ativo", 409);
    const flood = await client.query<{ n: number }>(
      "SELECT count(*)::int AS n FROM portal.market_bid WHERE bidder_account_id = $1 AND created_at > now() - interval '1 minute'",
      [input.accountId],
    );
    assert(flood.rows[0].n < MAX_BIDS_PER_MINUTE, "limite_lances", "limite de lances por minuto atingido", 429);

    await move(client, input.accountId, -input.amount, "retencao_lance", `${key}:hold`, { kind: "anuncio", id: listing.id });
    const inserted = await client.query<{ id: string }>(
      `INSERT INTO portal.market_bid (listing_id, bidder_account_id, amount, status, hold_ledger_id)
       VALUES ($1, $2, $3, 'ativo', (SELECT id FROM portal.market_ledger WHERE idempotency_key = $4))
       RETURNING id`,
      [listing.id, input.accountId, input.amount, `${key}:hold`],
    );
    if (listing.current_bid_id) {
      const old = await client.query<{ id: string; bidder_account_id: string; amount: string }>(
        "SELECT id, bidder_account_id, amount FROM portal.market_bid WHERE id = $1 FOR UPDATE",
        [listing.current_bid_id],
      );
      if (old.rows[0]) {
        await client.query("UPDATE portal.market_bid SET status = 'superado' WHERE id = $1", [old.rows[0].id]);
        await move(client, old.rows[0].bidder_account_id, Number(old.rows[0].amount), "devolucao_lance",
          `${key}:refund:${old.rows[0].id}`, { kind: "anuncio", id: listing.id });
        await notify(client, old.rows[0].bidder_account_id, "lance_superado", "anuncio", listing.id);
      }
    }
    await client.query(
      "UPDATE portal.market_listing SET current_bid_id = $2, bid_count = bid_count + 1, updated_at = now() WHERE id = $1",
      [listing.id, inserted.rows[0].id],
    );
    await notify(client, listing.seller_account_id, "lance_recebido", "anuncio", listing.id);
    return { bidId: inserted.rows[0].id, amount: input.amount };
  });
}

/** Fechamento idempotente: repetir não cobra duas vezes porque o estado do anúncio é o cadeado. */
export async function closeAuction(listingId: string) {
  return withTransaction(async (client) => {
    const found = await client.query<{
      id: string; seller_account_id: string; status: string; kind: string; ends_at: Date | null;
    }>("SELECT * FROM portal.market_listing WHERE id = $1 FOR UPDATE", [listingId]);
    const listing = found.rows[0];
    assert(listing, "anuncio_ausente", "anúncio não encontrado", 404);
    if (listing.kind !== "leilao" || listing.status !== "ativo") return { closed: false, reason: "ja_fechado" };
    if (!listing.ends_at || listing.ends_at.getTime() > Date.now()) return { closed: false, reason: "ainda_aberto" };

    const winner = await client.query<{ id: string; bidder_account_id: string; amount: string }>(
      "SELECT id, bidder_account_id, amount FROM portal.market_bid WHERE listing_id = $1 AND status = 'ativo' ORDER BY amount DESC LIMIT 1 FOR UPDATE",
      [listing.id],
    );
    const won = winner.rows[0];
    if (!won) {
      await client.query("UPDATE portal.market_listing SET status = 'expirado', updated_at = now() WHERE id = $1", [listing.id]);
      await returnEscrow(listing.seller_account_id, String((await client.query<{ escrow_ref: string }>("SELECT escrow_ref FROM portal.market_listing WHERE id = $1", [listing.id])).rows[0].escrow_ref), `close-${listing.id}`);
      await notify(client, listing.seller_account_id, "expirado", "anuncio", listing.id);
      return { closed: true, winner: null };
    }

    const buyerCharacter = await client.query<{ id: string }>(
      "SELECT id FROM game.character WHERE account_id = $1 AND deleted_at IS NULL ORDER BY slot LIMIT 1",
      [won.bidder_account_id],
    );
    assert(buyerCharacter.rows[0], "sem_personagem", "vencedor não tem personagem para receber o item", 409);
    const gross = Number(won.amount);
    const fee = Math.floor((gross * (await feeBps(client))) / 10_000);
    const net = gross - fee;
    await move(client, listing.seller_account_id, net, "venda", `close-${listing.id}:seller`, { kind: "anuncio", id: listing.id });
    await feeSink(client, fee, `close-${listing.id}:fee`, listing.id);
    const escrow = (await client.query<{ escrow_ref: string }>("SELECT escrow_ref FROM portal.market_listing WHERE id = $1", [listing.id])).rows[0].escrow_ref;
    await deliverEscrow(won.bidder_account_id, escrow, buyerCharacter.rows[0].id, `close-${listing.id}:deliver`);
    const tx = await client.query<{ id: string }>(
      `INSERT INTO portal.market_transaction
         (listing_id, buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount, fee_bps, escrow_ref, idempotency_key, settled_at)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9, now()) RETURNING id`,
      [listing.id, won.bidder_account_id, listing.seller_account_id, gross, fee, net, await feeBps(client), escrow, `close-${listing.id}`],
    );
    await client.query("UPDATE portal.market_bid SET status = 'vencedor' WHERE id = $1", [won.id]);
    await client.query("UPDATE portal.market_listing SET status = 'vendido', updated_at = now() WHERE id = $1", [listing.id]);
    await bumpReputation(client, listing.seller_account_id);
    await notify(client, won.bidder_account_id, "arrematado", "transacao", tx.rows[0].id);
    await notify(client, listing.seller_account_id, "vendido", "transacao", tx.rows[0].id);
    return { closed: true, transactionId: tx.rows[0].id, winner: won.bidder_account_id };
  });
}

/** Job do BFF: fecha tudo que venceu, um anúncio por transação (`SKIP LOCKED`). */
export async function closeExpired(limit = 50) {
  const due = await db().query<{ id: string }>(
    `SELECT id FROM portal.market_listing
      WHERE kind = 'leilao' AND status = 'ativo' AND ends_at <= now()
      ORDER BY ends_at LIMIT $1`,
    [limit],
  );
  const results = [];
  for (const row of due.rows) results.push(await closeAuction(row.id).catch((error) => ({ id: row.id, error: String(error) })));
  return results;
}

export async function review(input: {
  accountId: string; transactionId: string; rating: number; comment?: string;
}) {
  assert(input.rating >= 1 && input.rating <= 5, "nota_invalida", "nota precisa estar entre 1 e 5");
  return withTransaction(async (client) => {
    const tx = await client.query<{ buyer_account_id: string; seller_account_id: string }>(
      "SELECT buyer_account_id, seller_account_id FROM portal.market_transaction WHERE id = $1",
      [input.transactionId],
    );
    const row = tx.rows[0];
    assert(row, "transacao_ausente", "transação não encontrada", 404);
    assert(row.buyer_account_id === input.accountId, "somente_comprador", "somente o comprador avalia", 403);
    const duplicate = await client.query(
      "SELECT 1 FROM portal.market_review WHERE transaction_id = $1 AND reviewer_account_id = $2",
      [input.transactionId, input.accountId],
    );
    assert(duplicate.rowCount === 0, "avaliacao_duplicada", "uma avaliação por transação", 409);
    const inserted = await client.query<{ id: string }>(
      `INSERT INTO portal.market_review (transaction_id, reviewer_account_id, seller_account_id, rating, comment)
       VALUES ($1,$2,$3,$4,$5) RETURNING id`,
      [input.transactionId, input.accountId, row.seller_account_id, input.rating, input.comment?.slice(0, 500) ?? null],
    );
    await client.query(
      `UPDATE portal.market_reputation
          SET rating_sum = rating_sum + $2, rating_count = rating_count + 1, updated_at = now()
        WHERE account_id = $1`,
      [row.seller_account_id, input.rating],
    );
    await notify(client, row.seller_account_id, "avaliacao_recebida", "transacao", input.transactionId);
    return { id: inserted.rows[0].id };
  });
}

export async function hideReview(reviewId: string, hidden: boolean) {
  return withTransaction(async (client) => {
    const found = await client.query<{ seller_account_id: string; rating: number; state: string }>(
      "SELECT seller_account_id, rating, state FROM portal.market_review WHERE id = $1 FOR UPDATE",
      [reviewId],
    );
    const review = found.rows[0];
    assert(review, "avaliacao_ausente", "avaliação não encontrada", 404);
    const next = hidden ? "oculto" : "visivel";
    if (review.state === next) return { changed: false };
    await client.query("UPDATE portal.market_review SET state = $2 WHERE id = $1", [reviewId, next]);
    await client.query(
      `UPDATE portal.market_reputation
          SET rating_sum = rating_sum + $2, rating_count = rating_count + $3, updated_at = now()
        WHERE account_id = $1`,
      [review.seller_account_id, hidden ? -review.rating : review.rating, hidden ? -1 : 1],
    );
    return { changed: true };
  });
}

export async function reputation(accountId: string) {
  const result = await db().query(
    `SELECT sales_completed, sales_disputed, disputes_lost, rating_sum, rating_count,
            CASE WHEN rating_count > 0 THEN round(rating_sum::numeric / rating_count, 2) ELSE NULL END AS average
       FROM portal.market_reputation WHERE account_id = $1`,
    [accountId],
  );
  return result.rows[0] ?? { sales_completed: 0, sales_disputed: 0, disputes_lost: 0, rating_sum: 0, rating_count: 0, average: null };
}

export async function notifications(accountId: string) {
  const [items, unread] = await Promise.all([
    db().query(
      "SELECT id, kind, ref_kind, ref_id, read_at, created_at FROM portal.market_notification WHERE account_id = $1 ORDER BY created_at DESC LIMIT 100",
      [accountId],
    ),
    db().query<{ n: number }>("SELECT count(*)::int AS n FROM portal.market_notification WHERE account_id = $1 AND read_at IS NULL", [accountId]),
  ]);
  return { items: items.rows, unread: unread.rows[0].n };
}

export async function markNotificationsRead(accountId: string) {
  const result = await db().query(
    "UPDATE portal.market_notification SET read_at = now() WHERE account_id = $1 AND read_at IS NULL",
    [accountId],
  );
  return result.rowCount ?? 0;
}

export async function openDispute(input: {
  accountId: string; transactionId: string; reasonCode: string; description: string;
}) {
  assert(["nao_recebido", "divergente", "cobranca_indevida", "outro"].includes(input.reasonCode), "motivo_invalido", "motivo da disputa inválido");
  assert(input.description.trim().length >= 10, "descricao_curta", "descreva a disputa com ao menos 10 caracteres");
  return withTransaction(async (client) => {
    const tx = await client.query<{ buyer_account_id: string; seller_account_id: string; listing_id: string }>(
      "SELECT buyer_account_id, seller_account_id, listing_id FROM portal.market_transaction WHERE id = $1",
      [input.transactionId],
    );
    const row = tx.rows[0];
    assert(row, "transacao_ausente", "transação não encontrada", 404);
    assert([row.buyer_account_id, row.seller_account_id].includes(input.accountId), "sem_permissao", "somente as partes abrem disputa", 403);
    const open = await client.query("SELECT 1 FROM portal.market_dispute WHERE transaction_id = $1 AND state IN ('aberta','em_analise')", [input.transactionId]);
    assert(open.rowCount === 0, "disputa_duplicada", "já existe disputa aberta para a transação", 409);
    const inserted = await client.query<{ id: string }>(
      `INSERT INTO portal.market_dispute (transaction_id, opened_by_account_id, reason_code, description)
       VALUES ($1,$2,$3,$4) RETURNING id`,
      [input.transactionId, input.accountId, input.reasonCode, input.description.trim()],
    );
    await client.query("UPDATE portal.market_listing SET status = 'disputa' WHERE id = $1", [row.listing_id]);
    await bumpReputation(client, row.seller_account_id, true);
    await notify(client, row.buyer_account_id, "disputa_aberta", "disputa", inserted.rows[0].id);
    await notify(client, row.seller_account_id, "disputa_aberta", "disputa", inserted.rows[0].id);
    return { id: inserted.rows[0].id };
  });
}

export async function decideDispute(input: {
  personId: string; disputeId: string; resolution: "resolvida_comprador" | "resolvida_vendedor";
}) {
  assert(["resolvida_comprador", "resolvida_vendedor"].includes(input.resolution), "desfecho_invalido", "desfecho inválido");
  return withTransaction(async (client) => {
    const found = await client.query<{
      id: string; transaction_id: string; state: string; opened_by_account_id: string;
    }>("SELECT * FROM portal.market_dispute WHERE id = $1 FOR UPDATE", [input.disputeId]);
    const dispute = found.rows[0];
    assert(dispute, "disputa_ausente", "disputa não encontrada", 404);
    assert(["aberta", "em_analise"].includes(dispute.state), "disputa_fechada", "disputa já decidida", 409);
    const tx = await client.query<{
      buyer_account_id: string; seller_account_id: string; price_gross: string; fee_amount: string; net_amount: string; listing_id: string;
    }>("SELECT * FROM portal.market_transaction WHERE id = $1", [dispute.transaction_id]);
    const row = tx.rows[0];
    if (input.resolution === "resolvida_comprador") {
      await move(client, row.seller_account_id, -Number(row.net_amount), "estorno", `dispute-${dispute.id}:seller`, { kind: "disputa", id: dispute.id });
      await move(client, row.buyer_account_id, Number(row.price_gross), "estorno", `dispute-${dispute.id}:buyer`, { kind: "disputa", id: dispute.id });
    }
    await client.query(
      `UPDATE portal.market_dispute
          SET state = $2, resolution = $2, decided_by_person_id = $3, updated_at = now()
        WHERE id = $1`,
      [dispute.id, input.resolution, input.personId],
    );
    await client.query(
      `INSERT INTO ops.audit_log (actor_kind, actor_id, actor_ref, action, target, detail)
       VALUES ('person', $1::bigint, NULL, 'market.dispute.decide', $2, $3)`,
      [input.personId, `dispute:${dispute.id}`, input.resolution],
    );
    await notify(client, row.buyer_account_id, "disputa_decidida", "disputa", dispute.id);
    await notify(client, row.seller_account_id, "disputa_decidida", "disputa", dispute.id);
    return { state: input.resolution };
  });
}

export async function disputes(accountId?: string) {
  const result = await db().query(
    `SELECT d.id, d.transaction_id, d.reason_code, d.state, d.resolution, d.created_at,
            d.opened_by_account_id, t.price_gross
       FROM portal.market_dispute d
       JOIN portal.market_transaction t ON t.id = d.transaction_id
      WHERE $1::bigint IS NULL OR $1 IN (t.buyer_account_id, t.seller_account_id)
      ORDER BY d.created_at DESC`,
    [accountId ?? null],
  );
  return result.rows;
}

export async function staffAudit(limit = 100) {
  const result = await db().query(
    "SELECT id, occurred_at, actor_kind, actor_id, action, target, detail FROM ops.audit_log ORDER BY id DESC LIMIT $1",
    [limit],
  );
  return result.rows;
}
