import { DomainError } from "@/dominio/erro";

/**
 * Cliente único do gateway do portal (`wyd-admin`, G2–G5).
 *
 * O BFF não tem mais pool: conta, CMS, painel, mercado e credencial falam com o gateway, que é o
 * dono do SQL. O corpo de erro do contrato é `{error: {code, trace_id}}`.
 */
function config() {
	const base = (process.env.WYD_ADMIN_URL ?? "http://127.0.0.1:3001").replace(
		/\$$/,
		"",
	);
	const token = process.env.WYD_ADMIN_TOKEN?.trim();
	if (!token)
		throw new DomainError(
			"gateway_indisponivel",
			"gateway sem token de serviço",
			503,
		);
	return { base, token };
}

export interface RespostaGateway {
	status: number;
	json: Record<string, unknown>;
}

/** Mensagem legível do erro de contrato, quando o gateway manda uma. */
function codigoDe(json: Record<string, unknown>): string | undefined {
	const erro = json.error as { code?: unknown } | undefined;
	return typeof erro?.code === "string" ? erro.code : undefined;
}

/** Chamada crua: devolve o status e o JSON, sem traduzir `4xx`. */
export async function chamar(
	method: "GET" | "POST" | "PUT" | "PATCH" | "DELETE",
	path: string,
	body?: Record<string, unknown>,
): Promise<RespostaGateway> {
	const { base, token } = config();
	let response: Response;
	try {
		response = await fetch(`${base}${path}`, {
			method,
			headers: {
				"content-type": "application/json",
				authorization: `Bearer ${token}`,
				"x-trace-id": `portal-${Date.now()}`,
			},
			body: body ? JSON.stringify(body) : undefined,
			signal: AbortSignal.timeout(5_000),
			cache: "no-store",
		});
	} catch {
		throw new DomainError(
			"gateway_indisponivel",
			"serviço do portal indisponível",
			503,
		);
	}
	const json = (await response.json().catch(() => ({}))) as Record<
		string,
		unknown
	>;
	if (response.status >= 500) {
		throw new DomainError(
			codigoDe(json) ?? "gateway_indisponivel",
			"serviço do portal indisponível",
			503,
		);
	}
	return { status: response.status, json };
}

/** Chamada que exige sucesso; devolve o corpo (`data` quando o envelope existe). */
export async function pedir<T = Record<string, unknown>>(
	method: "GET" | "POST" | "PUT" | "PATCH" | "DELETE",
	path: string,
	body?: Record<string, unknown>,
): Promise<T> {
	const { status, json } = await chamar(method, path, body);
	if (status >= 400) {
		throw new DomainError(
			codigoDe(json) ?? "gateway_recusou",
			"pedido recusado pelo gateway",
			status,
		);
	}
	const dados = json.data;
	return (
		dados !== null && typeof dados === "object" && !Array.isArray(dados)
			? dados
			: json
	) as T;
}

/** O mesmo, para leitura que devolve lista dentro de `data`. */
export async function pedirLista<T = Record<string, unknown>>(
	method: "GET" | "POST" | "PUT" | "PATCH" | "DELETE",
	path: string,
	body?: Record<string, unknown>,
): Promise<T[]> {
	const { status, json } = await chamar(method, path, body);
	if (status >= 400) {
		throw new DomainError(
			codigoDe(json) ?? "gateway_recusou",
			"pedido recusado pelo gateway",
			status,
		);
	}
	return (Array.isArray(json.data) ? json.data : []) as T[];
}
