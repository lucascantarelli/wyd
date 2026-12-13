import { chamar, pedir, pedirLista } from "@/adaptadores/saida/gateway/portal";
import { afirmar } from "@/dominio/erro";

export {
	canalLauncherValido,
	hashSha256Valido,
	idValido,
	manifestoHttpsValido,
	versaoSemverValida,
} from "@/dominio/cms";

export interface NoticiaResumo {
	id: string;
	slug: string;
	title: string;
	status: string;
	pinned: boolean;
	published_at: Date | null;
	updated_at: Date;
}

interface NoticiaBruta
	extends Omit<NoticiaResumo, "published_at" | "updated_at"> {
	published_at: string | null;
	updated_at: string;
}

export async function listAllNews(): Promise<NoticiaResumo[]> {
	const rows = await pedirLista<NoticiaBruta>("GET", "/portal-news");
	return rows.map((row) => ({
		...row,
		published_at: row.published_at ? new Date(row.published_at) : null,
		updated_at: new Date(row.updated_at),
	}));
}

export async function setNewsStatus(id: string, publish: boolean) {
	afirmar(/^\d+$/.test(id), "id_invalido", "notícia inválida");
	const { status, json } = await chamar("PATCH", `/portal-news/${id}`, {
		publish,
	});
	afirmar(status !== 404, "noticia_ausente", "notícia não encontrada", 404);
	afirmar(
		status === 200,
		"gateway_recusou",
		"não foi possível publicar a notícia",
		503,
	);
	return json.data ?? json;
}

export interface GuiaResumo {
	id: string;
	slug: string;
	category: string;
	title: string;
	status: string;
	published_at: Date | null;
	updated_at: Date;
}

interface GuiaBruto extends Omit<GuiaResumo, "published_at" | "updated_at"> {
	published_at: string | null;
	updated_at: string;
}

export async function listAllGuides(): Promise<GuiaResumo[]> {
	const rows = await pedirLista<GuiaBruto>("GET", "/portal-guides");
	return rows.map((row) => ({
		...row,
		published_at: row.published_at ? new Date(row.published_at) : null,
		updated_at: new Date(row.updated_at),
	}));
}

export async function setGuideStatus(id: string, publish: boolean) {
	afirmar(/^\d+$/.test(id), "id_invalido", "guia inválido");
	const { status, json } = await chamar("PATCH", `/portal-guides/${id}`, {
		publish,
	});
	afirmar(status !== 404, "guia_ausente", "guia não encontrado", 404);
	afirmar(
		status === 200,
		"gateway_recusou",
		"não foi possível publicar o guia",
		503,
	);
	return json.data ?? json;
}

export interface ReleaseListada {
	id: string;
	channel: string;
	version: string;
	manifest_url: string;
	manifest_sha256: string;
	status: string;
	released_at: Date | null;
	revoked_at: Date | null;
}

interface ReleaseBruta
	extends Omit<ReleaseListada, "released_at" | "revoked_at"> {
	released_at: string | null;
	revoked_at: string | null;
}

export async function listReleases(): Promise<ReleaseListada[]> {
	const rows = await pedirLista<ReleaseBruta>("GET", "/portal-releases");
	return rows.map((row) => ({
		...row,
		released_at: row.released_at ? new Date(row.released_at) : null,
		revoked_at: row.revoked_at ? new Date(row.revoked_at) : null,
	}));
}

/** Só publica manifesto HTTPS com SHA-256 de 64 hex; sem os dois, a versão fica draft. */
export async function publishRelease(input: {
	channel: "stable" | "beta";
	version: string;
	manifestUrl: string;
	manifestSha256: string;
	notesMd?: string;
	personId: string;
}) {
	afirmar(
		input.channel === "stable" || input.channel === "beta",
		"canal_invalido",
		"canal do launcher inválido",
	);
	afirmar(
		/^\d+\.\d+\.\d+(-[a-z0-9.]+)?$/.test(input.version),
		"versao_invalida",
		"versão semver inválida",
	);
	afirmar(
		/^https:\/\//.test(input.manifestUrl),
		"manifesto_inseguro",
		"manifesto precisa de HTTPS",
	);
	afirmar(
		/^[0-9a-f]{64}$/.test(input.manifestSha256),
		"hash_invalido",
		"SHA-256 do manifesto inválido",
	);
	const data = await pedir("POST", "/portal-releases", {
		channel: input.channel,
		version: input.version,
		manifest_url: input.manifestUrl,
		manifest_sha256: input.manifestSha256,
		notes_md: input.notesMd?.slice(0, 20_000) ?? "",
		person_id: Number(input.personId),
	});
	return data;
}
