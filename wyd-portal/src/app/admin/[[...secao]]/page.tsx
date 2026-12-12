import Link from "next/link";
import { forbidden, redirect } from "next/navigation";

import { getSession } from "@/auth/session";
import { requireStaff } from "@/auth/staff";

import { AccountDetail } from "../_components/account-detail";
import { Accounts } from "../_components/accounts";
import { Channels } from "../_components/channels";
import { GuideAdmin, LauncherAdmin, NewsAdmin } from "../_components/cms";
import { Config } from "../_components/config";
import { Economy } from "../_components/economy";
import { Logs } from "../_components/logs";
import { MarketAdmin } from "../_components/market";
import { Monitoring } from "../_components/monitoring";
import { Overview } from "../_components/overview";
import { Players } from "../_components/players";
import { Security } from "../_components/security";

export const dynamic = "force-dynamic";

export default async function AdminPage({
	params,
}: {
	params: Promise<{ secao?: string[] }>;
}) {
	const session = await getSession();
	if (!session) redirect("/login?next=/admin");
	try {
		await requireStaff(session.role);
	} catch {
		forbidden();
	}
	const { secao = [] } = await params;
	const path = secao.join("/");

	if (path === "") return <Overview />;
	if (path === "canais") return <Channels />;
	if (path === "logs") return <Logs />;
	if (path === "config") return <Config />;
	if (path.startsWith("monitoramento/")) {
		const screen = path.split("/")[1];
		if (screen) return <Monitoring screen={screen} />;
	}
	if (path === "jogadores") return <Players />;
	if (path === "contas") return <Accounts />;
	if (path.startsWith("contas/")) {
		const id = secao[1];
		if (id) return <AccountDetail id={id} />;
	}
	if (path === "economia") return <Economy />;
	if (path === "seguranca") return <Security personId={session.personId} />;
	if (path === "conteudo/noticias") return <NewsAdmin />;
	if (path === "conteudo/wydpedia") return <GuideAdmin />;
	if (path === "launcher") return <LauncherAdmin />;
	if (path === "mercado" || path === "mercado/disputas") return <MarketAdmin />;
	return (
		<main className="page">
			<h1>Seção administrativa não encontrada</h1>
			<Link href="/admin">← Admin</Link>
		</main>
	);
}
