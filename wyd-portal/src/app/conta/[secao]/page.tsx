import Link from "next/link";
import { notFound } from "next/navigation";

import { requireSession } from "@/auth/session";
import { Consentimentos } from "./_components/consentimentos";
import { ContasDeJogo } from "./_components/personagens";
import { Sessoes } from "./_components/seguranca";

export const dynamic = "force-dynamic";

const TITLES: Record<string, string> = {
	personagens: "Personagens",
	seguranca: "Segurança",
	consentimentos: "Consentimentos",
};

export async function generateMetadata({
	params,
}: {
	params: Promise<{ secao: string }>;
}) {
	const { secao } = await params;
	return { title: TITLES[secao] ?? "Minha conta" };
}

export default async function AccountSection({
	params,
}: {
	params: Promise<{ secao: string }>;
}) {
	const { secao } = await params;
	const session = await requireSession(`/conta/${secao}`);
	if (!TITLES[secao]) notFound();

	return (
		<main className="page">
			<p className="eyebrow">Área da conta</p>
			<h1>{TITLES[secao]}</h1>
			<p className="hint">
				<Link href="/conta">← Voltar para a conta</Link>
			</p>
			{secao === "personagens" ? (
				<ContasDeJogo personId={session.personId} />
			) : null}
			{secao === "seguranca" ? <Sessoes personId={session.personId} /> : null}
			{secao === "consentimentos" ? (
				<Consentimentos personId={session.personId} />
			) : null}
		</main>
	);
}
