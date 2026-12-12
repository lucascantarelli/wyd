import Link from "next/link";
import { notFound } from "next/navigation";

import { obterGuia } from "@/aplicacao/caso_de_uso/guias";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export const dynamic = "force-dynamic";

export default async function GuidePage({
	params,
}: {
	params: Promise<{ slug: string }>;
}) {
	const { slug } = await params;
	const leitura = new GatewayLeitura();
	const guide = await obterGuia(leitura, slug);
	if (!guide) notFound();
	return (
		<main className="page">
			<p className="eyebrow">{guide.category}</p>
			<h1>{guide.title}</h1>
			<article className="card">
				<pre className="body-text">{guide.body_md}</pre>
			</article>
			<p>
				<Link href="/busca">Buscar outro conteúdo</Link> ·{" "}
				<Link href="/atlas">Atlas</Link>
			</p>
		</main>
	);
}
