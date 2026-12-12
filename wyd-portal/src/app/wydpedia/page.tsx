import Link from "next/link";

import { listarGuias } from "@/aplicacao/caso_de_uso/guias";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export const dynamic = "force-dynamic";
export const metadata = { title: "WYDpedia" };

export default async function WikiPage() {
	const leitura = new GatewayLeitura();
	const guides = await listarGuias(leitura);
	const categories = [...new Set(guides.map((guide) => guide.category))];
	return (
		<main className="page">
			<p className="eyebrow">Conhecimento</p>
			<h1>WYDpedia</h1>
			<form className="form compact" action="/busca" method="get">
				<label className="field">
					<span>Buscar item, guia ou mapa</span>
					<input name="q" minLength={2} required />
				</label>
				<button className="button" type="submit">
					Buscar
				</button>
			</form>
			{guides.length === 0 ? <p>Nenhum guia publicado.</p> : null}
			{categories.map((category) => (
				<section className="card" key={category}>
					<h2>{category}</h2>
					<ul>
						{guides
							.filter((guide) => guide.category === category)
							.map((guide) => (
								<li key={guide.slug}>
									<Link href={`/wydpedia/${guide.slug}`}>{guide.title}</Link>
								</li>
							))}
					</ul>
				</section>
			))}
			<p className="hint">
				<Link href="/atlas">Abrir o atlas de mapas</Link>
			</p>
		</main>
	);
}
