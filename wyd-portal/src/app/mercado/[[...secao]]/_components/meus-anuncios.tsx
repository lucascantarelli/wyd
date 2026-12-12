import Link from "next/link";

import { ApiForm } from "@/componentes/api-form";
import {
	accountForPerson,
	charactersOf,
	listGameAccounts,
} from "@/aplicacao/caso_de_uso/conta";
import { money, myListings } from "@/aplicacao/caso_de_uso/mercado";
import { Entrar } from "./entrar";

/** Anúncios do vendedor e o formulário que cria o próximo. */
export async function MeusAnuncios({ personId }: { personId?: string }) {
	if (!personId) return <Entrar />;
	const accountId = await accountForPerson(personId);
	const listings = await myListings(accountId);
	const accounts = await listGameAccounts(personId);
	const characters = charactersOf(accounts);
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
