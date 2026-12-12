import Link from "next/link";

import { homeStats } from "@/aplicacao/caso_de_uso/home";
import { listarNoticias } from "@/aplicacao/caso_de_uso/noticias";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export const dynamic = "force-dynamic";

export default async function Home() {
	const leitura = new GatewayLeitura();
	const [stats, news] = await Promise.all([
		homeStats(leitura),
		listarNoticias(leitura, 3),
	]);
	const measured = new Intl.DateTimeFormat("pt-BR", {
		dateStyle: "short",
		timeStyle: "medium",
	}).format(stats.measuredAt);

	return (
		<main className="page">
			<section className="hero">
				<div className="hero-copy">
					<p className="eyebrow">Servidor privado · build 7662</p>
					<h1>Sua conta, seu personagem, uma sessão revogável.</h1>
					<p className="lead">
						O portal concentra notícias, rankings e o atlas de mapas do
						servidor. A conta, o personagem e a segurança ficam em uma área
						própria, com sessão revogável e PIN de 4 dígitos.
					</p>
					<div className="hero-actions">
						<Link className="button" href="/cadastro">
							Criar conta
						</Link>
						<Link className="button secondary" href="/login">
							Entrar
						</Link>
					</div>
				</div>
				<div className="hero-stats">
					<div>
						<strong>{stats.characters}</strong>
						<span>personagens</span>
					</div>
					<div>
						<strong>{stats.accounts}</strong>
						<span>contas</span>
					</div>
					<div>
						<strong>{stats.online}</strong>
						<span>online agora</span>
					</div>
					<p className="hint">Medido agora · {measured}</p>
				</div>
			</section>
			<section className="section">
				<div className="section-head">
					<h2>Notícias recentes</h2>
					<Link href="/noticias">Ver todas</Link>
				</div>
				{news.length === 0 ? (
					<p>Nenhuma notícia publicada.</p>
				) : (
					<div className="grid-two">
						{news.map((item) => (
							<article className="card" key={item.slug}>
								<h3>
									<Link href={`/noticias/${item.slug}`}>{item.title}</Link>
								</h3>
								<p>{item.summary}</p>
							</article>
						))}
					</div>
				)}
			</section>
		</main>
	);
}
