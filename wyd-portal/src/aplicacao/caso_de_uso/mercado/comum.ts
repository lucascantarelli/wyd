import type { PoolClient } from "pg";

import { assert } from "@/dominio/erro";

export const MAX_ACTIVE_LISTINGS = 50;
export const MAX_BIDS_PER_MINUTE = 20;
export const DEFAULT_FEE_BPS = 500;

export function keyOf(value: string | null | undefined): string {
	assert(
		value && value.length >= 8 && value.length <= 128,
		"idempotencia_obrigatoria",
		"Idempotency-Key obrigatória",
	);
	return value;
}

export async function feeBps(client: PoolClient): Promise<number> {
	const result = await client.query<{ fee_bps: number }>(
		`SELECT fee_bps FROM portal.market_fee_rule
      WHERE effective_from <= now() ORDER BY effective_from DESC LIMIT 1`,
	);
	return result.rows[0]?.fee_bps ?? DEFAULT_FEE_BPS;
}

/** Saldo é cache do ledger; toda escrita passa por aqui dentro da mesma transação. */
export async function move(
	client: PoolClient,
	accountId: string,
	amount: number,
	kind: string,
	idempotencyKey: string,
	ref: { kind: string; id: string | null } = { kind: "recarga", id: null },
): Promise<number> {
	assert(
		Number.isSafeInteger(amount) && amount !== 0,
		"valor_invalido",
		"valor do lançamento inválido",
	);
	const wallet = await client.query<{ balance: string }>(
		"SELECT balance FROM portal.market_wallet WHERE account_id = $1 FOR UPDATE",
		[accountId],
	);
	if (wallet.rowCount === 0) {
		await client.query(
			"INSERT INTO portal.market_wallet (account_id) VALUES ($1)",
			[accountId],
		);
	}
	const current = Number(wallet.rows[0]?.balance ?? 0);
	const next = current + amount;
	assert(next >= 0, "saldo_insuficiente", "saldo insuficiente", 409);
	await client.query(
		"UPDATE portal.market_wallet SET balance = $2, updated_at = now() WHERE account_id = $1",
		[accountId, next],
	);
	await client.query(
		`INSERT INTO portal.market_ledger (account_id, kind, amount, balance_after, ref_kind, ref_id, idempotency_key)
     VALUES ($1, $2, $3, $4, $5, $6, $7)`,
		[accountId, kind, amount, next, ref.kind, ref.id, idempotencyKey],
	);
	return next;
}

export async function feeSink(
	client: PoolClient,
	amount: number,
	idempotencyKey: string,
	refId: string,
) {
	assert(amount >= 0, "taxa_invalida", "taxa inválida");
	if (amount === 0) return;
	// Conta 0 é o sumidouro da taxa: não tem carteira e não devolve saldo a ninguém.
	await client.query(
		`INSERT INTO portal.market_ledger (account_id, kind, amount, balance_after, ref_kind, ref_id, idempotency_key)
     VALUES (0, 'taxa', $1, 0, 'transacao', $2, $3)`,
		[amount, refId, idempotencyKey],
	);
}

export async function notify(
	client: PoolClient,
	accountId: string,
	kind: string,
	refKind: string,
	refId: string,
) {
	await client.query(
		`INSERT INTO portal.market_notification (account_id, kind, ref_kind, ref_id)
     SELECT $1, $2, $3, $4
      WHERE NOT EXISTS (
        SELECT 1 FROM portal.market_notification
         WHERE account_id = $1 AND kind = $2 AND ref_kind = $3 AND ref_id = $4)`,
		[accountId, kind, refKind, refId],
	);
}

export async function bumpReputation(
	client: PoolClient,
	accountId: string,
	disputed = false,
) {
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

export async function ownedCharacter(
	client: PoolClient,
	accountId: string,
	characterId: string,
) {
	const result = await client.query(
		"SELECT 1 FROM portal.v_character WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
		[characterId, accountId],
	);
	assert(
		result.rowCount === 1,
		"personagem_invalido",
		"personagem não pertence à conta",
		403,
	);
}
