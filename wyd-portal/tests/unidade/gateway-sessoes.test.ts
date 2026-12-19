import { createServer, type Server } from "node:http";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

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

let servidores: Server[] = [];

function fechar(servidor: Server): Promise<void> {
	servidor.closeAllConnections?.();
	return new Promise((resolve) => servidor.close(() => resolve()));
}

async function subirServidor(
	sequencia: Array<{ status: number; corpo: unknown }>,
): Promise<{ url: string; chamadas: Chamada[]; fechar: () => Promise<void> }> {
	const chamadas: Chamada[] = [];
	let indice = 0;
	const servidor = createServer((req, res) => {
		req.setEncoding("utf8");
		let corpo = "";
		req.on("data", (parte) => {
			corpo += parte;
		});
		req.on("end", () => {
			chamadas.push({
				url: req.url ?? "",
				metodo: req.method ?? "GET",
				corpo:
					corpo.length > 0
						? (JSON.parse(corpo) as Record<string, unknown>)
						: null,
			});
			const resposta = sequencia[Math.min(indice++, sequencia.length - 1)] ?? {
				status: 500,
				corpo: {},
			};
			res.writeHead(resposta.status, {
				"content-type": "application/json",
			});
			res.end(JSON.stringify(resposta.corpo));
		});
	});
	servidores.push(servidor);
	await new Promise<void>((resolve, reject) => {
		servidor.once("error", reject);
		servidor.listen(0, "127.0.0.1", () => resolve());
	});
	const endereco = servidor.address();
	if (!endereco || typeof endereco === "string") {
		throw new Error("servidor sem porta");
	}
	return {
		url: `http://127.0.0.1:${endereco.port}`,
		chamadas,
		fechar: () => fechar(servidor),
	};
}

beforeEach(() => {
	process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
});

afterEach(async () => {
	await Promise.all(servidores.map(fechar));
	servidores = [];
	delete process.env.WYD_ADMIN_TOKEN;
	delete process.env.WYD_ADMIN_URL;
});

const hash = "a".repeat(64);

describe("gateway de sessão do portal", () => {
	it("grava a sessão no gateway sem SQL local", async () => {
		const servidor = await subirServidor([{ status: 201, corpo: { id: 11 } }]);
		process.env.WYD_ADMIN_URL = servidor.url;
		await criarSessaoRemota({
			personId: "7",
			tokenHash: hash,
			ip: null,
			userAgent: "navegador",
			expiresAt: new Date("2026-12-13T18:00:00.000Z"),
		});
		expect(servidor.chamadas).toHaveLength(1);
		expect(servidor.chamadas[0]?.metodo).toBe("POST");
		expect(servidor.chamadas[0]?.url).toContain("/portal-sessions");
		expect(servidor.chamadas[0]?.corpo).toEqual({
			person_id: 7,
			token_hash: hash,
			ip: null,
			user_agent: "navegador",
			expires_at: "2026-12-13T18:00:00.000Z",
		});
	});

	it("trata 404 como sessão ausente", async () => {
		const servidor = await subirServidor([
			{ status: 404, corpo: { error: { code: "ADM_NOT_FOUND" } } },
		]);
		process.env.WYD_ADMIN_URL = servidor.url;
		await expect(lerSessaoRemota(hash)).resolves.toBeNull();
	});

	it("lê a sessão viva e usa o e-mail quando não há nome", async () => {
		const servidor = await subirServidor([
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
		process.env.WYD_ADMIN_URL = servidor.url;
		const sessao = await lerSessaoRemota(hash);
		expect(servidor.chamadas[0]?.metodo).toBe("GET");
		expect(sessao?.personId).toBe("7");
		expect(sessao?.displayName).toBe("pessoa@example.test");
		expect(sessao?.expiresAt.toISOString()).toBe("2026-12-13T18:00:00.000Z");
	});

	it("lista, revoga uma e revoga todas pelo gateway", async () => {
		const servidor = await subirServidor([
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
		process.env.WYD_ADMIN_URL = servidor.url;
		const sessoes = await listarSessoesRemotas("7");
		expect(sessoes).toHaveLength(1);
		expect(sessoes[0]?.id).toBe("3");
		await expect(revogarSessaoRemotaPorId("7", "3")).resolves.toBe(true);
		await expect(revogarTodasSessoesRemotas("7")).resolves.toBe(2);
		expect(servidor.chamadas.map((chamada) => chamada.url)).toEqual([
			"/portal-persons/7/sessions",
			"/portal-persons/7/sessions/3",
			"/portal-persons/7/sessions",
		]);
		expect(
			servidor.chamadas.every(
				(chamada) => chamada.metodo === "GET" || chamada.metodo === "DELETE",
			),
		).toBe(true);
	});

	it("não revoga id fora do contrato", async () => {
		const servidor = await subirServidor([
			{ status: 200, corpo: { revoked: true } },
		]);
		process.env.WYD_ADMIN_URL = servidor.url;
		await expect(revogarSessaoRemotaPorId("7", "1 or 1=1")).resolves.toBe(
			false,
		);
		expect(servidor.chamadas).toHaveLength(0);
	});

	it("traduz gateway fora do ar em 503", async () => {
		const servidor = await subirServidor([]);
		const url = servidor.url;
		await servidor.fechar();
		process.env.WYD_ADMIN_URL = url;
		await expect(lerSessaoRemota(hash)).rejects.toMatchObject({
			code: "gateway_indisponivel",
			status: 503,
		});
	});

	it("normaliza error.code ausente, não-string ou vazio para gateway_indisponivel", async () => {
		const servidor = await subirServidor([
			{ status: 500, corpo: { error: {} } },
			{ status: 500, corpo: { error: { code: 42 } } },
			{ status: 500, corpo: { error: { code: "" } } },
		]);
		process.env.WYD_ADMIN_URL = servidor.url;
		for (let caso = 0; caso < 3; caso += 1) {
			await expect(lerSessaoRemota(hash)).rejects.toMatchObject({
				code: "gateway_indisponivel",
				status: 503,
			});
		}
		expect(servidor.chamadas).toHaveLength(3);
	});
});
