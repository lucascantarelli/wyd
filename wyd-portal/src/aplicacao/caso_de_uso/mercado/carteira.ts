import { chamar, pedirLista } from "@/adaptadores/saida/gateway/portal";

export interface Wallet {
	accountId: string;
	balance: string;
	currency: string;
	ledgerSum: string;
}

export async function wallet(accountId: string): Promise<Wallet> {
	const { status, json } = await chamar(
		"GET",
		`/portal-market/accounts/${accountId}/wallet`,
	);
	const row = (status === 200 ? (json.data ?? json) : {}) as {
		balance?: unknown;
		currency?: unknown;
		ledger_sum?: unknown;
	};
	return {
		accountId,
		balance: String(row.balance ?? "0"),
		currency: typeof row.currency === "string" ? row.currency : "portal_credit",
		ledgerSum: String(row.ledger_sum ?? "0"),
	};
}

export interface Lancamento {
	id: string;
	kind: string;
	amount: number;
	balance_after: number;
	ref_kind: string;
	ref_id: string | null;
	created_at: Date;
}

interface LancamentoBruto extends Omit<Lancamento, "created_at"> {
	created_at: string;
}

export async function ledger(
	accountId: string,
	limit = 50,
): Promise<Lancamento[]> {
	const rows = await pedirLista<LancamentoBruto>(
		"GET",
		`/portal-market/accounts/${accountId}/ledger?limit=${limit}`,
	);
	return rows.map((row) => ({ ...row, created_at: new Date(row.created_at) }));
}
