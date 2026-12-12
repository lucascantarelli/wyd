import Link from "next/link";

import { listarMapas } from "@/aplicacao/caso_de_uso/atlas";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export const dynamic = "force-dynamic";
export const metadata = { title: "Atlas" };

export default async function AtlasPage() {
	const leitura = new GatewayLeitura();
	const maps = await listarMapas(leitura);
	return (
		<main className="page">
			<p className="eyebrow">Mundo</p>
			<h1>Atlas</h1>
			{maps.length === 0 ? (
				<p>Nenhum mapa cadastrado; o atlas está vazio.</p>
			) : (
				<div className="grid-two">
					{maps.map((map) => (
						<article className="card" key={map.map_id}>
							<h2>
								#{map.map_id} {map.name}
							</h2>
							{map.region_id ? (
								<p className="hint">Região {map.region_id}</p>
							) : (
								<p className="hint">Sem região associada.</p>
							)}
							{map.teleports.length === 0 ? (
								<p className="hint">Sem pinos de teleporte.</p>
							) : (
								<ul>
									{map.teleports.map((teleport) => (
										<li key={teleport.id}>
											→ mapa {teleport.to_map_id} em ({teleport.to_x},{" "}
											{teleport.to_y})
										</li>
									))}
								</ul>
							)}
						</article>
					))}
				</div>
			)}
			<p>
				<Link href="/wydpedia">← WYDpedia</Link>
			</p>
		</main>
	);
}
