/** Fábrica de dados de teste para o portal. */

export interface PersonFixture {
	email: string;
	password: string;
	displayName: string;
}

export function criarPessoa(overrides?: Partial<PersonFixture>): PersonFixture {
	return {
		email: `e2e-${Date.now()}-${Math.random().toString(36).slice(2, 8)}@example.test`,
		password: "Senha-forte-2026!",
		displayName: "Teste E2E",
		...overrides,
	};
}

export interface AccountFixture {
	personId: string;
	login: string;
	password: string;
	pin: string;
}

export function criarContaJogo(
	overrides?: Partial<AccountFixture>,
): AccountFixture {
	return {
		personId: "",
		login: `login${Math.random().toString(36).slice(2, 8)}`,
		password: "Senha-forte-2026!",
		pin: "1234",
		...overrides,
	};
}
