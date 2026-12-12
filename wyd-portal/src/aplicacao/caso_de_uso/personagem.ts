import type { Leitura } from "@/aplicacao/porta/leitura";
import type { CharacterProfile } from "@/dominio/armaria";

export async function obterArmario(
	leitura: Leitura,
	id: string,
): Promise<CharacterProfile | null> {
	if (!/^\d+$/.test(id)) return null;
	const armario = await leitura.getCharacterArmory(id);
	return (armario as CharacterProfile | null) ?? null;
}
