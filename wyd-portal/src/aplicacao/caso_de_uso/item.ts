import type { Leitura } from "@/aplicacao/porta/leitura";

export async function obterItem(leitura: Leitura, index: number) {
	/* Índice fora da faixa do cliente não chega ao gateway: é `404` na página, como antes. */
	if (!Number.isSafeInteger(index) || index < 0 || index > 32767) return null;
	return leitura.getItem(index);
}
