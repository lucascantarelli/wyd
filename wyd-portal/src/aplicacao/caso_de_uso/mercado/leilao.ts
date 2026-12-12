import type { PoolClient } from "pg";

import { deliverEscrow, returnEscrow } from "@/adaptadores/saida/admin/cliente";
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
	MAX_BIDS_PER_MINUTE,
	move,
	notify,
} from "./comum";

/** `escrow_ref` de um anúncio que já foi lido na mesma transação. */
async function escrowRefOf(client: PoolClient, listingId: string) {
	const result = await client.query<{ escrow_ref: string }>(
		"SELECT escrow_ref FROM portal.market_listing WHERE id = $1",
		[listingId],
	);
	return firstRow(result.rows).escrow_ref;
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
		const listing = found.rows[0]!;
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

/** Fechamento idempotente: repetir não cobra duas vezes porque o estado do anúncio é o cadeado. */
export async function closeAuction(listingId: string) {
	return withTransaction(async (client) => {
		const found = await client.query<{
			id: string;
			seller_account_id: string;
			status: string;
			kind: string;
			ends_at: Date | null;
		}>("SELECT * FROM portal.market_listing WHERE id = $1 FOR UPDATE", [
			listingId,
		]);
		const listing = found.rows[0]!;
		assert(listing, "anuncio_ausente", "anúncio não encontrado", 404);
		if (listing.kind !== "leilao" || listing.status !== "ativo")
			return { closed: false, reason: "ja_fechado" };
		if (!listing.ends_at || listing.ends_at.getTime() > Date.now())
			return { closed: false, reason: "ainda_aberto" };

		const winner = await client.query<{
			id: string;
			bidder_account_id: string;
			amount: string;
		}>(
			"SELECT id, bidder_account_id, amount FROM portal.market_bid WHERE listing_id = $1 AND status = 'ativo' ORDER BY amount DESC LIMIT 1 FOR UPDATE",
			[listing.id],
		);
		const won = winner.rows[0];
		if (!won) {
			await client.query(
				"UPDATE portal.market_listing SET status = 'expirado', updated_at = now() WHERE id = $1",
				[listing.id],
			);
			await returnEscrow(
				listing.seller_account_id,
				String(await escrowRefOf(client, listing.id)),
				`close-${listing.id}`,
			);
			await notify(
				client,
				listing.seller_account_id,
				"expirado",
				"anuncio",
				listing.id,
			);
			return { closed: true, winner: null };
		}

		const buyerCharacter = await client.query<{ id: string }>(
			"SELECT id FROM portal.v_character WHERE account_id = $1 AND deleted_at IS NULL ORDER BY slot LIMIT 1",
			[won.bidder_account_id],
		);
		assert(
			buyerCharacter.rows[0],
			"sem_personagem",
			"vencedor não tem personagem para receber o item",
			409,
		);
		const gross = Number(won.amount);
		const fee = Math.floor((gross * (await feeBps(client))) / 10_000);
		const net = gross - fee;
		await move(
			client,
			listing.seller_account_id,
			net,
			"venda",
			`close-${listing.id}:seller`,
			{
				kind: "anuncio",
				id: listing.id,
			},
		);
		await feeSink(client, fee, `close-${listing.id}:fee`, listing.id);
		const escrow = await escrowRefOf(client, listing.id);
		await deliverEscrow(
			won.bidder_account_id,
			escrow,
			buyerCharacter.rows[0]!.id,
			`close-${listing.id}:deliver`,
		);
		const tx = await client.query<{ id: string }>(
			`INSERT INTO portal.market_transaction
         (listing_id, buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount, fee_bps, escrow_ref, idempotency_key, settled_at)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9, now()) RETURNING id`,
			[
				listing.id,
				won.bidder_account_id,
				listing.seller_account_id,
				gross,
				fee,
				net,
				await feeBps(client),
				escrow,
				`close-${listing.id}`,
			],
		);
		await client.query(
			"UPDATE portal.market_bid SET status = 'vencedor' WHERE id = $1",
			[won.id],
		);
		await client.query(
			"UPDATE portal.market_listing SET status = 'vendido', updated_at = now() WHERE id = $1",
			[listing.id],
		);
		await bumpReputation(client, listing.seller_account_id);
		await notify(
			client,
			won.bidder_account_id,
			"arrematado",
			"transacao",
			firstRow(tx.rows).id,
		);
		await notify(
			client,
			listing.seller_account_id,
			"vendido",
			"transacao",
			firstRow(tx.rows).id,
		);
		return {
			closed: true,
			transactionId: firstRow(tx.rows).id,
			winner: won.bidder_account_id,
		};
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
	for (const row of due.rows)
		results.push(
			await closeAuction(row.id).catch((error) => ({
				id: row.id,
				error: String(error),
			})),
		);
	return results;
}
