import { adminPut } from "@/adaptadores/saida/admin/cliente";
import { chamar, pedirLista } from "@/adaptadores/saida/gateway/portal";
import { ErroHttp, requisitarHttp } from "@/adaptadores/saida/http/cliente";
import { afirmar } from "@/dominio/erro";

export {
	canalSemMudanca,
	idempotencyKeyValida,
	notaValida,
} from "@/dominio/admin";

export interface CanalAdmin {
	group_id: number;
	channel: number;
	host: string;
	status_url: string;
	enabled: boolean;
	max_players: number;
	maintenance: boolean;
	role: string;
	note: string;
	updated_at: Date;
}

interface CanalBruto extends Omit<CanalAdmin, "updated_at"> {
	updated_at: string;
}

export async function channels(): Promise<CanalAdmin[]> {
	const rows = await pedirLista<CanalBruto>("GET", "/portal-channels");
	return rows.map((row) => ({ ...row, updated_at: new Date(row.updated_at) }));
}

export interface LogAuditoria {
	id: string;
	occurred_at: Date;
	actor_kind: string;
	actor_id: string | null;
	action: string;
	target: string;
	detail: string | null;
}

interface LogBruto extends Omit<LogAuditoria, "occurred_at" | "detail"> {
	occurred_at: string;
	detail: unknown;
}

export async function logs(limit = 100): Promise<LogAuditoria[]> {
	const rows = await pedirLista<LogBruto>(
		"GET",
		`/portal-audit?limit=${limit}`,
	);
	return rows.map((row) => ({
		...row,
		occurred_at: new Date(row.occurred_at),
		detail:
			row.detail === null || row.detail === undefined
				? null
				: typeof row.detail === "string"
					? row.detail
					: JSON.stringify(row.detail),
	}));
}

export interface RevisionRow {
	id: string;
	author_kind: string;
	author_id: string | null;
	note: string;
	created_at: Date;
	applied_at: Date | null;
	changes: {
		schema: string;
		table: string;
		key: string;
		old: string | null;
		new: string | null;
	}[];
}

export async function configRevisions(limit = 50): Promise<RevisionRow[]> {
	return (await pedirLista(
		"GET",
		`/portal-config-revisions?limit=${limit}`,
	)) as RevisionRow[];
}

/** Alteração de canal é uma solicitação ao `wyd-admin`, dono da escrita (ADR-POR-0002). */
export async function updateChannel(input: {
	personId: string;
	groupId: number;
	channel: number;
	enabled: boolean;
	maintenance: boolean;
	note: string;
	idempotencyKey: string;
}) {
	afirmar(
		input.note.trim().length >= 3,
		"nota_obrigatoria",
		"nota da revisão é obrigatória",
	);
	afirmar(
		input.idempotencyKey.trim().length > 0,
		"idempotencia_obrigatoria",
		"Idempotency-Key é obrigatório",
	);
	const { status, json } = await chamar(
		"GET",
		`/portal-channels/${input.groupId}/${input.channel}`,
	);
	afirmar(status !== 404, "canal_ausente", "canal não encontrado", 404);
	afirmar(
		status === 200,
		"gateway_recusou",
		"não foi possível ler o canal",
		503,
	);
	const current = (json.data ?? json) as {
		enabled: boolean;
		maintenance: boolean;
		max_players: number;
		role: string;
	};
	if (
		current.enabled === input.enabled &&
		current.maintenance === input.maintenance
	) {
		afirmar(false, "sem_mudanca", "revisão sem mudança é recusada", 409);
	}
	const data = await adminPut(
		`/channels/${input.groupId}/${input.channel}`,
		input.personId,
		input.idempotencyKey,
		{
			max_players: current.max_players,
			maintenance: input.maintenance,
			role: current.role,
			enabled: input.enabled,
			note: input.note.trim().slice(0, 500),
		},
		input.personId,
	);
	return { revisionId: String(data.audit_id ?? "") };
}

export interface ContaAdmin {
	id: string;
	slot: number;
	login: string;
	status: string;
	role: string;
	created_at: Date;
	email: string;
	person_id: string;
}

interface ContaBruta extends Omit<ContaAdmin, "created_at"> {
	created_at: string;
}

export async function accounts(): Promise<ContaAdmin[]> {
	const rows = await pedirLista<ContaBruta>("GET", "/portal-accounts");
	return rows.map((row) => ({ ...row, created_at: new Date(row.created_at) }));
}

export interface PersonagemAdmin {
	id: string;
	name: string;
	class: string;
	level: number;
	tier: number;
	deleted_at: Date | null;
	login: string;
}

interface PersonagemBruto extends Omit<PersonagemAdmin, "deleted_at"> {
	deleted_at: string | null;
}

export async function characters(): Promise<PersonagemAdmin[]> {
	const rows = await pedirLista<PersonagemBruto>("GET", "/portal-characters");
	return rows.map((row) => ({
		...row,
		deleted_at: row.deleted_at ? new Date(row.deleted_at) : null,
	}));
}

export interface ContaDetalhe {
	id: string;
	slot: number;
	login: string;
	status: string;
	role: string;
	created_at: Date;
	last_login_at: Date | null;
}

/** Ficha administrativa: de propósito não seleciona hash, PIN, token nem sessão. */
export async function accountDetail(id: string): Promise<ContaDetalhe | null> {
	const { status, json } = await chamar("GET", `/portal-accounts/${id}`);
	if (status !== 200) return null;
	const row = (json.data ?? json) as Omit<
		ContaDetalhe,
		"created_at" | "last_login_at"
	> & {
		created_at: string;
		last_login_at: string | null;
	};
	return {
		...row,
		created_at: new Date(row.created_at),
		last_login_at: row.last_login_at ? new Date(row.last_login_at) : null,
	};
}

export interface Economia {
	id: string;
	login: string;
	coin: number;
	ledger_rows: number;
}

export async function economy(): Promise<Economia[]> {
	return pedirLista<Economia>("GET", "/portal-economy");
}

/** Métricas vêm do `wyd-ops`; falha da fonte vira “não medido”, nunca zero inventado. */
export async function externalMetrics(): Promise<{
	measuredAt: Date | null;
	source: string;
	data: Record<string, string> | null;
	error: string | null;
}> {
	const url = process.env.WYD_OPS_METRICS_URL?.trim();
	if (!url)
		return {
			measuredAt: null,
			source: "wyd-ops",
			data: null,
			error: "fonte não configurada",
		};
	try {
		const response = await requisitarHttp({ url });
		if (response.status < 200 || response.status >= 300)
			return {
				measuredAt: null,
				source: url,
				data: null,
				error: `fonte respondeu ${response.status}`,
			};
		const data: Record<string, string> = {};
		for (const line of response.corpo.split("\n")) {
			if (!line || line.startsWith("#")) continue;
			const index = line.indexOf(" ");
			if (index > 0) data[line.slice(0, index)] = line.slice(index + 1);
		}
		return { measuredAt: new Date(), source: url, data, error: null };
	} catch (erro) {
		return {
			measuredAt: null,
			source: url,
			data: null,
			error:
				erro instanceof ErroHttp && erro.tipo === "resposta_grande"
					? "fonte excedeu o limite"
					: "fonte indisponível",
		};
	}
}

export interface Painel {
	persons: number;
	accounts: number;
	characters: number;
	online: number;
	listings: number;
	open_disputes: number;
}

export async function dashboard(): Promise<Painel> {
	const { status, json } = await chamar("GET", "/portal-dashboard");
	afirmar(
		status === 200,
		"gateway_recusou",
		"não foi possível ler o painel",
		503,
	);
	return (json.data ?? json) as Painel;
}
