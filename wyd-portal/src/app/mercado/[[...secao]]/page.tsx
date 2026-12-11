import { notFound } from "next/navigation";

import { getSession } from "@/auth/session";
import { AnuncioDetalhe } from "./_components/anuncio";
import { Avisos } from "./_components/avisos";
import { Carteira } from "./_components/carteira";
import { MercadoLista } from "./_components/lista";
import { MeusAnuncios } from "./_components/meus-anuncios";

export const dynamic = "force-dynamic";

export default async function MarketPage({
	params,
}: {
	params: Promise<{ secao?: string[] }>;
}) {
	const { secao = [] } = await params;
	const session = await getSession();
	const personId = session?.personId;
	const [primeiro] = secao;

	if (primeiro === "carteira") return <Carteira personId={personId} />;
	if (primeiro === "minhas") return <MeusAnuncios personId={personId} />;
	if (primeiro === "notificacoes") return <Avisos personId={personId} />;
	if (primeiro && /^\d+$/.test(primeiro)) {
		return <AnuncioDetalhe id={primeiro} personId={personId} />;
	}
	if (secao.length > 0) notFound();
	return <MercadoLista />;
}
