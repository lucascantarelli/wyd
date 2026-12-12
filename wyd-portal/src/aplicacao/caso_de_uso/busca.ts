import type { Leitura } from "@/aplicacao/porta/leitura";

export async function buscar(leitura: Leitura, query: string) {
	return leitura.search(query);
}
