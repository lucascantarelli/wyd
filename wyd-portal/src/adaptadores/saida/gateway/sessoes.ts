import { requisitarHttp } from "@/adaptadores/saida/http/cliente";
import { DomainError } from "@/dominio/erro";

/** Sessão revogável como o gateway (`wyd-admin`) a devolve. */
export interface SessaoRemota {
	personId: string;
	email: string;
	role: "member" | "moderator" | "admin";
	displayName: string;
	expiresAt: Date;
}

/** Item da lista de sessões vivas. */
export interface SessaoListada {
	id: string;
	created_at: Date;
	last_seen_at: Date;
	expires_at: Date;
	user_agent: string | null;
}

function config() {
	const token = process.env.WYD_ADMIN_TOKEN?.trim();
	if (!token)
		throw new DomainError(
			"gateway_indisponivel",
			"serviço de sessão sem token",
			503,
		);
	return {
		base: (process.env.WYD_ADMIN_URL ?? "http://127.0.0.1:3001").replace(
			/\/$/,
			"",
		),
		token,
	};
}

/**
 * Chamada do gateway de sessão. O gateway é o dono de `portal.person_session` (`G3`): o portal
 * manda o hash do `jti` e não abre transação.
 */
async function pedir(
	method: "GET" | "POST" | "DELETE",
	path: string,
	body?: Record<string, unknown>,
): Promise<{ status: number; json: Record<string, unknown> }> {
	const { base, token } = config();
	let resposta: { status: number; corpo: string };
	try {
		resposta = await requisitarHttp({
			url: `${base}${path}`,
			method,
			headers: {
				"content-type": "application/json",
				authorization: `Bearer ${token}`,
				"x-trace-id": `portal-sessao-${Date.now()}`,
			},
			body: body ? JSON.stringify(body) : undefined,
		});
	} catch (erro) {
		throw new DomainError(
			"gateway_indisponivel",
			"serviço de sessão indisponível",
			503,
			erro,
		);
	}
	let json: Record<string, unknown> = {};
	try {
		const dados = JSON.parse(resposta.corpo);
		if (dados && typeof dados === "object" && !Array.isArray(dados)) {
			json = dados as Record<string, unknown>;
		}
	} catch {
		json = {};
	}
	if (resposta.status >= 500) {
		const erro = json.error as { code?: unknown } | undefined;
		const codigo =
			typeof erro?.code === "string" && erro.code.trim().length > 0
				? erro.code.trim()
				: "gateway_indisponivel";
		throw new DomainError(codigo, "serviço de sessão indisponível", 503);
	}
	return { status: resposta.status, json };
}

/** Grava a sessão do login no gateway. */
export async function criarSessaoRemota(input: {
	personId: string;
	tokenHash: string;
	ip: string | null;
	userAgent: string;
	expiresAt: Date;
}): Promise<void> {
	const { status } = await pedir("POST", "/portal-sessions", {
		person_id: Number(input.personId),
		token_hash: input.tokenHash,
		ip: input.ip,
		user_agent: input.userAgent.slice(0, 512),
		expires_at: input.expiresAt.toISOString(),
	});
	if (status !== 201) {
		throw new DomainError(
			"gateway_recusou",
			"não foi possível abrir a sessão",
			503,
		);
	}
}

/** Sessão viva pelo hash do token; `null` quando ausente, revogada ou vencida. */
export async function lerSessaoRemota(
	tokenHash: string,
): Promise<SessaoRemota | null> {
	const { status, json } = await pedir("GET", `/portal-sessions/${tokenHash}`);
	if (status === 404) return null;
	if (status !== 200) {
		throw new DomainError(
			"gateway_recusou",
			"não foi possível ler a sessão",
			503,
		);
	}
	const sessao = (json.session ?? json) as Record<string, unknown>;
	return {
		personId: String(sessao.person_id),
		email: String(sessao.email),
		role: sessao.role as SessaoRemota["role"],
		displayName:
			typeof sessao.display_name === "string" &&
			sessao.display_name.trim().length > 0
				? sessao.display_name.trim()
				: String(sessao.email),
		expiresAt: new Date(String(sessao.expires_at)),
	};
}

/** Revoga a sessão do cookie atual. */
export async function revogarSessaoRemota(tokenHash: string): Promise<void> {
	await pedir("DELETE", `/portal-sessions/${tokenHash}`);
}

/** Sessões vivas da pessoa, da mais recente para a mais antiga. */
export async function listarSessoesRemotas(
	personId: string,
): Promise<SessaoListada[]> {
	const { status, json } = await pedir(
		"GET",
		`/portal-persons/${personId}/sessions`,
	);
	if (status !== 200) return [];
	const itens = Array.isArray(json.sessions) ? json.sessions : [];
	return itens.map((item) => {
		const row = item as Record<string, unknown>;
		return {
			id: String(row.id),
			created_at: new Date(String(row.created_at)),
			last_seen_at: new Date(String(row.last_seen_at)),
			expires_at: new Date(String(row.expires_at)),
			user_agent: typeof row.user_agent === "string" ? row.user_agent : null,
		};
	});
}

/** Revoga uma sessão da pessoa; `false` quando ela não existe. */
export async function revogarSessaoRemotaPorId(
	personId: string,
	sessionId: string,
): Promise<boolean> {
	if (!/^\d+$/.test(sessionId)) return false;
	const { status, json } = await pedir(
		"DELETE",
		`/portal-persons/${personId}/sessions/${sessionId}`,
	);
	return status === 200 && json.revoked === true;
}

/** Revoga todas as sessões vivas da pessoa. */
export async function revogarTodasSessoesRemotas(
	personId: string,
): Promise<number> {
	const { status, json } = await pedir(
		"DELETE",
		`/portal-persons/${personId}/sessions`,
	);
	return status === 200 && typeof json.revoked === "number" ? json.revoked : 0;
}
