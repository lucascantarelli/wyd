import Link from "next/link";
import { notFound } from "next/navigation";
import {
	getListing,
	money,
	reputation,
	tipoAnuncio,
} from "@/aplicacao/caso_de_uso/mercado";
import { ApiForm } from "@/componentes/api-form";

/** Detalhe de um anúncio, com o formulário de compra ou de lance. */
export async function AnuncioDetalhe({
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
				{tipoAnuncio(listing.kind)} · {listing.status}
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
