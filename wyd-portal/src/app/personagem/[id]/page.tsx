import Link from "next/link";
import { notFound } from "next/navigation";
import type { CharacterProfile } from "@/bff/dominio/armaria";
import { characterProfile } from "@/bff/dominio/armaria";

export const dynamic = "force-dynamic";

type Character = CharacterProfile["character"];
type EquipmentItem = CharacterProfile["equipment"][number];
type Skill = CharacterProfile["skills"][number];

const SLOT_NAME = [
	"Capacete",
	"Armadura",
	"Calça",
	"Luva",
	"Bota",
	"Arma",
	"Escudo",
	"Capa",
	"Anel",
	"Colar",
	"Brinco",
	"Cinto",
	"Orbe",
	"Asa",
	"Montaria",
	"Item especial",
];

/** Grupos de slot de `?categoria=` (`RF-POR-022`). Desde a decisão de 2026-12-11 os dezesseis slots
 *  têm grupo: `especial` nomeia o slot 15, que antes ficava fora do formulário. */
const SLOT_GROUPS: Record<string, { label: string; slots: number[] }> = {
	armadura: { label: "Armadura", slots: [0, 1, 2, 3, 4] },
	arma: { label: "Arma", slots: [5, 6] },
	acessorio: { label: "Acessório", slots: [7, 8, 9, 10, 11, 12, 13, 14] },
	especial: { label: "Item especial", slots: [15] },
};

type Filtro = { grupo?: string; termo: string; slot?: number; grau?: number };

/** Sem caixa e sem acento, para `?texto=espada` achar "Espada" e `?texto=acessorio` achar "Acessório". */
function semAcento(texto: string): string {
	return texto
		.normalize("NFD")
		.replace(/[\u0300-\u036f]/g, "")
		.toLowerCase();
}

/** Categoria fora do mapa, slot fora de 0–15, grau não numérico e texto vazio não filtram nada:
 *  o parâmetro errado não esconde item. */
function normalizeFilter(
	categoria?: string,
	texto?: string,
	slot?: string,
	grau?: string,
): Filtro {
	const slotNum = slot && /^\d+$/.test(slot) ? Number(slot) : undefined;
	const grauNum = grau && /^\d+$/.test(grau) ? Number(grau) : undefined;
	return {
		grupo: categoria && SLOT_GROUPS[categoria] ? categoria : undefined,
		termo: semAcento(texto?.trim() ?? ""),
		slot:
			slotNum !== undefined && slotNum >= 0 && slotNum < SLOT_NAME.length
				? slotNum
				: undefined,
		grau: grauNum !== undefined && grauNum >= 0 ? grauNum : undefined,
	};
}

/** Aplica o filtro antes da ordenação. Item sem nome no catálogo não casa texto, e a combinação com
 *  `?ordem=` não descarta linha que casou. Os quatro filtros combinam por `AND`. */
function filterEquipment(
	equipment: EquipmentItem[],
	filtro: Filtro,
): EquipmentItem[] {
	const slots = filtro.grupo ? new Set(SLOT_GROUPS[filtro.grupo].slots) : null;
	return equipment.filter((item) => {
		if (slots && !slots.has(item.slot)) return false;
		if (filtro.slot !== undefined && item.slot !== filtro.slot) return false;
		if (filtro.grau !== undefined && item.grade !== filtro.grau) return false;
		if (filtro.termo && !semAcento(item.name ?? "").includes(filtro.termo))
			return false;
		return true;
	});
}

/** Ordena o equipamento pelo critério de `?ordem=`; sem critério, por slot. O desempate é o
 *  slot, como pede `RF-POR-022`, para a ordem ser estável. */
function sortEquipment(
	equipment: EquipmentItem[],
	ordem?: string,
): EquipmentItem[] {
	const lista = [...equipment];
	if (ordem === "nome") {
		lista.sort(
			(a, b) => (a.name ?? "").localeCompare(b.name ?? "") || a.slot - b.slot,
		);
	} else if (ordem === "refino") {
		lista.sort((a, b) => b.refine - a.refine || a.slot - b.slot);
	} else {
		lista.sort((a, b) => a.slot - b.slot);
	}
	return lista;
}

type SlotRowData = { slot: number; item?: EquipmentItem };

/** Linhas da tabela na ordem pedida. Sem filtro, os 16 slots aparecem em ordem de slot; por nome ou
 *  refino, os slots preenchidos vêm na ordem pedida e os vazios fecham a lista em ordem de slot.
 *  Com filtro, só as linhas que casam aparecem, e o resumo acima da tabela diz quantos slots sobraram. */
function equipmentRows(
	equipment: EquipmentItem[],
	ordem: string | undefined,
	filtrando: boolean,
): SlotRowData[] {
	const ordenados = sortEquipment(equipment, ordem);
	if (filtrando) return ordenados.map((item) => ({ slot: item.slot, item }));
	if (ordem !== "nome" && ordem !== "refino") {
		const bySlot = new Map(equipment.map((item) => [item.slot, item]));
		return SLOT_NAME.map((_, slot) => ({ slot, item: bySlot.get(slot) }));
	}
	const preenchidos: SlotRowData[] = ordenados.map((item) => ({
		slot: item.slot,
		item,
	}));
	const ocupados = new Set(equipment.map((item) => item.slot));
	const vazios: SlotRowData[] = SLOT_NAME.map((_, slot) => slot)
		.filter((slot) => !ocupados.has(slot))
		.map((slot) => ({ slot }));
	return [...preenchidos, ...vazios];
}

/** URL da própria página só com os parâmetros que continuam valendo. */
function hrefDoPerfil({
	ordem,
	categoria,
	texto,
	slot,
	grau,
}: {
	ordem?: string;
	categoria?: string;
	texto?: string;
	slot?: number;
	grau?: number;
}): string {
	const params = new URLSearchParams();
	if (ordem) params.set("ordem", ordem);
	if (categoria) params.set("categoria", categoria);
	if (texto) params.set("texto", texto);
	if (slot !== undefined) params.set("slot", String(slot));
	if (grau !== undefined) params.set("grau", String(grau));
	const query = params.toString();
	return query ? `?${query}` : "?";
}

/** `RNF-POR-008`: a tela declara o instante da leitura. O instante é do servidor, em UTC, para a
 *  hora não depender da máquina de quem abre a página. */
function instanteUTC(data: Date): string {
	const iso = data.toISOString();
	return `${iso.slice(0, 10)} ${iso.slice(11, 19)} UTC`;
}

export default async function CharacterPage({
	params,
	searchParams,
}: {
	params: Promise<{ id: string }>;
	searchParams: Promise<{
		ordem?: string;
		categoria?: string;
		texto?: string;
		slot?: string;
		grau?: string;
	}>;
}) {
	const { id } = await params;
	const { ordem, categoria, texto, slot, grau } = await searchParams;
	const profile = await characterProfile(id);
	if (!profile) notFound();
	const { character, equipment } = profile;
	const filtro = normalizeFilter(categoria, texto, slot, grau);

	return (
		<main className="page">
			<CharacterHeading character={character} />
			<EquipmentCard
				characterId={character.character_id}
				equipment={equipment}
				ordem={ordem}
				filtro={filtro}
				texto={texto?.trim()}
			/>
			<SkillsCard skills={profile.skills} />
		</main>
	);
}

/** Cabeçalho público: identidade do personagem, o instante da leitura e o que a view nunca expõe. */
function CharacterHeading({ character }: { character: Character }) {
	return (
		<>
			<p className="eyebrow">Perfil público · sem sessão</p>
			<h1>{character.name}</h1>
			<p className="lead">
				Classe {character.class} · nível {character.level} · tier{" "}
				{character.tier}
				{character.guild_name
					? ` · guilda ${character.guild_name} (${character.guild_role})`
					: " · sem guilda"}
			</p>
			<p className="hint">
				Content version {character.content_version}. Leitura do banco em{" "}
				{instanteUTC(new Date())}: a página é montada a cada pedido, então a
				janela de cache é de 0 s. Nenhum dado de conta, e-mail, IP, sessão ou
				ouro é exposto.
			</p>
		</>
	);
}

/** Tabela dos dezesseis slots, com os links de ordenação e os filtros de categoria, slot, grau e texto. */
function EquipmentCard({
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
	/** Só os graus que o personagem tem: opção sem item é opção que devolve zero. */
	const graus = [
		...new Set(
			equipment
				.map((item) => item.grade)
				.filter((g): g is number => g !== null),
		),
	].sort((a, b) => a - b);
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
							<option key={slot} value={slot}>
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
								name={SLOT_NAME[slot]}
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

/** Habilidades aprendidas e o aviso do que a ficha não publica. */
function SkillsCard({ skills }: { skills: Skill[] }) {
	return (
		<section className="card">
			<h2>Habilidades</h2>
			{skills.length === 0 ? (
				<p>Nenhuma habilidade aprendida.</p>
			) : (
				<ul>
					{skills.map((skill) => (
						<li key={`${skill.category}-${skill.skill_index}`}>
							{skill.name ?? `Skill #${skill.skill_index}`}{" "}
							<span className="chip">
								{skill.lineage_name ?? "sem linhagem no catálogo"}
							</span>{" "}
							<span className="hint">
								maestria {skill.mastery} · categoria {skill.category}
							</span>
						</li>
					))}
				</ul>
			)}
			<p className="notice">
				A ficha publica o efeito provado e declara a origem (
				<code>effect_names</code>). Dano, alcance e durabilidade não viram
				número enquanto não houver captura.
			</p>
			<p className="hint">
				O chip da habilidade é o nome da linhagem em{" "}
				<code>content.skill_lineage</code>. A categoria ao lado é o bloco de
				índice do cliente (<code>skill_index / 64</code>), não a classe nem a
				linhagem: skill que o catálogo não classificou aparece como “sem
				linhagem no catálogo” em vez de receber nome por dedução.
			</p>
		</section>
	);
}
