import {
	db,
	firstRow,
	withTransaction,
} from "@/adaptadores/saida/banco/adapter";
import { assert } from "@/dominio/erro";
import { keyOf, MAX_BIDS_PER_MINUTE, move, notify } from "./comum";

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
	if (repeated.rows[0])
		return {
			bidId: repeated.rows[0].id,
			amount: Number(repeated.rows[0].amount),
			reused: true,
		};
	return withTransaction(async (client) => {
		const found = await client.query<{
			id: string;
			seller_account_id: string;
			price: string;
			status: string;
			kind: string;
			ends_at: Date | null;
			current_bid_id: string | null;
		}>("SELECT * FROM portal.market_listing WHERE id = $1 FOR UPDATE", [
			input.listingId,
		]);
		const listing = found.rows[0];
		assert(listing, "anuncio_ausente", "anúncio não encontrado", 404);
		assert(
			listing.status === "ativo" && listing.kind === "leilao",
			"leilao_indisponivel",
			"leilão não está ativo",
			409,
		);
		assert(
			listing.ends_at && listing.ends_at.getTime() > Date.now(),
			"leilao_encerrado",
			"leilão já encerrou",
			409,
		);
		assert(
			listing.seller_account_id !== input.accountId,
			"auto_lance",
			"vendedor não pode dar lance",
			409,
		);
		assert(
			Number.isSafeInteger(input.amount) &&
				input.amount > Number(listing.price),
			"lance_baixo",
			"lance precisa superar o valor atual",
			409,
		);

		const last = await client.query<{ amount: string }>(
			"SELECT amount FROM portal.market_bid WHERE listing_id = $1 AND status = 'ativo' ORDER BY amount DESC LIMIT 1",
			[listing.id],
		);
		if (last.rows[0])
			assert(
				input.amount > Number(last.rows[0].amount),
				"lance_baixo",
				"lance precisa superar o maior ativo",
				409,
			);
		const flood = await client.query<{ n: number }>(
			"SELECT count(*)::int AS n FROM portal.market_bid WHERE bidder_account_id = $1 AND created_at > now() - interval '1 minute'",
			[input.accountId],
		);
		assert(
			firstRow(flood.rows).n < MAX_BIDS_PER_MINUTE,
			"limite_lances",
			"limite de lances por minuto atingido",
			429,
		);

		await move(
			client,
			input.accountId,
			-input.amount,
			"retencao_lance",
			`${key}:hold`,
			{
				kind: "anuncio",
				id: listing.id,
			},
		);
		const inserted = await client.query<{ id: string }>(
			`INSERT INTO portal.market_bid (listing_id, bidder_account_id, amount, status, hold_ledger_id)
       VALUES ($1, $2, $3, 'ativo', (SELECT id FROM portal.market_ledger WHERE idempotency_key = $4))
       RETURNING id`,
			[listing.id, input.accountId, input.amount, `${key}:hold`],
		);
		if (listing.current_bid_id) {
			const old = await client.query<{
				id: string;
				bidder_account_id: string;
				amount: string;
			}>(
				"SELECT id, bidder_account_id, amount FROM portal.market_bid WHERE id = $1 FOR UPDATE",
				[listing.current_bid_id],
			);
			if (old.rows[0]) {
				await client.query(
					"UPDATE portal.market_bid SET status = 'superado' WHERE id = $1",
					[old.rows[0].id],
				);
				await move(
					client,
					old.rows[0].bidder_account_id,
					Number(old.rows[0].amount),
					"devolucao_lance",
					`${key}:refund:${old.rows[0].id}`,
					{ kind: "anuncio", id: listing.id },
				);
				await notify(
					client,
					old.rows[0].bidder_account_id,
					"lance_superado",
					"anuncio",
					listing.id,
				);
			}
		}
		await client.query(
			"UPDATE portal.market_listing SET current_bid_id = $2, bid_count = bid_count + 1, updated_at = now() WHERE id = $1",
			[listing.id, firstRow(inserted.rows).id],
		);
		await notify(
			client,
			listing.seller_account_id,
			"lance_recebido",
			"anuncio",
			listing.id,
		);
		return { bidId: firstRow(inserted.rows).id, amount: input.amount };
	});
}
