import { pedir } from "@/adaptadores/saida/gateway/portal";
import { afirmar } from "@/dominio/erro";
import { keyOf } from "./comum";

export async function bid(input: {
	accountId: string;
	listingId: string;
	amount: number;
	idempotencyKey: string | null;
}) {
	const key = keyOf(input.idempotencyKey);
	afirmar(
		Number.isSafeInteger(input.amount) && input.amount > 0,
		"lance_invalido",
		"valor do lance inválido",
	);
	const data = await pedir(
		"POST",
		`/portal-market/listings/${input.listingId}/bids`,
		{
			account_id: Number(input.accountId),
			amount: input.amount,
			idempotency_key: key,
		},
	);
	return {
		bidId: String(data.bid_id),
		amount: Number(data.amount),
		reused: data.reused === true,
	};
}
