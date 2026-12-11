import Link from "next/link";

import type { EquipmentItem } from "@/bff/dominio/armaria";
import {
	equipmentRows,
	type Filtro,
	filterEquipment,
	grausDeEquipamento,
	hrefDoPerfil,
	SLOT_GROUPS,
	SLOT_NAME,
} from "@/bff/dominio/armaria-filtro";

/** Tabela dos dezesseis slots, com os links de ordenação e os filtros de categoria, slot, grau e texto. */
export function EquipamentoCartao({
	characterId,
	equipment,
	ordem,
	filtro,
	texto,
}: {
	characterId: string;
	equipment: EquipmentItem[];
	ordem?: string;
	filtro: Filtro;
	texto?: string;
}) {
	const filtrando = Boolean(
		filtro.grupo ||
			filtro.termo ||
			filtro.slot !== undefined ||
			filtro.grau !== undefined,
	);
	const linhas = equipmentRows(
		filterEquipment(equipment, filtro),
		ordem,
		filtrando,
	);
	const graus = grausDeEquipamento(equipment);
	return (
		<section className="card">
			<div className="account-head">
				<h2>Equipamento</h2>
				<div>
					<Link
						className="button button-ghost"
						href={hrefDoPerfil({
							ordem: "slot",
							categoria: filtro.grupo,
							texto,
							slot: filtro.slot,
							grau: filtro.grau,
						})}
					>
						Slot
					</Link>{" "}
					<Link
						className="button button-ghost"
						href={hrefDoPerfil({
							ordem: "nome",
							categoria: filtro.grupo,
							texto,
							slot: filtro.slot,
							grau: filtro.grau,
						})}
					>
						Nome
					</Link>{" "}
					<Link
						className="button button-ghost"
						href={hrefDoPerfil({
							ordem: "refino",
							categoria: filtro.grupo,
							texto,
							slot: filtro.slot,
							grau: filtro.grau,
						})}
					>
						Refino
					</Link>
				</div>
			</div>
			<form
				className="form compact"
				action={`/personagem/${characterId}`}
				method="get"
			>
				{ordem ? <input type="hidden" name="ordem" value={ordem} /> : null}
				<label className="field">
					<span>Categoria</span>
					<select name="categoria" defaultValue={filtro.grupo ?? ""}>
						<option value="">Todas</option>
						{Object.entries(SLOT_GROUPS).map(([slug, grupo]) => (
							<option key={slug} value={slug}>
								{grupo.label}
							</option>
						))}
					</select>
				</label>
				<label className="field">
					<span>Slot</span>
					<select
						name="slot"
						defaultValue={filtro.slot !== undefined ? String(filtro.slot) : ""}
					>
						<option value="">Todos</option>
						{SLOT_NAME.map((nome, slot) => (
							<option key={nome} value={slot}>
								{slot} · {nome}
							</option>
						))}
					</select>
				</label>
				<label className="field">
					<span>Grau</span>
					<select
						name="grau"
						defaultValue={filtro.grau !== undefined ? String(filtro.grau) : ""}
					>
						<option value="">Todos</option>
						{graus.map((g) => (
							<option key={g} value={g}>
								{g}
							</option>
						))}
					</select>
				</label>
				<label className="field">
					<span>Texto no nome</span>
					<input
						name="texto"
						defaultValue={texto ?? ""}
						maxLength={40}
						placeholder="ex.: espada"
					/>
				</label>
				<button className="button" type="submit">
					Filtrar
				</button>
				{filtrando ? (
					<Link className="button button-ghost" href={hrefDoPerfil({ ordem })}>
						Limpar
					</Link>
				) : null}
			</form>
			{filtrando ? (
				<p className="hint">{`${linhas.length} de ${SLOT_NAME.length} slots com o filtro.`}</p>
			) : null}
			<div className="table-wrap">
				<table className="table perfil">
					<thead>
						<tr>
							<th>Slot</th>
							<th>Item</th>
							<th>Refino</th>
							<th>Grau</th>
							<th>Gema</th>
							<th>Efeitos</th>
						</tr>
					</thead>
					<tbody>
						{linhas.map(({ slot, item }) => (
							<SlotRow
								key={slot}
								slot={slot}
								name={SLOT_NAME[slot] ?? `Slot ${slot}`}
								item={item}
							/>
						))}
					</tbody>
				</table>
			</div>
			<p className="hint">
				A coluna Efeitos mostra o nome do símbolo vindo de{" "}
				<code>content.item_effect</code>. O nome traduz o símbolo; ele não mede
				efeito, dano nem alcance. O Grau vem de{" "}
				<code>content.item_catalog</code>. A coluna Gema mostra o índice do
				efeito e o valor gravados em <code>game.character_item</code>; o nome do
				efeito de gema não aparece porque o seed de{" "}
				<code>content.refine_gem_effect</code> segue bloqueado.
			</p>
			{filtrando && linhas.length === 0 ? (
				<p>
					Nenhum item corresponde ao filtro.{" "}
					<Link href={hrefDoPerfil({ ordem })}>Limpar filtro</Link>.
				</p>
			) : null}
		</section>
	);
}

/** Uma linha da tabela: slot vazio mostra o nome do slot e travessões. */
function SlotRow({
	slot,
	name,
	item,
}: {
	slot: number;
	name: string;
	item?: EquipmentItem;
}) {
	if (!item) {
		return (
			<tr className="slot-empty">
				<td>{slot}</td>
				<td>{name} — vazio</td>
				<td>—</td>
				<td>—</td>
				<td>—</td>
				<td>—</td>
			</tr>
		);
	}
	return (
		<tr>
			<td>{slot}</td>
			<td>
				{item.name ? (
					<Link href={`/wydpedia/item/${item.item_index}`}>{item.name}</Link>
				) : (
					<span>Item #{item.item_index} não catalogado</span>
				)}
				{item.ancient ? <span className="chip">ancient</span> : null}
			</td>
			<td>+{item.refine}</td>
			<td>{item.grade ?? "—"}</td>
			<td>
				{item.gem_effect ? `gema ${item.gem_effect} · ${item.gem_value}` : "—"}
			</td>
			<td>
				{item.effect_labels?.length ? item.effect_labels.join(", ") : "—"}
			</td>
		</tr>
	);
}
