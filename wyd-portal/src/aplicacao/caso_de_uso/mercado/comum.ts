import { afirmar } from "@/dominio/erro";

export const MAX_ACTIVE_LISTINGS = 50;
export const MAX_BIDS_PER_MINUTE = 20;
export const DEFAULT_FEE_BPS = 500;

/**
 * Chave de idempotência do contrato: obrigatória, de 16 a 64 caracteres, só letra, número,
 * `_` e `-` — o mesmo formato que `ops.idempotency_record` aceita.
 */
export function keyOf(value: string | null | undefined): string {
	afirmar(
		value && /^[A-Za-z0-9_-]{16,64}$/.test(value),
		"idempotencia_obrigatoria",
		"Idempotency-Key obrigatória",
	);
	return value;
}
