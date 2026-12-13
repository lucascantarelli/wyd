import Link from "next/link";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";
import { listarRanking } from "@/aplicacao/caso_de_uso/rankings";
import { nomeDaClasse } from "@/dominio/classe";

export const dynamic = "force-dynamic";
export const metadata = { title: "Rankings" };

export default async function RankingsPage() {
	const leitura = new GatewayLeitura();
	const rows = await listarRanking(leitura, 50);
	return (
		<main className="page">
			<p className="eyebrow">Ranking</p>
			<h1>Maiores personagens</h1>
			<p className="hint">
				Personagens com <code>deleted_at</code> não entram, mesmo com nível
				alto.
			</p>
			{rows.length === 0 ? (
				<p>Nenhum personagem para ranquear.</p>
			) : (
				<div className="table-wrap">
					<table className="table">
						<thead>
							<tr>
								<th>#</th>
								<th>Personagem</th>
								<th>Classe</th>
								<th>Nível</th>
								<th>EXP</th>
								<th>Guilda</th>
							</tr>
						</thead>
						<tbody>
							{rows.map((row, index) => (
								<tr key={row.id}>
									<td>{index + 1}</td>
									<td>
										<Link href={`/personagem/${row.id}`}>{row.name}</Link>
									</td>
									<td>{nomeDaClasse(row.class)}</td>
									<td>{row.level}</td>
									<td>{row.exp}</td>
									<td>{row.guild_name ?? "—"}</td>
								</tr>
							))}
						</tbody>
					</table>
				</div>
			)}
		</main>
	);
}
