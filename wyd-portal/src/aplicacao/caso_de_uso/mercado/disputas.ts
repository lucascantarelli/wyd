import { pedir, pedirLista } from "@/adaptadores/saida/gateway/portal";

import { afirmar } from "@/dominio/erro";

export async function openDispute(input: {
	accountId: string;
	transactionId: string;
	reasonCode: string;
	description: string;
}) {
	afirmar(
		["nao_recebido", "divergente", "cobranca_indevida", "outro"].includes(
			input.reasonCode,
		),
		"motivo_invalido",
		"motivo da disputa inválido",
	);
	afirmar(
		input.description.trim().length >= 10,
		"descricao_curta",
		"descreva a disputa com ao menos 10 caracteres",
	);
	const data = await pedir(
		"POST",
		`/portal-market/transactions/${input.transactionId}/disputes`,
		{
			account_id: Number(input.accountId),
			reason_code: input.reasonCode,
			description: input.description.trim(),
		},
	);
	return { id: String(data.id) };
}

export async function decideDispute(input: {
	personId: string;
	disputeId: string;
	resolution: "resolvida_comprador" | "resolvida_vendedor";
}) {
	afirmar(
		["resolvida_comprador", "resolvida_vendedor"].includes(input.resolution),
		"desfecho_invalido",
		"desfecho inválido",
	);
	const data = await pedir(
		"POST",
		`/portal-market/disputes/${input.disputeId}/decision`,
		{
			person_id: Number(input.personId),
			resolution: input.resolution,
		},
	);
	return { state: String(data.state) };
}

export interface Disputa {
	id: string;
	transaction_id: string;
	reason_code: string;
	state: string;
	resolution: string | null;
	created_at: Date;
	opened_by_account_id: string;
	price_gross: number;
}

interface DisputaBruta extends Omit<Disputa, "created_at"> {
	created_at: string;
}

export async function disputes(accountId?: string): Promise<Disputa[]> {
	const rows = await pedirLista<DisputaBruta>(
		"GET",
		accountId
			? `/portal-market/accounts/${accountId}/disputes`
			: "/portal-market/disputes",
	);
	return rows.map((row) => ({ ...row, created_at: new Date(row.created_at) }));
}

export async function staffAudit(limit = 100) {
	return pedirLista("GET", `/portal-audit?limit=${limit}`);
}
