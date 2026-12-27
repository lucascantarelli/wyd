import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const m = vi.hoisted(() => ({ getSession: vi.fn() }));
vi.mock("@/auth/session", () => ({
	getSession: (...args: unknown[]) => m.getSession(...args),
}));

import type { NextResponse } from "next/server";

import {
	body,
	fail,
	int,
	isResponse,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import {
	clientIp,
	fail as failHttp,
	NO_STORE,
	ok,
	readJson,
	userAgent,
} from "@/adaptadores/entrada/http/http";
import {
	adminPost,
	adminPostServico,
	adminPut,
	deliverEscrow,
	escrowItem,
	returnEscrow,
} from "@/adaptadores/saida/admin/cliente";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";
import { chamar, pedir, pedirLista } from "@/adaptadores/saida/gateway/portal";
import {
	criarSessaoRemota,
	lerSessaoRemota,
	listarSessoesRemotas,
	revogarSessaoRemota,
	revogarSessaoRemotaPorId,
	revogarTodasSessoesRemotas,
} from "@/adaptadores/saida/gateway/sessoes";
import {
	configuracaoHttpPadrao,
	LIMITE_CABECALHO_PADRAO_BYTES,
	requisitarHttp,
} from "@/adaptadores/saida/http/cliente";
import { DomainError } from "@/dominio/erro";

import { type Upstream, rotas, subirUpstream } from "../comum/upstream";

let upstream: Upstream | null = null;

beforeEach(() => {
	process.env.WYD_ADMIN_URL = "http://127.0.0.1:1";
	process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
	vi.clearAllMocks();
});

afterEach(async () => {
	if (upstream) {
		await upstream.fechar();
		upstream = null;
	}
	delete process.env.WYD_ADMIN_URL;
	delete process.env.WYD_ADMIN_TOKEN;
	delete process.env.WYD_OPS_METRICS_URL;
	delete process.env.WYD_HTTP_PRAZO_CONEXAO_MS;
	delete process.env.WYD_HTTP_PRAZO_RECEBIMENTO_MS;
	delete process.env.WYD_HTTP_PRAZO_TOTAL_MS;
	delete process.env.WYD_HTTP_LIMITE_CORPO_BYTES;
	delete process.env.WYD_HTTP_LIMITE_CABECALHO_BYTES;
});

async function erroDe(promessa: Promise<unknown>): Promise<DomainError> {
	try {
		await promessa;
	} catch (erro) {
		expect(erro).toBeInstanceOf(DomainError);
		return erro as DomainError;
	}
	throw new Error("esperava DomainError");
}

describe("cliente HTTP tipificado", () => {
	it("usa o padrão para variáveis inválidas e aceita inteiros positivos", () => {
		process.env.WYD_HTTP_PRAZO_CONEXAO_MS = "150";
		process.env.WYD_HTTP_PRAZO_RECEBIMENTO_MS = "0";
		process.env.WYD_HTTP_PRAZO_TOTAL_MS = "abc";
		process.env.WYD_HTTP_LIMITE_CORPO_BYTES = "-5";
		process.env.WYD_HTTP_LIMITE_CABECALHO_BYTES = "2048";
		const config = configuracaoHttpPadrao();
		expect(config.prazoConexaoMs).toBe(150);
		expect(config.prazoRecebimentoMs).toBe(500);
		expect(config.prazoTotalMs).toBe(2_000);
		expect(config.limiteCorpoBytes).toBe(1024 * 1024);
		expect(config.limiteCabecalhoBytes).toBe(2048);
	});

	it("rejeita URL e protocolo inválidos com erro de conexão", async () => {
		const invalida = await requisitarHttp({ url: "não-é-url" }).catch(
			(erro: unknown) => erro,
		);
		expect(invalida).toMatchObject({
			tipo: "conexao",
			message: "Invalid URL",
		});
		const ftp = await requisitarHttp({
			url: "ftp://127.0.0.1/x",
		}).catch((erro: unknown) => erro);
		expect(ftp).toMatchObject({ tipo: "conexao" });
		expect((ftp as Error).message).toContain("protocolo HTTP não suportado");
		const padrao = configuracaoHttpPadrao();
		expect(padrao.limiteCabecalhoBytes).toBe(LIMITE_CABECALHO_PADRAO_BYTES);
	});
});

describe("gateway de leitura", () => {
	it("lê todas as rotas públicas pelo cliente HTTP", async () => {
		upstream = await subirUpstream(
			rotas({
				"GET /stats": {
					body: {
						data: {
							characters: 10,
							accounts: 5,
							online: 2,
							measured_at: "2026-12-13T12:00:00.000Z",
						},
					},
				},
				"GET /news": {
					body: {
						data: [
							{
								id: 1,
								slug: "nota",
								title: "Nota",
								summary: "Resumo",
								published_at: "2026-12-13T12:00:00.000Z",
								pinned: false,
							},
						],
					},
				},
				"GET /news/nota": {
					body: {
						data: {
							slug: "nota",
							title: "Nota",
							summary: "Resumo",
							body_md: "Texto",
							published_at: "2026-12-13T12:00:00.000Z",
						},
					},
				},
				"GET /ranking": {
					body: {
						data: [
							{
								id: 1,
								name: "Herói",
								class: 0,
								level: 10,
								exp: 20,
								guild_name: null,
							},
						],
					},
				},
				"GET /launcher": {
					body: {
						data: {
							version: "1.0.0",
							channel: "stable",
							manifest_url: "https://exemplo.test/m.json",
							manifest_sha256: "a".repeat(64),
							notes_md: "Notas",
							released_at: "2026-12-13T12:00:00.000Z",
						},
					},
				},
				"GET /guides": {
					body: {
						data: [
							{
								slug: "guia",
								category: "classe",
								title: "Guia",
								published_at: "2026-12-13T12:00:00.000Z",
							},
						],
					},
				},
				"GET /guides/guia": {
					body: {
						data: {
							slug: "guia",
							category: "classe",
							title: "Guia",
							body_md: "Texto",
							published_at: "2026-12-13T12:00:00.000Z",
						},
					},
				},
				"GET /items/5": {
					body: {
						data: {
							item_index: 5,
							name: "Espada",
							kind_slug: "arma",
							grade: 1,
							effect_names: null,
							effect_labels: null,
							req_level: 1,
							req_str: 2,
							req_int: 3,
							req_dex: 4,
							req_con: 5,
							stat_source: "seed",
						},
					},
				},
				"GET /maps": {
					body: {
						data: [
							{
								map_id: 1,
								name: "Armia",
								region_id: null,
								teleports: [],
							},
						],
					},
				},
				"GET /search": {
					body: {
						data: {
							items: [{ item_index: 5, name: "Espada" }],
							guides: [{ slug: "guia", title: "Guia" }],
							maps: [{ map_id: 1, name: "Armia" }],
						},
					},
				},
				"GET /characters/9/armory": {
					body: {
						data: {
							character: { character_id: "9" },
							equipment: [],
							skills: [],
						},
					},
				},
			}),
		);
		process.env.WYD_ADMIN_URL = `${upstream.url}/`;
		const leitura = new GatewayLeitura({ prazoTotalMs: 500 });
		expect((await leitura.homeStats()).characters).toBe(10);
		expect(await leitura.listNews(3)).toHaveLength(1);
		expect((await leitura.getNews("nota"))?.title).toBe("Nota");
		expect(await leitura.listRanking(50)).toHaveLength(1);
		expect((await leitura.getLauncher())?.version).toBe("1.0.0");
		expect(await leitura.listGuides()).toHaveLength(1);
		expect(await leitura.listGuides("classe")).toHaveLength(1);
		expect((await leitura.getGuide("guia"))?.slug).toBe("guia");
		expect((await leitura.getItem(5))?.name).toBe("Espada");
		expect(await leitura.listMaps()).toHaveLength(1);
		expect((await leitura.search("espada")).items).toHaveLength(1);
		expect(
			(await leitura.getCharacterArmory("9"))?.character.character_id,
		).toBe("9");
		expect(upstream.chamadas.every((c) => c.headers.authorization)).toBe(true);
	});

	it("degrada para vazio ou null quando o gateway falha ou falta token", async () => {
		upstream = await subirUpstream(rotas({}));
		process.env.WYD_ADMIN_URL = upstream.url;
		const leitura = new GatewayLeitura({ prazoTotalMs: 500 });
		expect(await leitura.homeStats()).toMatchObject({
			characters: 0,
			accounts: 0,
			online: 0,
		});
		expect(await leitura.listNews(1)).toEqual([]);
		expect(await leitura.getNews("x")).toBeNull();
		expect(await leitura.listRanking(1)).toEqual([]);
		expect(await leitura.getLauncher()).toBeNull();
		expect(await leitura.listGuides()).toEqual([]);
		expect(await leitura.getGuide("x")).toBeNull();
		expect(await leitura.getItem(1)).toBeNull();
		expect(await leitura.listMaps()).toEqual([]);
		expect(await leitura.search("x")).toEqual({
			items: [],
			guides: [],
			maps: [],
		});
		expect(await leitura.getCharacterArmory("1")).toBeNull();

		delete process.env.WYD_ADMIN_TOKEN;
		expect(await leitura.listNews(1)).toEqual([]);

		process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
		upstream.definir(() => ({ raw: "não-json", status: 200 }));
		expect(await leitura.listNews(1)).toEqual([]);
	});
});

describe("gateway do portal", () => {
	it("chama, exige sucesso e devolve data ou lista", async () => {
		upstream = await subirUpstream(
			rotas({
				"POST /portal-teste": { status: 201, body: { data: { id: 1 } } },
				"GET /portal-lista": { body: { data: [{ id: 1 }] } },
				"GET /portal-solto": { body: { id: 2 } },
				"GET /portal-array": { raw: "[1,2]", status: 200 },
				"GET /portal-json-ruim": { raw: "{", status: 200 },
				"GET /portal-erro": {
					status: 409,
					body: { error: { code: "CONFLITO" } },
				},
				"GET /portal-erro-sem-codigo": {
					status: 400,
					body: { error: {} },
				},
			}),
		);
		process.env.WYD_ADMIN_URL = upstream.url;
		const cru = await chamar("POST", "/portal-teste", { a: 1 });
		expect(cru.status).toBe(201);
		expect(cru.json).toEqual({ data: { id: 1 } });
		expect(await pedir("POST", "/portal-teste", { a: 1 })).toEqual({ id: 1 });
		expect(await pedirLista("GET", "/portal-lista")).toEqual([{ id: 1 }]);
		expect(await pedir("GET", "/portal-solto")).toEqual({ id: 2 });
		expect(await pedirLista("GET", "/portal-solto")).toEqual([]);
		expect(await chamar("GET", "/portal-array")).toEqual({
			status: 200,
			json: {},
		});
		expect(await chamar("GET", "/portal-json-ruim")).toEqual({
			status: 200,
			json: {},
		});
		const conflito = await erroDe(pedir("GET", "/portal-erro"));
		expect(conflito.code).toBe("CONFLITO");
		expect(conflito.status).toBe(409);
		const semCodigo = await erroDe(pedir("GET", "/portal-erro-sem-codigo"));
		expect(semCodigo.code).toBe("gateway_recusou");
		expect(semCodigo.status).toBe(400);
	});

	it("traduz 5xx, falta de token e falha de rede", async () => {
		upstream = await subirUpstream(
			rotas({
				"GET /portal-500": {
					status: 503,
					body: { error: { code: "SEM_BANCO" } },
				},
				"GET /portal-500-sem-codigo": { status: 500, body: {} },
			}),
		);
		process.env.WYD_ADMIN_URL = upstream.url;
		const comCodigo = await erroDe(chamar("GET", "/portal-500"));
		expect(comCodigo.code).toBe("SEM_BANCO");
		expect(comCodigo.status).toBe(503);
		const semCodigo = await erroDe(chamar("GET", "/portal-500-sem-codigo"));
		expect(semCodigo.code).toBe("gateway_indisponivel");

		delete process.env.WYD_ADMIN_TOKEN;
		expect((await erroDe(chamar("GET", "/portal-500"))).message).toBe(
			"gateway sem token de serviço",
		);
		process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
		await upstream.fechar();
		upstream = null;
		const rede = await erroDe(chamar("GET", "/portal-500"));
		expect(rede.code).toBe("gateway_indisponivel");
		expect(rede.status).toBe(503);
	});
});

describe("cliente do wyd-admin e sessões remotas", () => {
	it("envia POST/PUT/serviço e custódia com cabeçalhos do contrato", async () => {
		upstream = await subirUpstream(
			rotas({
				"POST /accounts": { status: 201, body: { id: 3, slot: 2 } },
				"PUT /channels/1/2": { body: { audit_id: 8 } },
				"POST /characters/9/escrow": { body: { escrow_id: 22 } },
				"POST /escrows/22/deliver": { body: { delivered: true } },
				"POST /escrows/22/return": { body: { returned: true } },
			}),
		);
		process.env.WYD_ADMIN_URL = `${upstream.url}/`;
		expect(
			await adminPost("/accounts", "1", "chave-123", { x: 1 }, "staff-5"),
		).toEqual({ id: 3, slot: 2 });
		expect(await adminPut("/channels/1/2", "1", "chave-123", { a: 1 })).toEqual(
			{
				audit_id: 8,
			},
		);
		expect(
			await adminPostServico("/accounts", "7", "chave-123", { login: "x" }),
		).toEqual({ id: 3, slot: 2 });
		expect(
			await escrowItem(
				"1",
				"9",
				{
					slot: 1,
					item_index: 2,
					qty: 1,
					refine: 0,
					ancient: false,
					gem_effect: 0,
					gem_value: 0,
					flags: 0,
				},
				"chave-123",
			),
		).toBe("22");
		await expect(
			deliverEscrow("1", "22", "9", "chave-123"),
		).resolves.toMatchObject({ delivered: true });
		await expect(returnEscrow("1", "22", "chave-123")).resolves.toMatchObject({
			returned: true,
		});
		const chamadas = upstream.chamadas;
		expect(chamadas[0]?.headers["idempotency-key"]).toBe("chave-123");
		expect(chamadas[0]?.headers["x-staff-person-id"]).toBe("staff-5");
		expect(chamadas[2]?.headers["x-person-id"]).toBe("7");
		expect(chamadas[1]?.method).toBe("PUT");
	});

	it("traduz erro do admin e custódia sem identificador", async () => {
		upstream = await subirUpstream(
			rotas({
				"POST /admin-topo": {
					status: 400,
					body: { code: "ADM_X", error: "ruim" },
				},
				"POST /admin-aninhado": {
					status: 409,
					body: { error: { code: "ADM_Y" } },
				},
				"POST /admin-500": { status: 500, body: { error: "quebrou" } },
				"POST /admin-500-vazio": { status: 500, body: {} },
				"POST /admin-json-ruim": { status: 400, raw: "{" },
				"POST /characters/9/escrow": { body: { sem_id: true } },
			}),
		);
		process.env.WYD_ADMIN_URL = upstream.url;
		const topo = await erroDe(adminPost("/admin-topo", "1", "k", {}));
		expect(topo.code).toBe("ADM_X");
		expect(topo.status).toBe(409);
		expect(topo.message).toBe("ruim");
		const aninhado = await erroDe(adminPost("/admin-aninhado", "1", "k", {}));
		expect(aninhado.code).toBe("ADM_Y");
		const cinco = await erroDe(adminPost("/admin-500", "1", "k", {}));
		expect(cinco.code).toBe("admin_recusou");
		expect(cinco.status).toBe(502);
		expect(cinco.message).toBe("quebrou");
		const vazio = await erroDe(adminPost("/admin-500-vazio", "1", "k", {}));
		expect(vazio.message).toBe("custódia recusada pelo wyd-admin");
		const jsonRuim = await erroDe(adminPost("/admin-json-ruim", "1", "k", {}));
		expect(jsonRuim.code).toBe("admin_recusou");
		const escrow = await erroDe(
			escrowItem(
				"1",
				"9",
				{
					slot: 1,
					item_index: 2,
					qty: 1,
					refine: 0,
					ancient: false,
					gem_effect: 0,
					gem_value: 0,
					flags: 0,
				},
				"k",
			),
		);
		expect(escrow.code).toBe("admin_resposta_invalida");

		delete process.env.WYD_ADMIN_URL;
		expect((await erroDe(adminPost("/x", "1", "k", {}))).message).toBe(
			"serviço de custódia não configurado",
		);
		process.env.WYD_ADMIN_URL = upstream.url;
		delete process.env.WYD_ADMIN_TOKEN;
		expect((await erroDe(adminPost("/x", "1", "k", {}))).message).toBe(
			"serviço de custódia sem token",
		);
		process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
		await upstream.fechar();
		upstream = null;
		const rede = await erroDe(adminPost("/x", "1", "k", {}));
		expect(rede.code).toBe("admin_indisponivel");
		expect(rede.status).toBe(503);
	});

	it("cobre sessões remotas e os estados de erro do gateway", async () => {
		upstream = await subirUpstream(
			rotas({
				"POST /portal-sessions": { status: 201, body: { id: 1 } },
				"GET /portal-sessions/hash": {
					body: {
						session: {
							person_id: 7,
							email: "p@example.test",
							role: "admin",
							display_name: " Nome ",
							expires_at: "2026-12-13T18:00:00.000Z",
						},
					},
				},
				"DELETE /portal-sessions/hash": { body: {} },
				"GET /portal-persons/7/sessions": { body: { sessions: [] } },
				"DELETE /portal-persons/7/sessions/3": { body: { revoked: false } },
				"DELETE /portal-persons/7/sessions": {
					body: { revoked: "dois" },
				},
			}),
		);
		process.env.WYD_ADMIN_URL = upstream.url;
		expect(await lerSessaoRemota("hash").then((s) => s?.displayName)).toBe(
			"Nome",
		);
		await criarSessaoRemota({
			personId: "7",
			tokenHash: "hash",
			ip: null,
			userAgent: "nav",
			expiresAt: new Date("2026-12-13T18:00:00.000Z"),
		});
		await revogarSessaoRemota("hash");
		expect(await listarSessoesRemotas("7")).toEqual([]);
		expect(await revogarSessaoRemotaPorId("7", "3")).toBe(false);
		expect(await revogarTodasSessoesRemotas("7")).toBe(0);

		upstream.definir(
			rotas({
				"POST /portal-sessions": { status: 200, body: {} },
				"GET /portal-sessions/hash": {
					status: 500,
					body: { error: { code: " " } },
				},
				"DELETE /portal-sessions/hash": { status: 200, body: {} },
				"GET /portal-persons/7/sessions": { status: 404, body: {} },
				"DELETE /portal-persons/7/sessions/3": { status: 404, body: {} },
			}),
		);
		await expect(
			criarSessaoRemota({
				personId: "7",
				tokenHash: "hash",
				ip: null,
				userAgent: "nav",
				expiresAt: new Date(),
			}),
		).rejects.toMatchObject({ code: "gateway_recusou" });
		expect((await erroDe(lerSessaoRemota("hash"))).code).toBe(
			"gateway_indisponivel",
		);
		expect(await listarSessoesRemotas("7")).toEqual([]);
		expect(await revogarSessaoRemotaPorId("7", "3")).toBe(false);

		upstream.definir(
			rotas({
				"GET /portal-sessions/hash": { status: 400, body: {} },
			}),
		);
		expect((await erroDe(lerSessaoRemota("hash"))).code).toBe(
			"gateway_recusou",
		);
		delete process.env.WYD_ADMIN_TOKEN;
		expect((await erroDe(lerSessaoRemota("hash"))).message).toBe(
			"serviço de sessão sem token",
		);
	});
});

describe("entrada HTTP e utilitários", () => {
	it("responde sessão, corpo, erro e mesma origem", async () => {
		m.getSession.mockResolvedValueOnce(null);
		const semSessao = await sessionOr401();
		expect(isResponse(semSessao)).toBe(true);
		expect((semSessao as NextResponse).status).toBe(401);
		m.getSession.mockResolvedValueOnce({
			personId: "7",
			email: "p@example.test",
			role: "member",
			displayName: "P",
			expiresAt: new Date(),
		});
		const sessao = await sessionOr401();
		expect(isResponse(sessao)).toBe(false);
		expect(isResponse({})).toBe(false);

		const requisicao = new Request("http://localhost:3000/api/x", {
			method: "POST",
			headers: {
				origin: "http://127.0.0.1:3000",
				"x-forwarded-for": " 1.2.3.4 , 5.6.7.8",
				"user-agent": "teste",
			},
			body: JSON.stringify({ a: 1 }),
		});
		expect(await body(requisicao)).toEqual({ a: 1 });
		const array = await body(
			new Request("http://localhost/x", {
				method: "POST",
				body: "[1]",
				headers: { "content-type": "application/json" },
			}),
		);
		expect(Array.isArray(array)).toBe(true);
		expect(array[0]).toBe(1);
		await expect(
			body(
				new Request("http://localhost/x", { method: "POST", body: "não-json" }),
			),
		).rejects.toMatchObject({ code: "json_invalido" });
		expect(
			await body(
				new Request("http://localhost/x", { method: "POST", body: "null" }),
			),
		).toEqual({});

		expect(sameOrigin(requisicao)).toBe(true);
		expect(
			sameOrigin(
				new Request("http://localhost:3000/x", {
					headers: { origin: "http://localhost:4000" },
				}),
			),
		).toBe(false);
		expect(
			sameOrigin(
				new Request("http://localhost:3000/x", {
					headers: { origin: "não-url" },
				}),
			),
		).toBe(false);
		expect(
			sameOrigin(
				new Request("http://[::1]:3000/x", {
					headers: { origin: "http://127.0.0.1:3000" },
				}),
			),
		).toBe(true);
		expect(sameOrigin(new Request("http://localhost/x"))).toBe(true);

		const erroDominio = fail(new DomainError("code", "mensagem", 422));
		expect(erroDominio.status).toBe(422);
		const spy = vi.spyOn(console, "error").mockImplementation(() => {});
		const interno = fail(new Error("boom"));
		expect(interno.status).toBe(500);
		expect(spy).toHaveBeenCalled();
		spy.mockRestore();
		const spy2 = vi.spyOn(console, "error").mockImplementation(() => {});
		expect(fail("texto").status).toBe(500);
		spy2.mockRestore();

		expect(int("42")).toBe(42);
		expect(int(1.5, 9)).toBe(9);
		expect(int("x")).toBeNaN();
		expect(str("ok")).toBe("ok");
		expect(str(1)).toBe("");

		const respostaOk = ok({ ok: true }, 201);
		expect(respostaOk.status).toBe(201);
		expect(respostaOk.headers.get("cache-control")).toBe("no-store");
		expect(NO_STORE["cache-control"]).toBe("no-store");
		expect(failHttp(400, "ruim", { code: "X" }).status).toBe(400);
		expect(
			await readJson(
				new Request("http://localhost/x", {
					method: "POST",
					body: JSON.stringify({ a: 1 }),
				}),
			),
		).toEqual({ a: 1 });
		expect(
			await readJson(
				new Request("http://localhost/x", { method: "POST", body: "x" }),
			),
		).toBeNull();
		expect(clientIp(requisicao)).toBe("1.2.3.4");
		expect(clientIp(new Request("http://localhost/x"))).toBeNull();
		expect(userAgent(requisicao)).toBe("teste");
		expect(userAgent(new Request("http://localhost/x"))).toBe("");
	});
});
