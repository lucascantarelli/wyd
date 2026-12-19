import {
	type RespostaHttp,
	requisitarHttp,
} from "@/adaptadores/saida/http/cliente";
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

function jsonDe(corpo: string): Record<string, unknown> {
	try {
		const dados = JSON.parse(corpo);
		return dados && typeof dados === "object" && !Array.isArray(dados)
			? (dados as Record<string, unknown>)
			: {};
	} catch {
		return {};
	}
}

async function chamarAdmin(
	url: string,
	method: "POST" | "PUT",
	headers: Record<string, string>,
	body: Record<string, unknown>,
	mensagem: string,
): Promise<RespostaHttp> {
	try {
		return await requisitarHttp({
			url,
			method,
			headers,
			body: JSON.stringify(body),
		});
	} catch (erro) {
		throw new DomainError("admin_indisponivel", mensagem, 503, erro);
	}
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
	const response = await chamarAdmin(
		`${base}${path}`,
		method,
		{
			"content-type": "application/json",
			"idempotency-key": idempotencyKey,
			"x-trace-id": idempotencyKey,
			"x-actor-account-id": actorAccountId,
			...(staffPersonId ? { "x-staff-person-id": staffPersonId } : {}),
			authorization: `Bearer ${token}`,
		},
		body,
		"serviço de custódia indisponível",
	);
	const data = jsonDe(response.corpo);
	if (response.status < 200 || response.status >= 300) {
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
	const response = await chamarAdmin(
		`${base}${path}`,
		"POST",
		{
			"content-type": "application/json",
			"idempotency-key": idempotencyKey,
			"x-trace-id": idempotencyKey,
			"x-person-id": personId,
			authorization: `Bearer ${token}`,
		},
		body,
		"serviço de provisionamento indisponível",
	);
	const data = jsonDe(response.corpo);
	if (response.status < 200 || response.status >= 300) {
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
