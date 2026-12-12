/** Validação pura do admin. */

export function notaValida(nota: string): boolean {
	return nota.trim().length >= 3;
}

export function idempotencyKeyValida(key: string): boolean {
	return key.trim().length > 0;
}

export function canalSemMudanca(
	current: { enabled: boolean; maintenance: boolean },
	input: { enabled: boolean; maintenance: boolean },
): boolean {
	return (
		current.enabled === input.enabled &&
		current.maintenance === input.maintenance
	);
}
