import Link from "next/link";
import { notFound } from "next/navigation";

import { obterNoticia } from "@/aplicacao/caso_de_uso/noticias";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export const dynamic = "force-dynamic";

export default async function NewsItem({
	params,
}: {
	params: Promise<{ slug: string }>;
}) {
	const { slug } = await params;
	const leitura = new GatewayLeitura();
	const news = await obterNoticia(leitura, slug);
	if (!news) notFound();
	return (
		<main className="page">
			<p className="eyebrow">{news.published_at.toLocaleString("pt-BR")}</p>
			<h1>{news.title}</h1>
			<p className="lead">{news.summary}</p>
			<article className="card">
				<pre className="body-text">{news.body_md}</pre>
			</article>
			<Link href="/noticias">← Todas as notícias</Link>
		</main>
	);
}
