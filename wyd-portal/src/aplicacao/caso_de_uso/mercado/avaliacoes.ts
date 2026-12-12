import {
	db,
	firstRow,
	withTransaction,
} from "@/adaptadores/saida/banco/adapter";

import { assert } from "@/dominio/erro";
import { notify } from "./comum";

export async function review(input: {
	accountId: string;
	transactionId: string;
	rating: number;
	comment?: string;
}) {
	assert(
		input.rating >= 1 && input.rating <= 5,
		"nota_invalida",
		"nota precisa estar entre 1 e 5",
	);
	return withTransaction(async (client) => {
		const tx = await client.query<{
			buyer_account_id: string;
			seller_account_id: string;
		}>(
			"SELECT buyer_account_id, seller_account_id FROM portal.market_transaction WHERE id = $1",
			[input.transactionId],
		);
		const row = tx.rows[0];
		assert(row, "transacao_ausente", "transação não encontrada", 404);
		assert(
			row.buyer_account_id === input.accountId,
			"somente_comprador",
			"somente o comprador avalia",
			403,
		);
		const duplicate = await client.query(
			"SELECT 1 FROM portal.market_review WHERE transaction_id = $1 AND reviewer_account_id = $2",
			[input.transactionId, input.accountId],
		);
		assert(
			duplicate.rowCount === 0,
			"avaliacao_duplicada",
			"uma avaliação por transação",
			409,
		);
		const inserted = await client.query<{ id: string }>(
			`INSERT INTO portal.market_review (transaction_id, reviewer_account_id, seller_account_id, rating, comment)
       VALUES ($1,$2,$3,$4,$5) RETURNING id`,
			[
				input.transactionId,
				input.accountId,
				row.seller_account_id,
				input.rating,
				input.comment?.slice(0, 500) ?? null,
			],
		);
		await client.query(
			`UPDATE portal.market_reputation
          SET rating_sum = rating_sum + $2, rating_count = rating_count + 1, updated_at = now()
        WHERE account_id = $1`,
			[row.seller_account_id, input.rating],
		);
		await notify(
			client,
			row.seller_account_id,
			"avaliacao_recebida",
			"transacao",
			input.transactionId,
		);
		return { id: firstRow(inserted.rows).id };
	});
}

export async function hideReview(reviewId: string, hidden: boolean) {
	return withTransaction(async (client) => {
		const found = await client.query<{
			seller_account_id: string;
			rating: number;
			state: string;
		}>(
			"SELECT seller_account_id, rating, state FROM portal.market_review WHERE id = $1 FOR UPDATE",
			[reviewId],
		);
		const review = found.rows[0];
		assert(review, "avaliacao_ausente", "avaliação não encontrada", 404);
		const next = hidden ? "oculto" : "visivel";
		if (review.state === next) return { changed: false };
		await client.query(
			"UPDATE portal.market_review SET state = $2 WHERE id = $1",
			[reviewId, next],
		);
		await client.query(
			`UPDATE portal.market_reputation
          SET rating_sum = rating_sum + $2, rating_count = rating_count + $3, updated_at = now()
        WHERE account_id = $1`,
			[
				review.seller_account_id,
				hidden ? -review.rating : review.rating,
				hidden ? -1 : 1,
			],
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
	return (
		result.rows[0] ?? {
			sales_completed: 0,
			sales_disputed: 0,
			disputes_lost: 0,
			rating_sum: 0,
			rating_count: 0,
			average: null,
		}
	);
}

export async function notifications(accountId: string) {
	const [items, unread] = await Promise.all([
		db().query(
			"SELECT id, kind, ref_kind, ref_id, read_at, created_at FROM portal.market_notification WHERE account_id = $1 ORDER BY created_at DESC LIMIT 100",
			[accountId],
		),
		db().query<{ n: number }>(
			"SELECT count(*)::int AS n FROM portal.market_notification WHERE account_id = $1 AND read_at IS NULL",
			[accountId],
		),
	]);
	return { items: items.rows, unread: firstRow(unread.rows).n };
}

export async function markNotificationsRead(accountId: string) {
	const result = await db().query(
		"UPDATE portal.market_notification SET read_at = now() WHERE account_id = $1 AND read_at IS NULL",
		[accountId],
	);
	return result.rowCount ?? 0;
}
