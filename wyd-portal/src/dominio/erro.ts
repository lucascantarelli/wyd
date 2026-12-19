/** Erro de domínio com código estável: a rota traduz para HTTP sem vazar SQL. */
export class DomainError extends Error {
	constructor(
		readonly code: string,
		message: string,
		readonly status = 400,
		readonly causa?: unknown,
	) {
		super(message);
		this.name = "DomainError";
	}
}

export function afirmar(
	condition: unknown,
	code: string,
	message: string,
	status = 400,
): asserts condition {
	if (!condition) throw new DomainError(code, message, status);
}
