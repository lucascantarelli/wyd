import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import {
	criarSessaoRemota,
	lerSessaoRemota,
	listarSessoesRemotas,
	revogarSessaoRemotaPorId,
	revogarTodasSessoesRemotas,
} from "@/adaptadores/saida/gateway/sessoes";

interface Chamada {
	url: string;
	metodo: string;
	corpo: Record<string, unknown> | null;
}

function respostas(sequencia: Array<{ status: number; corpo: unknown }>): {
	chamadas: Chamada[];
} {
	const chamadas: Chamada[] = [];
	let indice = 0;
	vi.stubGlobal("fetch", async (url: string, init: RequestInit = {}) => {
		chamadas.push({
			url: String(url),
			metodo: init.method ?? "GET",
			corpo:
				typeof init.body === "string"
					? (JSON.parse(init.body) as Record<string, unknown>)
					: null,
		});
		const resposta = sequencia[Math.min(indice++, sequencia.length - 1)] ?? {
			status: 500,
			corpo: {},
		};
		return new Response(JSON.stringify(resposta.corpo), {
			status: resposta.status,
			headers: { "content-type": "application/json" },
		});
	});
	return { chamadas };
}

beforeEach(() => {
	process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
});

afterEach(() => {
	vi.unstubAllGlobals();
	delete process.env.WYD_ADMIN_TOKEN;
});

const hash = "a".repeat(64);

describe("gateway de sessão do portal", () => {
	it("grava a sessão no gateway sem SQL local", async () => {
		const { chamadas } = respostas([{ status: 201, corpo: { id: 11 } }]);
		await criarSessaoRemota({
			personId: "7",
			tokenHash: hash,
			ip: null,
			userAgent: "navegador",
			expiresAt: new Date("2026-12-13T18:00:00.000Z"),
		});
		expect(chamadas).toHaveLength(1);
		expect(chamadas[0]?.metodo).toBe("POST");
		expect(chamadas[0]?.url).toContain("/portal-sessions");
		expect(chamadas[0]?.corpo).toEqual({
			person_id: 7,
			token_hash: hash,
			ip: null,
			user_agent: "navegador",
			expires_at: "2026-12-13T18:00:00.000Z",
		});
	});

	it("trata 404 como sessão ausente", async () => {
		respostas([{ status: 404, corpo: { error: { code: "ADM_NOT_FOUND" } } }]);
		await expect(lerSessaoRemota(hash)).resolves.toBeNull();
	});

	it("lê a sessão viva e usa o e-mail quando não há nome", async () => {
		const { chamadas } = respostas([
			{
				status: 200,
				corpo: {
					session: {
						id: 4,
						person_id: 7,
						email: "pessoa@example.test",
						role: "member",
						display_name: null,
						expires_at: "2026-12-13T18:00:00.000Z",
					},
				},
			},
		]);
		const sessao = await lerSessaoRemota(hash);
		expect(chamadas[0]?.metodo).toBe("GET");
		expect(sessao?.personId).toBe("7");
		expect(sessao?.displayName).toBe("pessoa@example.test");
		expect(sessao?.expiresAt.toISOString()).toBe("2026-12-13T18:00:00.000Z");
	});

	it("lista, revoga uma e revoga todas pelo gateway", async () => {
		const { chamadas } = respostas([
			{
				status: 200,
				corpo: {
					sessions: [
						{
							id: 3,
							created_at: "2026-12-13T10:00:00.000Z",
							last_seen_at: "2026-12-13T11:00:00.000Z",
							expires_at: "2026-12-13T18:00:00.000Z",
							user_agent: null,
						},
					],
				},
			},
			{ status: 200, corpo: { revoked: true } },
			{ status: 200, corpo: { revoked: 2 } },
		]);
		const sessoes = await listarSessoesRemotas("7");
		expect(sessoes).toHaveLength(1);
		expect(sessoes[0]?.id).toBe("3");
		await expect(revogarSessaoRemotaPorId("7", "3")).resolves.toBe(true);
		await expect(revogarTodasSessoesRemotas("7")).resolves.toBe(2);
		expect(
			chamadas.map((chamada) => chamada.url.split("/").slice(3).join("/")),
		).toEqual([
			"portal-persons/7/sessions",
			"portal-persons/7/sessions/3",
			"portal-persons/7/sessions",
		]);
		expect(
			chamadas.every(
				(chamada) => chamada.metodo === "GET" || chamada.metodo === "DELETE",
			),
		).toBe(true);
	});

	it("não revoga id fora do contrato", async () => {
		const { chamadas } = respostas([{ status: 200, corpo: { revoked: true } }]);
		await expect(revogarSessaoRemotaPorId("7", "1 or 1=1")).resolves.toBe(
			false,
		);
		expect(chamadas).toHaveLength(0);
	});

	it("traduz gateway fora do ar em 503", async () => {
		vi.stubGlobal("fetch", async () => {
			throw new Error("recusou");
		});
		await expect(lerSessaoRemota(hash)).rejects.toMatchObject({
			code: "gateway_indisponivel",
			status: 503,
		});
	});
});
