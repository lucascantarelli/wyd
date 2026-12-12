import type { Leitura } from "@/aplicacao/porta/leitura";

export async function listarMapas(leitura: Leitura) {
	return leitura.listMaps();
}
