import Link from "next/link";
import { notFound } from "next/navigation";

import { ActionButton, ApiForm } from "@/app/_components/api-form";
import { getSession } from "@/auth/session";
import { accountForPerson, listGameAccounts } from "@/bff/dominio/conta";
import {
	getListing,
	ledger,
	listMarket,
	myListings,
	notifications,
	reputation,
	wallet,
} from "@/bff/dominio/mercado";

export const dynamic = "force-dynamic";

function money(value: string | number) {
	return new Intl.NumberFormat("pt-BR").format(Number(value));
}

export default async function MarketPage({
	params,
}: {
	params: Promise<{ secao?: string[] }>;
}) {
	const { secao = [] } = await params;
	const session = await getSession();
	if (secao[0] === "carteira")
		return <WalletPage personId={session?.personId} />;
	if (secao[0] === "minhas")
		return <MyListingsPage personId={session?.personId} />;
	if (secao[0] === "notificacoes")
		return <NotificationsPage personId={session?.personId} />;
	if (secao[0] && /^\d+$/.test(secao[0]))
		return <ListingPage id={secao[0]} personId={session?.personId} />;
	if (secao.length > 0) notFound();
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
									<td>{item.kind}</td>
									<td>{money(item.price)}</td>
									<td>
										{item.ends_at
											? new Date(item.ends_at).toLocaleString("pt-BR")
											: "—"}
									</td>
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

async function ListingPage({
	id,
	personId,
}: {
	id: string;
	personId?: string;
}) {
	const listing = await getListing(id);
	if (!listing) notFound();
	const seller = await reputation(listing.seller_account_id);
	return (
		<main className="page">
			<p className="eyebrow">
				{listing.kind} · {listing.status}
			</p>
			<h1>{listing.item_name ?? `Item #${listing.item_index}`}</h1>
			<p className="lead">
				{money(listing.price)} créditos · vendedor com {seller.sales_completed}{" "}
				vendas e média {seller.average ?? "não medida"}
			</p>
			<p className="hint">
				Refino +{listing.refine} · efeitos{" "}
				{(listing.effect_names ?? []).join(", ") || "—"} · origem{" "}
				{listing.stat_source ?? "não medida"}
			</p>
			{!personId ? (
				<p>
					<Link href="/login?next=/mercado">
						Entre para comprar ou dar lance.
					</Link>
				</p>
			) : (
				<section className="card">
					<h2>{listing.kind === "leilao" ? "Dar lance" : "Comprar"}</h2>
					{listing.kind === "leilao" ? (
						<ApiForm
							endpoint={`/api/mercado/anuncios/${id}/lance`}
							submit="Enviar lance"
							success="Lance registrado."
							fields={[
								{
									name: "amount",
									label: "Valor do lance",
									type: "number",
									required: true,
								},
							]}
						/>
					) : (
						<ApiForm
							endpoint={`/api/mercado/anuncios/${id}/comprar`}
							submit="Comprar"
							success="Compra concluída."
							fields={[
								{
									name: "characterId",
									label: "ID do personagem",
									required: true,
								},
							]}
						/>
					)}
				</section>
			)}
			<p>
				<Link href="/mercado">← Mercado</Link>
			</p>
		</main>
	);
}

async function WalletPage({ personId }: { personId?: string }) {
	if (!personId) return <Login />;
	const accountId = await accountForPerson(personId);
	const [current, entries] = await Promise.all([
		wallet(accountId),
		ledger(accountId),
	]);
	return (
		<main className="page">
			<p className="eyebrow">Carteira</p>
			<h1>{money(current.balance)} créditos</h1>
			<p>
				Soma do ledger: {money(current.ledgerSum)}. Saldo e extrato precisam
				coincidir.
			</p>
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>Tipo</th>
							<th>Valor</th>
							<th>Saldo</th>
							<th>Quando</th>
						</tr>
					</thead>
					<tbody>
						{entries.map((entry) => (
							<tr key={entry.id}>
								<td>{entry.kind}</td>
								<td>{money(entry.amount)}</td>
								<td>{money(entry.balance_after)}</td>
								<td>{new Date(entry.created_at).toLocaleString("pt-BR")}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
		</main>
	);
}

async function MyListingsPage({ personId }: { personId?: string }) {
	if (!personId) return <Login />;
	const accountId = await accountForPerson(personId);
	const listings = await myListings(accountId);
	const accounts = await listGameAccounts(personId);
	const characters = accounts.flatMap((account) => account.characters);
	return (
		<main className="page">
			<p className="eyebrow">Vendedor</p>
			<h1>Meus anúncios</h1>
			{listings.length === 0 ? (
				<p>Nenhum anúncio.</p>
			) : (
				<ul>
					{listings.map((item) => (
						<li key={item.id}>
							<Link href={`/mercado/${item.id}`}>#{item.id}</Link> —{" "}
							{money(item.price)} · {item.status}
						</li>
					))}
				</ul>
			)}
			<section className="card">
				<h2>Anunciar item</h2>
				<ApiForm
					endpoint="/api/mercado/anuncios"
					submit="Criar anúncio"
					success="Anúncio criado com custódia."
					fields={[
						{
							name: "characterId",
							label: "Personagem",
							required: true,
							options: characters.map((c) => ({ value: c.id, label: c.name })),
						},
						{
							name: "slot",
							label: "Slot equipado (0–15)",
							type: "number",
							required: true,
						},
						{
							name: "itemIndex",
							label: "Item index",
							type: "number",
							required: true,
						},
						{
							name: "qty",
							label: "Quantidade",
							type: "number",
							defaultValue: "1",
						},
						{ name: "price", label: "Preço", type: "number", required: true },
						{
							name: "kind",
							label: "Tipo",
							defaultValue: "venda",
							options: [
								{ value: "venda", label: "Venda direta" },
								{ value: "leilao", label: "Leilão" },
							],
						},
						{
							name: "endsAt",
							label: "Fim do leilão (ISO)",
							type: "datetime-local",
						},
					]}
				/>
			</section>
		</main>
	);
}

async function NotificationsPage({ personId }: { personId?: string }) {
	if (!personId) return <Login />;
	const accountId = await accountForPerson(personId);
	const data = await notifications(accountId);
	return (
		<main className="page">
			<p className="eyebrow">Central de avisos</p>
			<h1>
				Avisos <span className="chip">{data.unread} não lidos</span>
			</h1>
			<ActionButton
				endpoint="/api/mercado/notificacoes"
				label="Marcar todos como lidos"
				payload={{}}
			/>
			{data.items.length === 0 ? (
				<p>Nenhum aviso.</p>
			) : (
				<ul>
					{data.items.map((item) => (
						<li key={item.id}>
							{item.read_at ? "•" : "●"} {item.kind} —{" "}
							{new Date(item.created_at).toLocaleString("pt-BR")}
						</li>
					))}
				</ul>
			)}
		</main>
	);
}

function Login() {
	return (
		<main className="page">
			<h1>Entre na sua conta</h1>
			<p>
				<Link className="button" href="/login">
					Entrar
				</Link>
			</p>
		</main>
	);
}
