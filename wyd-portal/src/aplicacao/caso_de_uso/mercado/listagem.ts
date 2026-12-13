import { chamar, pedirLista } from "@/adaptadores/saida/gateway/portal";

export interface Anuncio {
	id: string;
	kind: string;
	item_index: number;
	qty: number;
	refine: number;
	ancient: boolean;
	price: number;
	buyout_price: number | null;
	fee_bps: number;
	ends_at: Date | null;
	status: string;
	bid_count: number;
	created_at: Date;
	item_name: string | null;
	grade: string | null;
	effect_names: string[] | null;
	stat_source: string | null;
	seller_account_id: string;
}

interface AnuncioBruto extends Omit<Anuncio, "ends_at" | "created_at"> {
	ends_at: string | null;
	created_at: string;
}

function anuncio(row: AnuncioBruto): Anuncio {
	return {
		...row,
		ends_at: row.ends_at ? new Date(row.ends_at) : null,
		created_at: new Date(row.created_at),
	};
}

export async function listMarket(
	filter: { kind?: string; q?: string; sort?: string } = {},
): Promise<Anuncio[]> {
	const consulta = new URLSearchParams();
	if (filter.kind) consulta.set("kind", filter.kind);
	if (filter.q) consulta.set("q", filter.q);
	if (filter.sort) consulta.set("sort", filter.sort);
	const sufixo = consulta.size > 0 ? `?${consulta.toString()}` : "";
	const rows = await pedirLista<AnuncioBruto>(
		"GET",
		`/portal-market/listings${sufixo}`,
	);
	return rows.map(anuncio);
}

export async function getListing(id: string): Promise<Anuncio | null> {
	if (!/^\d+$/.test(id)) return null;
	const { status, json } = await chamar("GET", `/portal-market/listings/${id}`);
	if (status !== 200) return null;
	return anuncio((json.data ?? json) as AnuncioBruto);
}

export interface MeuAnuncio {
	id: string;
	kind: string;
	item_index: number;
	price: number;
	status: string;
	escrow_ref: string;
	ends_at: Date | null;
	created_at: Date;
}

interface MeuAnuncioBruto extends Omit<MeuAnuncio, "ends_at" | "created_at"> {
	ends_at: string | null;
	created_at: string;
}

export async function myListings(accountId: string): Promise<MeuAnuncio[]> {
	const rows = await pedirLista<MeuAnuncioBruto>(
		"GET",
		`/portal-market/accounts/${accountId}/listings`,
	);
	return rows.map((row) => ({
		...row,
		ends_at: row.ends_at ? new Date(row.ends_at) : null,
		created_at: new Date(row.created_at),
	}));
}
