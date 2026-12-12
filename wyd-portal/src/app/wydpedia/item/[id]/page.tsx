import Link from "next/link";
import { notFound } from "next/navigation";

import { obterItem } from "@/aplicacao/caso_de_uso/item";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export const dynamic = "force-dynamic";

export default async function ItemPage({
	params,
}: {
	params: Promise<{ id: string }>;
}) {
	const { id } = await params;
	if (!/^\d+$/.test(id)) notFound();
	const leitura = new GatewayLeitura();
	const item = await obterItem(leitura, Number(id));
	if (!item) notFound();
	return (
		<main className="page">
			<p className="eyebrow">
				Item #{item.item_index} · {item.kind_slug ?? "categoria não provada"}
			</p>
			<h1>{item.name}</h1>
			<section className="card">
				<dl className="details">
					<div>
						<dt>Grau</dt>
						<dd>{item.grade}</dd>
					</div>
					<div>
						<dt>Nível</dt>
						<dd>{item.req_level}</dd>
					</div>
					<div>
						<dt>Força / Int / Dex / Con</dt>
						<dd>
							{item.req_str} / {item.req_int} / {item.req_dex} / {item.req_con}
						</dd>
					</div>
					<div>
						<dt>Efeitos</dt>
						<dd>
							{item.effect_labels?.length ? item.effect_labels.join(", ") : "—"}
						</dd>
					</div>
					<div>
						<dt>Origem da estatística</dt>
						<dd>
							<code>{item.stat_source}</code>
						</dd>
					</div>
				</dl>
				<p className="notice">
					Dano, alcance e durabilidade não são medidos nesta ficha: a origem
					declarada é o nome do efeito, não um número inventado. O nome do
					efeito traduz o símbolo de <code>content.item_effect</code>; ele não
					mede efeito.
				</p>
			</section>
			<p>
				<Link href={`/busca?q=${encodeURIComponent(item.name)}`}>
					Buscar itens parecidos
				</Link>{" "}
				· <Link href="/atlas">Atlas</Link>
			</p>
		</main>
	);
}
