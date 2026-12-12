import { notFound } from "next/navigation";

import { obterArmario } from "@/aplicacao/caso_de_uso/personagem";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";
import { normalizeFilter } from "@/dominio/armaria-filtro";
import { PerfilCabecalho } from "./_components/cabecalho";
import { EquipamentoCartao } from "./_components/equipamento";
import { HabilidadesCartao } from "./_components/habilidades";

export const dynamic = "force-dynamic";

export async function generateMetadata() {
	return {
		robots: { index: false, follow: false },
	};
}

export default async function CharacterPage({
	params,
	searchParams,
}: {
	params: Promise<{ id: string }>;
	searchParams: Promise<{
		ordem?: string;
		categoria?: string;
		texto?: string;
		slot?: string;
		grau?: string;
	}>;
}) {
	const { id } = await params;
	const { ordem, categoria, texto, slot, grau } = await searchParams;
	const leitura = new GatewayLeitura();
	const profile = await obterArmario(leitura, id);
	if (!profile) notFound();
	const { character, equipment } = profile;

	return (
		<main className="page">
			<PerfilCabecalho character={character} />
			<EquipamentoCartao
				characterId={character.character_id}
				equipment={equipment}
				ordem={ordem}
				filtro={normalizeFilter(categoria, texto, slot, grau)}
				texto={texto?.trim()}
			/>
			<HabilidadesCartao skills={profile.skills} />
		</main>
	);
}
