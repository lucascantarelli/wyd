/** Porta de ações do portal. Define as operações de escrita que os casos de uso
 *  chamam. A implementação real vive em adaptadores/saida/gateway/. */

export interface Acoes {
	criarContaJogo(input: {
		personId: string;
		login: string;
		password: string;
		pin: string;
		idempotencyKey?: string;
	}): Promise<{ id: string; slot: number }>;
	atualizarCanal(input: {
		groupId: number;
		channel: number;
		enabled?: boolean;
		maintenance?: boolean;
		maxPlayers?: number;
		role?: string;
		note?: string;
		staffPersonId: number;
	}): Promise<Record<string, unknown>>;
}
