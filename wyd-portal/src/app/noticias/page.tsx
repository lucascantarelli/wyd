import Link from "next/link";

import { listarNoticias } from "@/aplicacao/caso_de_uso/noticias";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export const dynamic = "force-dynamic";
export const metadata = { title: "Notícias" };

export default async function NewsPage() {
	const leitura = new GatewayLeitura();
	const news = await listarNoticias(leitura, 50);
	return (
		<main className="page">
			<p className="eyebrow">Portal</p>
			<h1>Notícias</h1>
			{news.length === 0 ? <p>Nenhuma notícia publicada.</p> : null}
			{news.map((item) => (
				<article className="card" key={item.slug}>
					<h2>
						<Link href={`/noticias/${item.slug}`}>{item.title}</Link>
					</h2>
					<p>{item.summary}</p>
					<p className="hint">{item.published_at.toLocaleString("pt-BR")}</p>
				</article>
			))}
		</main>
	);
}
