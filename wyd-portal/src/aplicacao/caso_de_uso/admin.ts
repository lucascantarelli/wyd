import { adminPut } from "@/adaptadores/saida/admin/cliente";
import { db, firstRow } from "@/adaptadores/saida/banco/adapter";
import { assert } from "@/dominio/erro";

export {
	canalSemMudanca,
	idempotencyKeyValida,
	notaValida,
} from "@/dominio/admin";

export async function channels() {
	return (
		await db().query(
			`SELECT group_id, channel, host, status_url, enabled, max_players, maintenance, role, note, updated_at
       FROM portal.v_server_channel ORDER BY group_id, channel`,
		)
	).rows;
}

export async function logs(limit = 100) {
	return (
		await db().query(
			`SELECT id, occurred_at, actor_kind, actor_id, action, target, detail
       FROM ops.audit_log ORDER BY id DESC LIMIT $1`,
			[limit],
		)
	).rows;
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
	return (
		await db().query<RevisionRow>(
			`SELECT r.id, r.author_kind, r.author_id, r.note, r.created_at, r.applied_at,
            coalesce(json_agg(json_build_object('schema', c.target_schema, 'table', c.target_table,
              'key', c.target_key, 'old', c.old_value, 'new', c.new_value)) FILTER (WHERE c.id IS NOT NULL), '[]'::json) AS changes
       FROM ops.config_revision r
       LEFT JOIN ops.config_change c ON c.revision_id = r.id
      GROUP BY r.id ORDER BY r.id DESC LIMIT $1`,
			[limit],
		)
	).rows;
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
	assert(
		input.note.trim().length >= 3,
		"nota_obrigatoria",
		"nota da revisão é obrigatória",
	);
	assert(
		input.idempotencyKey.trim().length > 0,
		"idempotencia_obrigatoria",
		"Idempotency-Key é obrigatório",
	);
	const found = await db().query<{
		enabled: boolean;
		maintenance: boolean;
		max_players: number;
		role: string;
	}>(
		"SELECT enabled, maintenance, max_players, role FROM portal.v_server_channel WHERE group_id = $1 AND channel = $2",
		[input.groupId, input.channel],
	);
	const current = found.rows[0];
	assert(current, "canal_ausente", "canal não encontrado", 404);
	if (
		current.enabled === input.enabled &&
		current.maintenance === input.maintenance
	) {
		assert(false, "sem_mudanca", "revisão sem mudança é recusada", 409);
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

export async function accounts() {
	return (
		await db().query(
			`SELECT a.id, a.slot, a.login, a.status, a.role, a.created_at, p.email, p.id AS person_id
       FROM portal.v_account a JOIN portal.person p ON p.id = a.person_id
      ORDER BY a.id DESC LIMIT 100`,
		)
	).rows;
}

export async function characters() {
	return (
		await db().query(
			`SELECT c.id, c.name, c.class, c.level, c.tier, c.deleted_at, a.login
       FROM portal.v_character c JOIN portal.v_account a ON a.id = c.account_id
      ORDER BY c.id DESC LIMIT 100`,
		)
	).rows;
}

/** Ficha administrativa: de propósito não seleciona hash, PIN, token nem sessão. */
export async function accountDetail(id: string) {
	const result = await db().query(
		`SELECT a.id, a.slot, a.login, a.status, a.role, a.created_at, a.last_login_at
       FROM portal.v_account a WHERE a.id = $1`,
		[id],
	);
	return result.rows[0] ?? null;
}

export async function economy() {
	return (
		await db().query(
			`SELECT a.id, a.login, coalesce(w.coin, 0) AS coin,
            (SELECT count(*)::int FROM portal.v_account_ledger l WHERE l.account_id = a.id) AS ledger_rows
       FROM portal.v_account a LEFT JOIN portal.v_account_wallet w ON w.account_id = a.id
      ORDER BY coalesce(w.coin, 0) DESC LIMIT 100`,
		)
	).rows;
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
		const response = await fetch(url, {
			signal: AbortSignal.timeout(2_000),
			cache: "no-store",
		});
		if (!response.ok)
			return {
				measuredAt: null,
				source: url,
				data: null,
				error: `fonte respondeu ${response.status}`,
			};
		const text = await response.text();
		const data: Record<string, string> = {};
		for (const line of text.split("\n")) {
			if (!line || line.startsWith("#")) continue;
			const index = line.indexOf(" ");
			if (index > 0) data[line.slice(0, index)] = line.slice(index + 1);
		}
		return { measuredAt: new Date(), source: url, data, error: null };
	} catch {
		return {
			measuredAt: null,
			source: url,
			data: null,
			error: "fonte indisponível",
		};
	}
}

export async function dashboard() {
	const result = await db().query<{
		persons: number;
		accounts: number;
		characters: number;
		online: number;
		listings: number;
		open_disputes: number;
	}>(
		`SELECT (SELECT count(*)::int FROM portal.person) AS persons,
            s.accounts, s.characters, s.online,
            (SELECT count(*)::int FROM portal.market_listing WHERE status = 'ativo') AS listings,
            (SELECT count(*)::int FROM portal.market_dispute WHERE state IN ('aberta','em_analise')) AS open_disputes
       FROM portal.v_admin_stats s`,
	);
	return firstRow(result.rows);
}
