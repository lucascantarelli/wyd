/** Validação pura de conta de jogo. */

export interface GameAccount {
	id: string;
	slot: number;
	login: string;
	status: string;
	role: string;
	createdAt: Date;
	characters: { id: string; name: string; level: number; class: number }[];
}

/** Personagens visíveis de todas as contas da pessoa, na ordem das contas e dos slots. */
export function charactersOf(
	accounts: GameAccount[],
): GameAccount["characters"] {
	return accounts.flatMap((account) => account.characters);
}

/** Valida o login de jogo: 4 a 16 caracteres alfanuméricos, ponto, traço ou sublinhado. */
export function loginValido(login: string): boolean {
	return /^[A-Za-z0-9_.-]{4,16}$/.test(login.trim());
}

/** Valida a senha do jogo: ao menos 8 caracteres. */
export function senhaValida(senha: string): boolean {
	return senha.length >= 8;
}

/** Valida o PIN: quatro dígitos. */
export function pinValido(pin: string): boolean {
	return /^[0-9]{4}$/.test(pin);
}
