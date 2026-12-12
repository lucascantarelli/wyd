import type { Leitura } from "@/aplicacao/porta/leitura";

export async function homeStats(leitura: Leitura) {
	const bruto = await leitura.homeStats();
	return {
		characters: bruto.characters,
		accounts: bruto.accounts,
		online: bruto.online,
		measuredAt: new Date(bruto.measured_at),
	};
}
