import type { PoolClient } from "pg";

import { deliverEscrow, returnEscrow } from "@/adaptadores/saida/admin/cliente";
import {
	db,
	firstRow,
	withTransaction,
} from "@/adaptadores/saida/banco/adapter";

import { assert } from "@/dominio/erro";
import { bumpReputation, feeBps, feeSink, move, notify } from "./comum";

/** `escrow_ref` de um anúncio que já foi lido na mesma transação. */
async function escrowRefOf(client: PoolClient, listingId: string) {
	const result = await client.query<{ escrow_ref: string }>(
		"SELECT escrow_ref FROM portal.market_listing WHERE id = $1",
		[listingId],
	);
	return firstRow(result.rows).escrow_ref;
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
		const listing = found.rows[0];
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
			buyerCharacter.rows[0]?.id,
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
