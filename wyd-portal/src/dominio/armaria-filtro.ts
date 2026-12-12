import type { EquipmentItem } from "@/dominio/armaria";

/** Nome de cada um dos dezesseis slots de `game.character_item`. */
export const SLOT_NAME = [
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
export const SLOT_GROUPS: Record<string, { label: string; slots: number[] }> = {
	armadura: { label: "Armadura", slots: [0, 1, 2, 3, 4] },
	arma: { label: "Arma", slots: [5, 6] },
	acessorio: {
		label: "Acessório",
		slots: [7, 8, 9, 10, 11, 12, 13, 14],
	},
	especial: { label: "Item especial", slots: [15] },
};

export type Filtro = {
	grupo?: string;
	termo: string;
	slot?: number;
	grau?: number;
};

/** Sem caixa e sem acento, para `?texto=espada` achar "Espada" e `?texto=acessorio` achar "Acessório". */
export function semAcento(texto: string): string {
	return texto
		.normalize("NFD")
		.replace(/[\u0300-\u036f]/g, "")
		.toLowerCase();
}

/** Categoria fora do mapa, slot fora de 0–15, grau não numérico e texto vazio não filtram nada:
 *  o parâmetro errado não esconde item. */
export function normalizeFilter(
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
export function filterEquipment(
	equipment: EquipmentItem[],
	filtro: Filtro,
): EquipmentItem[] {
	const grupo = filtro.grupo ? SLOT_GROUPS[filtro.grupo] : undefined;
	const slots = grupo ? new Set(grupo.slots) : null;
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
export function sortEquipment(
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

export type SlotRowData = { slot: number; item?: EquipmentItem };

/** Linhas da tabela na ordem pedida. Sem filtro, os 16 slots aparecem em ordem de slot; por nome ou
 *  refino, os slots preenchidos vêm na ordem pedida e os vazios fecham a lista em ordem de slot.
 *  Com filtro, só as linhas que casam aparecem, e o resumo acima da tabela diz quantos slots sobraram. */
export function equipmentRows(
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

/** Só os graus que o personagem tem: opção sem item é opção que devolve zero. */
export function grausDeEquipamento(equipment: EquipmentItem[]): number[] {
	return [
		...new Set(
			equipment
				.map((item) => item.grade)
				.filter((grau): grau is number => grau !== null),
		),
	].sort((a, b) => a - b);
}

/** URL da própria página só com os parâmetros que continuam valendo. */
export function hrefDoPerfil({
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
