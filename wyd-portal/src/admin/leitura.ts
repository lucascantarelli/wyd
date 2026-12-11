import { randomUUID } from "node:crypto";

import { DomainError } from "@/bff/dominio/erros";

/**
 * Cliente das rotas de leitura do gateway (`G1`).
 *
 * O BFF não abre pool para `content` nem para as views de `portal`: estas leituras chegam por
 * `GET /leitura/…` no `wyd-admin`, com o mesmo token de serviço e o mesmo `X-Trace-Id` das ações.
 * Contrato em `planejamento-0.1.0/wyd-portal/docs/proposta-gateway-central.md`.
 */

/** Prazo de cada chamada de leitura; acima disso a página degrada com erro tipado. */
const PRAZO_MS = 5_000;

function gateway() {
	const base = process.env.WYD_ADMIN_URL?.trim();
	if (!base)
		throw new DomainError(
			"gateway_indisponivel",
			"gateway de leitura não configurado",
			503,
		);
	return {
		base: base.replace(/\/$/, ""),
		token: process.env.WYD_ADMIN_TOKEN?.trim(),
	};
}

async function pedir(path: string): Promise<Response> {
	const { base, token } = gateway();
	try {
		return await fetch(`${base}/leitura${path}`, {
			headers: {
				accept: "application/json",
				"x-trace-id": randomUUID(),
				...(token ? { authorization: `Bearer ${token}` } : {}),
			},
			cache: "no-store",
			signal: AbortSignal.timeout(PRAZO_MS),
		});
	} catch {
		throw new DomainError(
			"gateway_indisponivel",
			"gateway de leitura indisponível",
			503,
		);
	}
}

/** Lê um recurso do gateway; `404` vira `null`, qualquer outra falha é erro tipado. */
export async function leituraOpcional<T>(path: string): Promise<T | null> {
	const response = await pedir(path);
	if (response.status === 404) return null;
	if (!response.ok)
		throw new DomainError(
			"gateway_recusou",
			`gateway recusou a leitura (${response.status})`,
			response.status >= 500 ? 502 : 409,
		);
	const body = (await response.json().catch(() => null)) as {
		data?: T;
	} | null;
	if (!body || body.data === undefined)
		throw new DomainError(
			"gateway_resposta_invalida",
			"gateway respondeu sem dados",
			502,
		);
	return body.data;
}

/** Lê um recurso que sempre existe; falha de qualquer tipo é erro tipado. */
export async function leitura<T>(path: string): Promise<T> {
	const response = await pedir(path);
	if (!response.ok)
		throw new DomainError(
			"gateway_recusou",
			`gateway recusou a leitura (${response.status})`,
			response.status >= 500 ? 502 : 409,
		);
	const body = (await response.json().catch(() => null)) as {
		data?: T;
	} | null;
	if (!body || body.data === undefined)
		throw new DomainError(
			"gateway_resposta_invalida",
			"gateway respondeu sem dados",
			502,
		);
	return body.data;
}

/** Data do gateway (RFC 3339 em texto) no tipo que a tela formata. */
export function data(iso: string): Date {
	const valor = new Date(iso);
	if (Number.isNaN(valor.getTime()))
		throw new DomainError(
			"gateway_resposta_invalida",
			"data inválida na resposta do gateway",
			502,
		);
	return valor;
}

/** Consulta com parâmetros já codificados. */
export function comParametros(
	path: string,
	params: Record<string, string | number | undefined>,
): string {
	const query = new URLSearchParams();
	for (const [chave, valor] of Object.entries(params)) {
		if (valor === undefined || valor === "") continue;
		query.set(chave, String(valor));
	}
	const texto = query.toString();
	return texto ? `${path}?${texto}` : path;
}
