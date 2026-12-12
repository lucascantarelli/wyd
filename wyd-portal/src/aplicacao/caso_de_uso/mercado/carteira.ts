import { db, firstRow } from "@/adaptadores/saida/banco/adapter";

export interface Wallet {
	accountId: string;
	balance: string;
	currency: string;
	ledgerSum: string;
}

export async function wallet(accountId: string): Promise<Wallet> {
	const result = await db().query<{
		balance: string;
		currency: string;
		ledger_sum: string;
	}>(
		`SELECT coalesce(w.balance, 0)::text AS balance, coalesce(w.currency, 'portal_credit') AS currency,
            coalesce((SELECT sum(l.amount) FROM portal.market_ledger l WHERE l.account_id = $1), 0)::text AS ledger_sum
       FROM (SELECT $1::bigint AS account_id) a
       LEFT JOIN portal.market_wallet w ON w.account_id = a.account_id`,
		[accountId],
	);
	const row = firstRow(result.rows);
	return {
		accountId,
		balance: row.balance,
		currency: row.currency,
		ledgerSum: row.ledger_sum,
	};
}

export async function ledger(accountId: string, limit = 50) {
	const result = await db().query(
		`SELECT id, kind, amount, balance_after, ref_kind, ref_id, created_at
       FROM portal.market_ledger WHERE account_id = $1 ORDER BY id DESC LIMIT $2`,
		[accountId, limit],
	);
	return result.rows;
}
