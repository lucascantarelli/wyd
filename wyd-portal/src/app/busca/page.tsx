import Link from "next/link";

import { buscar } from "@/aplicacao/caso_de_uso/busca";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export const dynamic = "force-dynamic";
export const metadata = { title: "Busca" };

export default async function SearchPage({
	searchParams,
}: {
	searchParams: Promise<{ q?: string }>;
}) {
	const { q = "" } = await searchParams;
	const leitura = new GatewayLeitura();
	const result =
		q.trim().length >= 2
			? await buscar(leitura, q)
			: { items: [], guides: [], maps: [] };
	const empty =
		result.items.length + result.guides.length + result.maps.length === 0;
	return (
		<main className="page">
			<p className="eyebrow">WYDpedia</p>
			<h1>Busca</h1>
			<form className="form compact" action="/busca" method="get">
				<label className="field">
					<span>Termo</span>
					<input name="q" defaultValue={q} minLength={2} required />
				</label>
				<button className="button" type="submit">
					Buscar
				</button>
			</form>
			{q && empty ? <p>Nada encontrado para “{q}”.</p> : null}
			{result.items.length ? (
				<section className="card">
					<h2>Itens</h2>
					<ul>
						{result.items.map((item) => (
							<li key={item.item_index}>
								<Link href={`/wydpedia/item/${item.item_index}`}>
									{item.name}
								</Link>
							</li>
						))}
					</ul>
				</section>
			) : null}
			{result.guides.length ? (
				<section className="card">
					<h2>Guias</h2>
					<ul>
						{result.guides.map((guide) => (
							<li key={guide.slug}>
								<Link href={`/wydpedia/${guide.slug}`}>{guide.title}</Link>
							</li>
						))}
					</ul>
				</section>
			) : null}
			{result.maps.length ? (
				<section className="card">
					<h2>Mapas</h2>
					<ul>
						{result.maps.map((map) => (
							<li key={map.map_id}>
								<Link href="/atlas">
									#{map.map_id} {map.name}
								</Link>
							</li>
						))}
					</ul>
				</section>
			) : null}
		</main>
	);
}
