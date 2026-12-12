import type { Leitura } from "@/aplicacao/porta/leitura";

export async function listarRanking(leitura: Leitura, limit: number) {
	return leitura.listRanking(limit);
}
