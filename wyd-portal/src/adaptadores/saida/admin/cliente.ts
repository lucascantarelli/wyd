import { DomainError } from "@/dominio/erro";

export interface AdminEscrow {
	id: string;
}

/** Código do erro: o C4 manda no topo (`{code, error}`) e o gateway, aninhado (`{error:{code}}`). */
function codigoDe(data: Record<string, unknown>): string | undefined {
	if (typeof data.code === "string") return data.code;
	const aninhado = data.error as { code?: unknown } | undefined;
	return typeof aninhado?.code === "string" ? aninhado.code : undefined;
}

function adminConfig() {
	const base = process.env.WYD_ADMIN_URL?.trim();
	if (!base)
		throw new DomainError(
			"admin_indisponivel",
			"serviço de custódia não configurado",
			503,
		);
	const token = process.env.WYD_ADMIN_TOKEN?.trim();
	if (!token)
		throw new DomainError(
			"admin_indisponivel",
			"serviço de custódia sem token",
			503,
		);
	return { base: base.replace(/\/$/, ""), token };
}

/**
 * O portal não escreve estado de jogo: custódia, entrega e devolução passam pelo `wyd-admin`
 * (C4 §4.9–§4.13). A chave de idempotência é repassada sem tradução.
 */
async function adminRequest(
	method: "POST" | "PUT",
	path: string,
	actorAccountId: string,
	idempotencyKey: string,
	body: Record<string, unknown> = {},
	staffPersonId?: string,
): Promise<Record<string, unknown>> {
	const { base, token } = adminConfig();
	let response: Response;
	try {
		response = await fetch(`${base}${path}`, {
			method,
			headers: {
				"content-type": "application/json",
				"idempotency-key": idempotencyKey,
				"x-trace-id": idempotencyKey,
				"x-actor-account-id": actorAccountId,
				...(staffPersonId ? { "x-staff-person-id": staffPersonId } : {}),
				authorization: `Bearer ${token}`,
			},
			body: JSON.stringify(body),
			signal: AbortSignal.timeout(5_000),
		});
	} catch {
		throw new DomainError(
			"admin_indisponivel",
			"serviço de custódia indisponível",
			503,
		);
	}
	const data = (await response.json().catch(() => ({}))) as Record<
		string,
		unknown
	>;
	if (!response.ok) {
		throw new DomainError(
			codigoDe(data) ?? "admin_recusou",
			typeof data.error === "string"
				? data.error
				: "custódia recusada pelo wyd-admin",
			response.status >= 500 ? 502 : 409,
		);
	}
	return data;
}

/**
 * Chamada de serviço do portal, sem conta de jogo: o admin confia no token e em `X-Person-Id`
 * (só o BFF detém o token). Usada no provisionamento da conta (`RF-POR-004`).
 */
export async function adminPostServico(
	path: string,
	personId: string,
	idempotencyKey: string,
	body: Record<string, unknown> = {},
): Promise<Record<string, unknown>> {
	const { base, token } = adminConfig();
	let response: Response;
	try {
		response = await fetch(`${base}${path}`, {
			method: "POST",
			headers: {
				"content-type": "application/json",
				"idempotency-key": idempotencyKey,
				"x-trace-id": idempotencyKey,
				"x-person-id": personId,
				authorization: `Bearer ${token}`,
			},
			body: JSON.stringify(body),
			signal: AbortSignal.timeout(5_000),
		});
	} catch {
		throw new DomainError(
			"admin_indisponivel",
			"serviço de provisionamento indisponível",
			503,
		);
	}
	const data = (await response.json().catch(() => ({}))) as Record<
		string,
		unknown
	>;
	if (!response.ok) {
		throw new DomainError(
			codigoDe(data) ?? "admin_recusou",
			typeof data.error === "string"
				? data.error
				: "provisionamento recusado pelo wyd-admin",
			response.status >= 500 ? 502 : 409,
		);
	}
	return data;
}

export async function adminPost(
	path: string,
	actorAccountId: string,
	idempotencyKey: string,
	body: Record<string, unknown> = {},
	staffPersonId?: string,
): Promise<Record<string, unknown>> {
	return adminRequest(
		"POST",
		path,
		actorAccountId,
		idempotencyKey,
		body,
		staffPersonId,
	);
}

export async function adminPut(
	path: string,
	actorAccountId: string,
	idempotencyKey: string,
	body: Record<string, unknown> = {},
	staffPersonId?: string,
): Promise<Record<string, unknown>> {
	return adminRequest(
		"PUT",
		path,
		actorAccountId,
		idempotencyKey,
		body,
		staffPersonId,
	);
}

export async function escrowItem(
	actorAccountId: string,
	characterId: string,
	item: {
		slot: number;
		item_index: number;
		qty: number;
		refine: number;
		ancient: boolean;
		gem_effect: number;
		gem_value: number;
		flags: number;
	},
	idempotencyKey: string,
): Promise<string> {
	const data = await adminPost(
		`/characters/${characterId}/escrow`,
		actorAccountId,
		idempotencyKey,
		item,
	);
	const id = data.id ?? data.escrow_id;
	if (typeof id !== "string" && typeof id !== "number") {
		throw new DomainError(
			"admin_resposta_invalida",
			"custódia sem identificador",
			502,
		);
	}
	return String(id);
}

export async function deliverEscrow(
	actorAccountId: string,
	escrowId: string,
	characterId: string,
	idempotencyKey: string,
) {
	return adminPost(
		`/escrows/${escrowId}/deliver`,
		actorAccountId,
		idempotencyKey,
		{
			character_id: characterId,
		},
	);
}

export async function returnEscrow(
	actorAccountId: string,
	escrowId: string,
	idempotencyKey: string,
) {
	return adminPost(
		`/escrows/${escrowId}/return`,
		actorAccountId,
		idempotencyKey,
		{},
	);
}
