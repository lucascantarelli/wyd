import {
	deliverEscrow,
	escrowItem,
	returnEscrow,
} from "@/adaptadores/saida/admin/cliente";
import {
	db,
	firstRow,
	withTransaction,
} from "@/adaptadores/saida/banco/adapter";

import { assert } from "@/dominio/erro";
import {
	bumpReputation,
	feeBps,
	feeSink,
	keyOf,
	MAX_ACTIVE_LISTINGS,
	move,
	notify,
	ownedCharacter,
} from "./comum";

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
	assert(
		input.kind === "venda" || input.kind === "leilao",
		"tipo_invalido",
		"tipo de anúncio inválido",
	);
	if (input.kind === "leilao") {
		assert(
			!!input.endsAt && new Date(input.endsAt).getTime() > Date.now(),
			"prazo_invalido",
			"leilão exige prazo futuro",
		);
	}
	const character = await db().query<{
		item_index: number;
		qty: number;
		refine: number;
		ancient: boolean;
		gem_effect: number;
		gem_value: number;
		flags: number;
	}>(
		`SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags
       FROM portal.v_character_item WHERE character_id = $1 AND slot = $2`,
		[input.characterId, input.slot],
	);
	const item = character.rows[0];
	assert(item, "item_ausente", "item não está no slot informado", 404);

	const escrowRef = await escrowItem(
		input.accountId,
		input.characterId,
		{
			slot: input.slot,
			item_index: item.item_index,
			qty: input.qty || item.qty,
			refine: item.refine,
			ancient: item.ancient,
			gem_effect: item.gem_effect,
			gem_value: item.gem_value,
			flags: item.flags,
		},
		key,
	);

	// A custódia é idempotente pela mesma chave; se o anúncio já existe para ela, não duplica.
	const existing = await db().query<{ id: string }>(
		"SELECT id FROM portal.market_listing WHERE seller_account_id = $1 AND escrow_ref::text = $2",
		[input.accountId, escrowRef],
	);
	if (existing.rows[0]) return { id: existing.rows[0].id, reused: true };

	try {
		const id = await withTransaction(async (client) => {
			const owned = await client.query(
				"SELECT 1 FROM portal.v_character WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
				[input.characterId, input.accountId],
			);
			assert(
				owned.rowCount === 1,
				"personagem_invalido",
				"personagem não pertence à conta",
				403,
			);
			const active = await client.query<{ n: number }>(
				"SELECT count(*)::int AS n FROM portal.market_listing WHERE seller_account_id = $1 AND status = 'ativo'",
				[input.accountId],
			);
			assert(
				firstRow(active.rows).n < MAX_ACTIVE_LISTINGS,
				"limite_anuncios",
				"limite de anúncios ativos atingido",
				429,
			);
			const fee = await feeBps(client);
			const inserted = await client.query<{ id: string }>(
				`INSERT INTO portal.market_listing
           (seller_account_id, character_id, item_index, item_kind_slug, qty, refine, ancient,
            gem_effect, gem_value, flags, kind, price, buyout_price, fee_bps, ends_at, status, escrow_ref)
         VALUES ($1,$2,$3,(SELECT kind_slug FROM content.item_catalog WHERE item_index = $3),
                 $4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,'ativo',$15)
         RETURNING id`,
				[
					input.accountId,
					input.characterId,
					item.item_index,
					input.qty || item.qty,
					item.refine,
					item.ancient,
					item.gem_effect,
					item.gem_value,
					item.flags,
					input.kind,
					input.price,
					input.buyoutPrice ?? null,
					fee,
					input.kind === "leilao" ? input.endsAt : null,
					escrowRef,
				],
			);
			return firstRow(inserted.rows).id;
		});
		return { id, reused: false };
	} catch (error) {
		await returnEscrow(input.accountId, escrowRef, `return-${key}`).catch(
			() => undefined,
		);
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
		if (previous.rows[0])
			return { transactionId: previous.rows[0].id, reused: true };

		const found = await client.query<{
			id: string;
			seller_account_id: string;
			character_id: string;
			price: string;
			fee_bps: number;
			status: string;
			kind: string;
			escrow_ref: string;
			item_index: number;
		}>("SELECT * FROM portal.market_listing WHERE id = $1 FOR UPDATE", [
			input.listingId,
		]);
		const listing = found.rows[0];
		assert(listing, "anuncio_ausente", "anúncio não encontrado", 404);
		assert(
			listing.status === "ativo" && listing.kind === "venda",
			"anuncio_indisponivel",
			"anúncio não está à venda",
			409,
		);
		assert(
			listing.seller_account_id !== input.accountId,
			"auto_compra",
			"não é possível comprar da própria conta",
			409,
		);
		await ownedCharacter(client, input.accountId, input.characterId);

		const reverse = await client.query(
			`SELECT 1 FROM portal.market_transaction
        WHERE buyer_account_id = $1 AND seller_account_id = $2 AND settled_at > now() - interval '7 days'`,
			[listing.seller_account_id, input.accountId],
		);
		assert(
			reverse.rowCount === 0,
			"ciclo_suspeito",
			"ciclo de transferência entre as mesmas contas recusado",
			409,
		);

		const gross = Number(listing.price);
		const fee = Math.floor((gross * listing.fee_bps) / 10_000);
		const net = gross - fee;
		await move(client, input.accountId, -gross, "compra", `${key}:buyer`, {
			kind: "anuncio",
			id: listing.id,
		});
		await move(
			client,
			listing.seller_account_id,
			net,
			"venda",
			`${key}:seller`,
			{
				kind: "anuncio",
				id: listing.id,
			},
		);
		await feeSink(client, fee, `${key}:fee`, listing.id);

		await deliverEscrow(
			input.accountId,
			listing.escrow_ref,
			input.characterId,
			`${key}:deliver`,
		);
		const tx = await client.query<{ id: string }>(
			`INSERT INTO portal.market_transaction
         (listing_id, buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount,
          fee_bps, escrow_ref, idempotency_key, settled_at)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9, now()) RETURNING id`,
			[
				listing.id,
				input.accountId,
				listing.seller_account_id,
				gross,
				fee,
				net,
				listing.fee_bps,
				listing.escrow_ref,
				key,
			],
		);
		await client.query(
			"UPDATE portal.market_listing SET status = 'vendido', updated_at = now() WHERE id = $1",
			[listing.id],
		);
		await bumpReputation(client, listing.seller_account_id);
		await notify(
			client,
			listing.seller_account_id,
			"vendido",
			"transacao",
			firstRow(tx.rows).id,
		);
		await notify(
			client,
			input.accountId,
			"arrematado",
			"transacao",
			firstRow(tx.rows).id,
		);
		return {
			transactionId: firstRow(tx.rows).id,
			gross,
			fee,
			net,
			reused: false,
		};
	});
}
