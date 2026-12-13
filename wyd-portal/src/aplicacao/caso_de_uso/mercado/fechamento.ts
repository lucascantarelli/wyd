import { pedir } from "@/adaptadores/saida/gateway/portal";

/** Fechamento idempotente: repetir não cobra duas vezes porque o estado do anúncio é o cadeado. */
export async function closeAuction(listingId: string) {
	return pedir("POST", `/portal-market/listings/${listingId}/close`);
}

/** Job do BFF: fecha tudo que venceu, um anúncio por transação. */
export async function closeExpired(limit = 50) {
	return pedir("POST", `/portal-market/close-expired?limit=${limit}`);
}
