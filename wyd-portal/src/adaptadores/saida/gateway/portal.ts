import {
	type ConfiguracaoHttp,
	requisitarHttp,
} from "@/adaptadores/saida/http/cliente";
import { DomainError } from "@/dominio/erro";

/**
 * Cliente único do gateway do portal (`wyd-admin`, G2–G5).
 *
 * O BFF não tem mais pool: conta, CMS, painel, mercado e credencial falam com o gateway, que é o
 * dono do SQL. O corpo de erro do contrato é `{error: {code, trace_id}}`.
 */
function config() {
	const base = (process.env.WYD_ADMIN_URL ?? "http://127.0.0.1:3001").replace(
		/\/$/,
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

function exigirSucesso(status: number, json: Record<string, unknown>): void {
	if (status >= 400) {
		throw new DomainError(
			codigoDe(json) ?? "gateway_recusou",
			"pedido recusado pelo gateway",
			status,
		);
	}
}

/** Chamada crua: devolve o status e o JSON, sem traduzir `4xx`. */
export async function chamar(
	method: "GET" | "POST" | "PUT" | "PATCH" | "DELETE",
	path: string,
	body?: Record<string, unknown>,
	configuracao?: Partial<ConfiguracaoHttp>,
): Promise<RespostaGateway> {
	const { base, token } = config();
	let resposta: { status: number; corpo: string };
	try {
		resposta = await requisitarHttp(
			{
				url: `${base}${path}`,
				method,
				headers: {
					"content-type": "application/json",
					authorization: `Bearer ${token}`,
					"x-trace-id": `portal-${Date.now()}`,
				},
				body: body ? JSON.stringify(body) : undefined,
			},
			configuracao,
		);
	} catch (erro) {
		throw new DomainError(
			"gateway_indisponivel",
			"serviço do portal indisponível",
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
		throw new DomainError(
			codigoDe(json) ?? "gateway_indisponivel",
			"serviço do portal indisponível",
			503,
		);
	}
	return { status: resposta.status, json };
}

/** Chamada que exige sucesso; devolve o corpo (`data` quando o envelope existe). */
export async function pedir<T = Record<string, unknown>>(
	method: "GET" | "POST" | "PUT" | "PATCH" | "DELETE",
	path: string,
	body?: Record<string, unknown>,
	configuracao?: Partial<ConfiguracaoHttp>,
): Promise<T> {
	const { status, json } = await chamar(method, path, body, configuracao);
	exigirSucesso(status, json);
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
	configuracao?: Partial<ConfiguracaoHttp>,
): Promise<T[]> {
	const { status, json } = await chamar(method, path, body, configuracao);
	exigirSucesso(status, json);
	return (Array.isArray(json.data) ? json.data : []) as T[];
}
