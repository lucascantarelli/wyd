import Link from "next/link";

import {
	dataHora,
	listMarket,
	money,
	tipoAnuncio,
} from "@/aplicacao/caso_de_uso/mercado";

/** Página inicial do mercado: atalhos e a lista de anúncios ativos. */
export async function MercadoLista() {
	const listings = await listMarket();
	return (
		<main className="page">
			<p className="eyebrow">Economia entre jogadores</p>
			<h1>Mercado</h1>
			<div className="actions">
				<Link className="button" href="/mercado/minhas">
					Meus anúncios
				</Link>
				<Link className="button button-ghost" href="/mercado/carteira">
					Carteira
				</Link>
				<Link className="button button-ghost" href="/mercado/notificacoes">
					Avisos
				</Link>
			</div>
			<form className="form compact" action="/mercado" method="get">
				<label className="field">
					<span>Buscar item</span>
					<input name="q" />
				</label>
				<button className="button" type="submit">
					Filtrar
				</button>
			</form>
			{listings.length === 0 ? (
				<p>Nenhum anúncio ativo.</p>
			) : (
				<div className="table-wrap">
					<table className="table">
						<thead>
							<tr>
								<th>Item</th>
								<th>Tipo</th>
								<th>Preço</th>
								<th>Termina</th>
								<th>Lances</th>
							</tr>
						</thead>
						<tbody>
							{listings.map((item) => (
								<tr key={item.id}>
									<td>
										<Link href={`/mercado/${item.id}`}>
											{item.item_name ?? `Item #${item.item_index}`}
										</Link>
									</td>
									<td>{tipoAnuncio(item.kind)}</td>
									<td>{money(item.price)}</td>
									<td>{dataHora(item.ends_at)}</td>
									<td>{item.bid_count}</td>
								</tr>
							))}
						</tbody>
					</table>
				</div>
			)}
		</main>
	);
}
