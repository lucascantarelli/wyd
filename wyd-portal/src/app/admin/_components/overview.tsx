import { dashboard } from "@/aplicacao/caso_de_uso/admin";

import { Shell } from "./shell";

export async function Overview() {
	const data = await dashboard();
	return (
		<Shell title="Painel administrativo">
			<div className="grid-two">
				<section className="card">
					<h2>Pessoas</h2>
					<p>{data.persons}</p>
				</section>
				<section className="card">
					<h2>Contas de jogo</h2>
					<p>{data.accounts}</p>
				</section>
				<section className="card">
					<h2>Personagens vivos</h2>
					<p>{data.characters}</p>
				</section>
				<section className="card">
					<h2>Online</h2>
					<p>{data.online}</p>
				</section>
				<section className="card">
					<h2>Anúncios ativos</h2>
					<p>{data.listings}</p>
				</section>
				<section className="card">
					<h2>Disputas abertas</h2>
					<p>{data.open_disputes}</p>
				</section>
			</div>
		</Shell>
	);
}
