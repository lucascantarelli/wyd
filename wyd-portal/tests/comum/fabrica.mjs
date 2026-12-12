export function criarPessoa(overrides = {}) {
	return {
		email: `e2e-${Date.now()}-${Math.random().toString(36).slice(2, 8)}@example.test`,
		password: "Senha-forte-2026!",
		displayName: "Teste E2E",
		...overrides,
	};
}

export function criarContaJogo(overrides = {}) {
	return {
		personId: "",
		login: `login${Math.random().toString(36).slice(2, 8)}`,
		password: "Senha-forte-2026!",
		pin: "1234",
		...overrides,
	};
}
