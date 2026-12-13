import { db } from "@/adaptadores/saida/banco/adapter";

export async function listMarket(
	filter: { kind?: string; q?: string; sort?: string } = {},
) {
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
		[
			filter.kind ?? null,
			filter.q ? `%${filter.q}%` : null,
			filter.sort ?? "recentes",
		],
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
