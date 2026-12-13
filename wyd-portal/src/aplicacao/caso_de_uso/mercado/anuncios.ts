import { pedir } from "@/adaptadores/saida/gateway/portal";

import { afirmar } from "@/dominio/erro";
import { keyOf } from "./comum";

export async function createListing(input: {
	accountId: string;
	characterId: string;
	slot: number;
	itemIndex: number;
	qty: number;
	price: number;
	kind: "venda" | "leilao";
	endsAt?: string | null;
	buyoutPrice?: number | null;
	idempotencyKey: string | null;
}) {
	const key = keyOf(input.idempotencyKey);
	afirmar(input.price > 0, "preco_invalido", "preço precisa ser positivo");
	afirmar(
		input.kind === "venda" || input.kind === "leilao",
		"tipo_invalido",
		"tipo de anúncio inválido",
	);
	if (input.kind === "leilao") {
		afirmar(
			!!input.endsAt && new Date(input.endsAt).getTime() > Date.now(),
			"prazo_invalido",
			"leilão exige prazo futuro",
		);
	}
	// A custódia, o item do slot e a taxa são do gateway (`G4`): o portal manda o slot e recebe o
	// identificador do anúncio. Repetir a mesma chave devolve o anúncio já criado.
	const data = await pedir("POST", "/portal-market/listings", {
		account_id: Number(input.accountId),
		character_id: Number(input.characterId),
		slot: input.slot,
		qty: input.qty,
		price: input.price,
		kind: input.kind,
		ends_at: input.kind === "leilao" ? input.endsAt : null,
		buyout_price: input.buyoutPrice ?? null,
		idempotency_key: key,
	});
	return { id: String(data.id), reused: data.reused === true };
}

export async function buy(input: {
	accountId: string;
	listingId: string;
	characterId: string;
	idempotencyKey: string | null;
}) {
	const key = keyOf(input.idempotencyKey);
	const data = await pedir(
		"POST",
		`/portal-market/listings/${input.listingId}/purchase`,
		{
			account_id: Number(input.accountId),
			character_id: Number(input.characterId),
			idempotency_key: key,
		},
	);
	return {
		transactionId: String(data.transaction_id),
		gross: Number(data.gross),
		fee: Number(data.fee),
		net: Number(data.net),
		reused: data.reused === true,
	};
}
