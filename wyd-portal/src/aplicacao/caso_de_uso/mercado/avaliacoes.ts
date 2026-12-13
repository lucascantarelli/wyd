import { chamar, pedir } from "@/adaptadores/saida/gateway/portal";

import { afirmar } from "@/dominio/erro";

export async function review(input: {
	accountId: string;
	transactionId: string;
	rating: number;
	comment?: string;
}) {
	afirmar(
		input.rating >= 1 && input.rating <= 5,
		"nota_invalida",
		"nota precisa estar entre 1 e 5",
	);
	const data = await pedir(
		"POST",
		`/portal-market/transactions/${input.transactionId}/reviews`,
		{
			account_id: Number(input.accountId),
			rating: input.rating,
			comment: input.comment?.slice(0, 500) ?? null,
		},
	);
	return { id: String(data.id) };
}

export async function hideReview(reviewId: string, hidden: boolean) {
	const data = await pedir("PATCH", `/portal-market/reviews/${reviewId}`, {
		hidden,
	});
	return { changed: data.changed === true };
}

export interface Reputacao {
	sales_completed: number;
	sales_disputed: number;
	disputes_lost: number;
	rating_sum: number;
	rating_count: number;
	average: string | null;
}

export async function reputation(accountId: string): Promise<Reputacao> {
	const { status, json } = await chamar(
		"GET",
		`/portal-market/accounts/${accountId}/reputation`,
	);
	if (status !== 200) {
		return {
			sales_completed: 0,
			sales_disputed: 0,
			disputes_lost: 0,
			rating_sum: 0,
			rating_count: 0,
			average: null,
		};
	}
	return (json.data ?? json) as Reputacao;
}

export interface Notificacao {
	id: string;
	kind: string;
	ref_kind: string;
	ref_id: string;
	item_name: string | null;
	amount: string | null;
	read_at: Date | null;
	created_at: Date;
}

interface NotificacaoBruta extends Omit<Notificacao, "read_at" | "created_at"> {
	read_at: string | null;
	created_at: string;
}

export async function notifications(
	accountId: string,
): Promise<{ items: Notificacao[]; unread: number }> {
	const { status, json } = await chamar(
		"GET",
		`/portal-market/accounts/${accountId}/notifications`,
	);
	if (status !== 200) return { items: [], unread: 0 };
	const itens = Array.isArray(json.items) ? json.items : [];
	return {
		items: (itens as NotificacaoBruta[]).map((row) => ({
			...row,
			read_at: row.read_at ? new Date(row.read_at) : null,
			created_at: new Date(row.created_at),
		})),
		unread: typeof json.unread === "number" ? json.unread : 0,
	};
}

export async function markNotificationsRead(accountId: string) {
	const { status, json } = await chamar(
		"POST",
		`/portal-market/accounts/${accountId}/notifications/read`,
	);
	return status === 200 && typeof json.read === "number" ? json.read : 0;
}
