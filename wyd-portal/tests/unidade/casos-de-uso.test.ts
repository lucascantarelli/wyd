import { afterEach, beforeEach, describe, expect, it } from "vitest";

import type { Leitura } from "@/aplicacao/porta/leitura";
import {
	accountDetail,
	accounts,
	channels,
	configRevisions,
	characters,
	dashboard,
	economy,
	externalMetrics,
	logs,
	updateChannel,
} from "@/aplicacao/caso_de_uso/admin";
import { listarMapas } from "@/aplicacao/caso_de_uso/atlas";
import { buscar } from "@/aplicacao/caso_de_uso/busca";
import {
	listAllGuides,
	listAllNews,
	listReleases,
	publishRelease,
	setGuideStatus,
	setNewsStatus,
} from "@/aplicacao/caso_de_uso/cms";
import {
	acceptConsent,
	accountForPerson,
	createGameAccount,
	listConsents,
	listGameAccounts,
	listSessions,
	revokeAllSessions,
	revokeSession,
} from "@/aplicacao/caso_de_uso/conta";
import { ultimaVersao } from "@/aplicacao/caso_de_uso/download";
import { listarGuias, obterGuia } from "@/aplicacao/caso_de_uso/guias";
import { homeStats } from "@/aplicacao/caso_de_uso/home";
import { obterItem } from "@/aplicacao/caso_de_uso/item";
import {
	bid,
	closeAuction,
	closeExpired,
	createListing,
	buy,
	decideDispute,
	disputes,
	hideReview,
	getListing,
	ledger,
	listMarket,
	markNotificationsRead,
	myListings,
	notifications,
	openDispute,
	reputation,
	review,
	staffAudit,
	wallet,
} from "@/aplicacao/caso_de_uso/mercado";
import { listarNoticias, obterNoticia } from "@/aplicacao/caso_de_uso/noticias";
import { obterArmario } from "@/aplicacao/caso_de_uso/personagem";
import { listarRanking } from "@/aplicacao/caso_de_uso/rankings";
import { DomainError } from "@/dominio/erro";

import {
	type Resposta,
	type Upstream,
	rotas,
	subirUpstream,
} from "../comum/upstream";

let upstream: Upstream | null = null;

beforeEach(() => {
	process.env.WYD_ADMIN_URL = "http://127.0.0.1:1";
	process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
});

afterEach(async () => {
	if (upstream) {
		await upstream.fechar();
		upstream = null;
	}
	delete process.env.WYD_ADMIN_URL;
	delete process.env.WYD_ADMIN_TOKEN;
	delete process.env.WYD_OPS_METRICS_URL;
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

function leituraFake(over: Partial<Leitura> = {}): Leitura {
	return {
		homeStats: async () => ({
			characters: 1,
			accounts: 2,
			online: 3,
			measured_at: "2026-12-13T12:00:00.000Z",
		}),
		listNews: async () => [
			{
				id: 1,
				slug: "nota",
				title: "Nota",
				summary: "Resumo",
				published_at: "2026-12-13T12:00:00.000Z",
				pinned: false,
			},
		],
		getNews: async () => ({
			slug: "nota",
			title: "Nota",
			summary: "Resumo",
			body_md: "Texto",
			published_at: "2026-12-13T12:00:00.000Z",
		}),
		listRanking: async () => [
			{
				id: 1,
				name: "Herói",
				class: 0,
				level: 10,
				exp: 20,
				guild_name: null,
			},
		],
		getLauncher: async () => ({
			version: "1.0.0",
			channel: "stable",
			manifest_url: "https://exemplo.test/m.json",
			manifest_sha256: "a".repeat(64),
			notes_md: "Notas",
			released_at: "2026-12-13T12:00:00.000Z",
		}),
		listGuides: async () => [
			{
				slug: "guia",
				category: "classe",
				title: "Guia",
				published_at: "2026-12-13T12:00:00.000Z",
			},
		],
		getGuide: async () => ({
			slug: "guia",
			category: "classe",
			title: "Guia",
			body_md: "Texto",
			published_at: "2026-12-13T12:00:00.000Z",
		}),
		getItem: async () => ({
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
		}),
		listMaps: async () => [
			{ map_id: 1, name: "Armia", region_id: null, teleports: [] },
		],
		search: async () => ({
			items: [{ item_index: 5, name: "Espada" }],
			guides: [{ slug: "guia", title: "Guia" }],
			maps: [{ map_id: 1, name: "Armia" }],
		}),
		getCharacterArmory: async () => ({
			character: { character_id: "9" },
			equipment: [],
			skills: [],
		}),
		...over,
	};
}

async function usar(mapa: Record<string, Resposta>) {
	upstream ??= await subirUpstream(rotas(mapa));
	upstream.definir(rotas(mapa));
	upstream.limpar();
	process.env.WYD_ADMIN_URL = upstream.url;
	process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
}

describe("casos de uso de leitura", () => {
	it("transforma datas e encaminha a porta de leitura", async () => {
		const l = leituraFake();
		const home = await homeStats(l);
		expect(home.measuredAt).toBeInstanceOf(Date);
		expect(home.characters).toBe(1);
		expect(await listarMapas(l)).toHaveLength(1);
		expect((await buscar(l, "espada")).items).toHaveLength(1);
		expect((await ultimaVersao(l))?.released_at).toBeInstanceOf(Date);
		expect(
			await ultimaVersao(leituraFake({ getLauncher: async () => null })),
		).toBeNull();
		const guias = await listarGuias(l);
		expect(guias[0]?.published_at).toBeInstanceOf(Date);
		expect((await obterGuia(l, "guia"))?.published_at).toBeInstanceOf(Date);
		expect(
			await obterGuia(leituraFake({ getGuide: async () => null }), "x"),
		).toBeNull();
		expect(await obterItem(l, 5)).not.toBeNull();
		expect(await obterItem(l, -1)).toBeNull();
		expect(await obterItem(l, 32768)).toBeNull();
		expect(await obterItem(l, 1.5)).toBeNull();
		expect(
			await obterItem(leituraFake({ getItem: async () => null }), 5),
		).toBeNull();
		const noticias = await listarNoticias(l, 10);
		expect(noticias[0]?.published_at).toBeInstanceOf(Date);
		expect((await obterNoticia(l, "nota"))?.published_at).toBeInstanceOf(Date);
		expect(
			await obterNoticia(leituraFake({ getNews: async () => null }), "x"),
		).toBeNull();
		expect(await obterArmario(l, "abc")).toBeNull();
		expect(
			await obterArmario(
				leituraFake({ getCharacterArmory: async () => null }),
				"9",
			),
		).toBeNull();
		expect((await obterArmario(l, "9"))?.character.character_id).toBe("9");
		expect(await listarRanking(l, 50)).toHaveLength(1);
	});
});

describe("casos de uso administrativos", () => {
	it("lê canais, logs, revisões, contas, personagens, economia e painel", async () => {
		await usar({
			"GET /portal-channels": {
				body: {
					data: [
						{
							group_id: 1,
							channel: 2,
							host: "h",
							status_url: "s",
							enabled: true,
							max_players: 100,
							maintenance: false,
							role: "player",
							note: "n",
							updated_at: "2026-12-13T12:00:00.000Z",
						},
					],
				},
			},
			"GET /portal-audit": {
				body: {
					data: [
						{
							id: "1",
							occurred_at: "2026-12-13T12:00:00.000Z",
							actor_kind: "staff",
							actor_id: null,
							action: "a",
							target: "t",
							detail: null,
						},
						{
							id: "2",
							occurred_at: "2026-12-13T12:00:00.000Z",
							actor_kind: "staff",
							actor_id: "7",
							action: "b",
							target: "t",
							detail: "texto",
						},
						{
							id: "3",
							occurred_at: "2026-12-13T12:00:00.000Z",
							actor_kind: "staff",
							actor_id: "7",
							action: "c",
							target: "t",
							detail: { a: 1 },
						},
					],
				},
			},
			"GET /portal-config-revisions": {
				body: {
					data: [
						{
							id: "1",
							author_kind: "staff",
							author_id: "7",
							note: "n",
							created_at: "2026-12-13T12:00:00.000Z",
							applied_at: null,
							changes: [],
						},
					],
				},
			},
			"GET /portal-accounts": {
				body: {
					data: [
						{
							id: "1",
							slot: 1,
							login: "login",
							status: "active",
							role: "player",
							created_at: "2026-12-13T12:00:00.000Z",
							email: "p@example.test",
							person_id: "7",
						},
					],
				},
			},
			"GET /portal-accounts/1": {
				body: {
					data: {
						id: "1",
						slot: 1,
						login: "login",
						status: "active",
						role: "player",
						created_at: "2026-12-13T12:00:00.000Z",
						last_login_at: null,
					},
				},
			},
			"GET /portal-characters": {
				body: {
					data: [
						{
							id: "10",
							name: "A",
							class: "TransKnight",
							level: 2,
							tier: 1,
							deleted_at: null,
							login: "login",
						},
						{
							id: "11",
							name: "B",
							class: "Foema",
							level: 3,
							tier: 1,
							deleted_at: "2026-12-13T12:00:00.000Z",
							login: "login2",
						},
					],
				},
			},
			"GET /portal-economy": {
				body: {
					data: [{ id: "1", login: "login", coin: 10, ledger_rows: 2 }],
				},
			},
			"GET /portal-dashboard": {
				body: {
					data: {
						persons: 1,
						accounts: 2,
						characters: 3,
						online: 4,
						listings: 5,
						open_disputes: 6,
					},
				},
			},
		});
		expect((await channels())[0]?.updated_at).toBeInstanceOf(Date);
		const listaLogs = await logs();
		expect(listaLogs.map((l) => l.detail)).toEqual([null, "texto", '{"a":1}']);
		expect(await configRevisions()).toHaveLength(1);
		expect((await accounts())[0]?.created_at).toBeInstanceOf(Date);
		const personagens = await characters();
		expect(personagens[0]?.deleted_at).toBeNull();
		expect(personagens[1]?.deleted_at).toBeInstanceOf(Date);
		expect((await accountDetail("1"))?.last_login_at).toBeNull();
		expect(await accountDetail("404")).toBeNull();
		expect(await economy()).toHaveLength(1);
		expect((await dashboard()).persons).toBe(1);
		expect(
			upstream?.chamadas.some((c) => c.url.startsWith("/portal-audit")),
		).toBe(true);

		await usar({
			"GET /portal-accounts/2": {
				body: {
					data: {
						id: "2",
						slot: 2,
						login: "login2",
						status: "active",
						role: "player",
						created_at: "2026-12-13T12:00:00.000Z",
						last_login_at: "2026-12-13T12:00:00.000Z",
					},
				},
			},
			"GET /portal-dashboard": { status: 400, body: {} },
		});
		expect((await accountDetail("2"))?.last_login_at).toBeInstanceOf(Date);
		expect((await erroDe(dashboard())).code).toBe("gateway_recusou");
	});

	it("altera canal com validação e envia PUT ao admin", async () => {
		const atual = {
			enabled: true,
			maintenance: false,
			max_players: 100,
			role: "player",
		};
		await usar({
			"GET /portal-channels/1/2": { body: { data: atual } },
			"PUT /channels/1/2": { body: { audit_id: 9 } },
		});
		const base = {
			personId: "7",
			groupId: 1,
			channel: 2,
			enabled: false,
			maintenance: false,
			note: " nota ",
			idempotencyKey: "chave-123",
		};
		expect((await erroDe(updateChannel({ ...base, note: " " }))).code).toBe(
			"nota_obrigatoria",
		);
		expect(
			(await erroDe(updateChannel({ ...base, idempotencyKey: " " }))).code,
		).toBe("idempotencia_obrigatoria");
		expect(await updateChannel(base)).toEqual({ revisionId: "9" });
		const put = upstream?.chamadas.find((c) => c.method === "PUT");
		expect(put?.body).toMatchObject({
			enabled: false,
			maintenance: false,
			max_players: 100,
			role: "player",
			note: "nota",
		});
		expect(put?.headers["x-staff-person-id"]).toBe("7");

		await usar({ "GET /portal-channels/1/2": { status: 404, body: {} } });
		expect((await erroDe(updateChannel(base))).code).toBe("canal_ausente");
		await usar({ "GET /portal-channels/1/2": { status: 400, body: {} } });
		expect((await erroDe(updateChannel(base))).code).toBe("gateway_recusou");
		await usar({ "GET /portal-channels/1/2": { body: { data: atual } } });
		expect((await erroDe(updateChannel({ ...base, enabled: true }))).code).toBe(
			"sem_mudanca",
		);
	});

	it("trata métricas externas ausente, erro HTTP, sucesso e falha de rede", async () => {
		delete process.env.WYD_OPS_METRICS_URL;
		const ausente = await externalMetrics();
		expect(ausente.error).toBe("fonte não configurada");
		await usar({
			"GET /metrics": {
				raw: "# comentário\nup 1\nsem_espaco\n\nreq_total 10\n",
				headers: { "content-type": "text/plain" },
			},
		});
		process.env.WYD_OPS_METRICS_URL = `${upstream?.url}/metrics`;
		const ok = await externalMetrics();
		expect(ok.data).toEqual({ up: "1", req_total: "10" });
		expect(ok.measuredAt).toBeInstanceOf(Date);

		await usar({ "GET /metrics": { status: 503, raw: "fora" } });
		const erroHttp = await externalMetrics();
		expect(erroHttp.error).toBe("fonte respondeu 503");

		process.env.WYD_OPS_METRICS_URL = "http://127.0.0.1:1/metrics";
		const rede = await externalMetrics();
		expect(rede.error).toBe("fonte indisponível");
	});
});

describe("casos de uso de conta", () => {
	it("lê conta, lista contas e cria conta de jogo", async () => {
		await usar({
			"GET /portal-persons/7/account": { body: { id: 55 } },
			"GET /portal-persons/7/accounts": {
				body: {
					data: [
						{
							id: "55",
							slot: 1,
							login: "login",
							status: "active",
							role: "player",
							created_at: "2026-12-13T12:00:00.000Z",
							characters: [],
						},
					],
				},
			},
			"POST /accounts": { status: 201, body: { id: 3, slot: 2 } },
		});
		expect(await accountForPerson("7")).toBe("55");
		expect(await accountForPerson("7", "55")).toBe("55");
		expect(upstream?.chamadas[0]?.url).toBe("/portal-persons/7/account");
		expect(upstream?.chamadas[1]?.url).toBe(
			"/portal-persons/7/account?requested=55",
		);
		const contas = await listGameAccounts("7");
		expect(contas[0]?.createdAt).toBeInstanceOf(Date);
		const entrada = {
			personId: "7",
			login: " login ",
			password: "12345678",
			pin: "1234",
			idempotencyKey: "chave-123",
		};
		expect(await createGameAccount(entrada)).toEqual({ id: "3", slot: 2 });
		const post = upstream?.chamadas.find((c) => c.url === "/accounts");
		expect(post?.body).toMatchObject({ person_id: 7, login: "login" });
		const corpoPost = post?.body as { pin_hash?: string } | undefined;
		expect(String(corpoPost?.pin_hash)).toContain("$argon2id$");
		expect(
			(await erroDe(createGameAccount({ ...entrada, login: "ab" }))).code,
		).toBe("login_invalido");
		expect(
			(await erroDe(createGameAccount({ ...entrada, password: "1234567" })))
				.code,
		).toBe("senha_curta");
		expect(
			(await erroDe(createGameAccount({ ...entrada, pin: "12" }))).code,
		).toBe("pin_invalido");

		await usar({ "GET /portal-persons/7/account": { status: 409, body: {} } });
		expect((await erroDe(accountForPerson("7"))).code).toBe("sem_conta_jogo");
		await usar({ "GET /portal-persons/7/account": { status: 400, body: {} } });
		expect((await erroDe(accountForPerson("7"))).code).toBe("gateway_recusou");
	});

	it("traduz erros de vaga e login ocupado no admin", async () => {
		const entrada = {
			personId: "7",
			login: "login",
			password: "12345678",
			pin: "1234",
			idempotencyKey: "chave-123",
		};
		await usar({
			"POST /accounts": {
				status: 409,
				body: { code: "ADM_ACCOUNT_LIMIT", error: "limite" },
			},
		});
		expect((await erroDe(createGameAccount(entrada))).code).toBe("sem_vaga");
		await usar({
			"POST /accounts": {
				status: 409,
				body: { code: "ADM_LOGIN_TAKEN", error: "ocupado" },
			},
		});
		expect((await erroDe(createGameAccount(entrada))).code).toBe(
			"login_em_uso",
		);
		await usar({
			"POST /accounts": { status: 409, body: { code: "OUTRO", error: "x" } },
		});
		expect((await erroDe(createGameAccount(entrada))).code).toBe("OUTRO");
	});

	it("lista e revoga sessões e consentimentos", async () => {
		await usar({
			"GET /portal-persons/7/sessions": {
				body: {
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
			"DELETE /portal-persons/7/sessions/3": { body: { revoked: true } },
			"DELETE /portal-persons/7/sessions": { body: { revoked: 2 } },
			"GET /portal-persons/7/consents": {
				body: {
					data: [
						{
							kind: "terms",
							version: "v1",
							granted_at: "2026-12-13T12:00:00.000Z",
							revoked_at: null,
						},
						{
							kind: "privacy",
							version: "v1",
							granted_at: "2026-12-13T12:00:00.000Z",
							revoked_at: "2026-12-14T12:00:00.000Z",
						},
					],
				},
			},
			"POST /portal-persons/7/consents": { body: { data: { created: true } } },
		});
		expect(await listSessions("7")).toHaveLength(1);
		expect(await revokeSession("7", "3")).toBe(true);
		expect(await revokeAllSessions("7")).toBe(2);
		const consentimentos = await listConsents("7");
		expect(consentimentos[0]?.granted_at).toBeInstanceOf(Date);
		expect(consentimentos[0]?.revoked_at).toBeNull();
		expect(consentimentos[1]?.revoked_at).toBeInstanceOf(Date);
		expect(await acceptConsent("7", "terms", "v1")).toEqual({ created: true });
		expect((await erroDe(acceptConsent("7", "outro", "v1"))).code).toBe(
			"consentimento_invalido",
		);
		expect((await erroDe(acceptConsent("7", "terms", " "))).code).toBe(
			"versao_invalida",
		);
		await usar({
			"POST /portal-persons/7/consents": { body: { data: { created: false } } },
		});
		expect(await acceptConsent("7", "privacy", "v2")).toEqual({
			created: false,
		});
	});
});

describe("casos de uso de CMS", () => {
	it("lista e publica notícias, guias e releases", async () => {
		await usar({
			"GET /portal-news": {
				body: {
					data: [
						{
							id: "1",
							slug: "nota",
							title: "Nota",
							status: "draft",
							pinned: false,
							published_at: null,
							updated_at: "2026-12-13T12:00:00.000Z",
						},
						{
							id: "2",
							slug: "nota-2",
							title: "Nota 2",
							status: "published",
							pinned: true,
							published_at: "2026-12-13T12:00:00.000Z",
							updated_at: "2026-12-13T12:00:00.000Z",
						},
					],
				},
			},
			"GET /portal-guides": {
				body: {
					data: [
						{
							id: "1",
							slug: "guia",
							category: "classe",
							title: "Guia",
							status: "published",
							published_at: "2026-12-13T12:00:00.000Z",
							updated_at: "2026-12-13T12:00:00.000Z",
						},
					],
				},
			},
			"GET /portal-releases": {
				body: {
					data: [
						{
							id: "1",
							channel: "stable",
							version: "1.0.0",
							manifest_url: "https://exemplo.test/m.json",
							manifest_sha256: "a".repeat(64),
							status: "published",
							released_at: "2026-12-13T12:00:00.000Z",
							revoked_at: null,
						},
					],
				},
			},
			"PATCH /portal-news/1": { body: { data: { id: 1 } } },
			"PATCH /portal-guides/1": { body: { id: 1 } },
			"POST /portal-releases": { body: { data: { id: 1 } } },
		});
		const noticias = await listAllNews();
		expect(noticias[0]?.published_at).toBeNull();
		expect(noticias[0]?.updated_at).toBeInstanceOf(Date);
		expect(noticias[1]?.published_at).toBeInstanceOf(Date);
		expect((await listAllGuides())[0]?.published_at).toBeInstanceOf(Date);
		const releases = await listReleases();
		expect(releases[0]?.released_at).toBeInstanceOf(Date);
		expect(releases[0]?.revoked_at).toBeNull();
		expect(await setNewsStatus("1", true)).toEqual({ id: 1 });
		expect(await setGuideStatus("1", false)).toEqual({ id: 1 });
		expect(
			await publishRelease({
				channel: "stable",
				version: "1.0.0-beta.1",
				manifestUrl: "https://exemplo.test/m.json",
				manifestSha256: "a".repeat(64),
				notesMd: "notas",
				personId: "7",
			}),
		).toEqual({ id: 1 });

		expect((await erroDe(setNewsStatus("abc", true))).code).toBe("id_invalido");
		await usar({ "PATCH /portal-news/1": { status: 404, body: {} } });
		expect((await erroDe(setNewsStatus("1", true))).code).toBe(
			"noticia_ausente",
		);
		await usar({ "PATCH /portal-news/1": { status: 400, body: {} } });
		expect((await erroDe(setNewsStatus("1", true))).code).toBe(
			"gateway_recusou",
		);
		expect((await erroDe(setGuideStatus("x", true))).code).toBe("id_invalido");
		await usar({ "PATCH /portal-guides/1": { status: 404, body: {} } });
		expect((await erroDe(setGuideStatus("1", true))).code).toBe("guia_ausente");
		await usar({ "PATCH /portal-guides/1": { status: 400, body: {} } });
		expect((await erroDe(setGuideStatus("1", true))).code).toBe(
			"gateway_recusou",
		);

		const releaseBase = {
			channel: "stable" as const,
			version: "1.0.0",
			manifestUrl: "https://exemplo.test/m.json",
			manifestSha256: "a".repeat(64),
			personId: "7",
		};
		expect(
			(
				await erroDe(
					publishRelease({ ...releaseBase, channel: "alpha" as "stable" }),
				)
			).code,
		).toBe("canal_invalido");
		expect(
			(await erroDe(publishRelease({ ...releaseBase, version: "v1" }))).code,
		).toBe("versao_invalida");
		expect(
			(
				await erroDe(
					publishRelease({ ...releaseBase, manifestUrl: "http://x.test/m" }),
				)
			).code,
		).toBe("manifesto_inseguro");
		expect(
			(await erroDe(publishRelease({ ...releaseBase, manifestSha256: "abc" })))
				.code,
		).toBe("hash_invalido");
	});
});

describe("casos de uso de mercado", () => {
	it("cria anúncio, compra e valida preço, tipo e prazo", async () => {
		await usar({
			"POST /portal-market/listings": {
				status: 201,
				body: { data: { id: 10, reused: false } },
			},
			"POST /portal-market/listings/10/purchase": {
				body: {
					data: {
						transaction_id: 4,
						gross: 100,
						fee: 5,
						net: 95,
						reused: true,
					},
				},
			},
		});
		const base = {
			accountId: "7",
			characterId: "9",
			slot: 5,
			itemIndex: 100,
			qty: 1,
			price: 100,
			kind: "venda" as const,
			idempotencyKey: "chave-1234567890",
		};
		expect(await createListing(base)).toEqual({ id: "10", reused: false });
		expect(
			await createListing({
				...base,
				kind: "leilao",
				endsAt: "2999-01-01T00:00:00.000Z",
				buyoutPrice: 200,
			}),
		).toEqual({ id: "10", reused: false });
		const leilao = upstream?.chamadas[1]?.body as Record<string, unknown>;
		expect(leilao.ends_at).toBe("2999-01-01T00:00:00.000Z");
		expect(leilao.buyout_price).toBe(200);

		expect((await erroDe(createListing({ ...base, price: 0 }))).code).toBe(
			"preco_invalido",
		);
		expect(
			(await erroDe(createListing({ ...base, idempotencyKey: null }))).code,
		).toBe("idempotencia_obrigatoria");
		expect(
			(await erroDe(createListing({ ...base, kind: "x" as "venda" }))).code,
		).toBe("tipo_invalido");
		expect(
			(await erroDe(createListing({ ...base, kind: "leilao", endsAt: null })))
				.code,
		).toBe("prazo_invalido");
		expect(
			(
				await erroDe(
					createListing({
						...base,
						kind: "leilao",
						endsAt: "2000-01-01T00:00:00.000Z",
					}),
				)
			).code,
		).toBe("prazo_invalido");

		expect(
			await buy({
				accountId: "7",
				listingId: "10",
				characterId: "9",
				idempotencyKey: "chave-1234567890",
			}),
		).toEqual({
			transactionId: "4",
			gross: 100,
			fee: 5,
			net: 95,
			reused: true,
		});
	});

	it("registra avaliação, notificação, carteira, disputa, leilão e listagem", async () => {
		await usar({
			"POST /portal-market/transactions/4/reviews": {
				status: 201,
				body: { data: { id: 8 } },
			},
			"PATCH /portal-market/reviews/8": { body: { data: { changed: true } } },
			"GET /portal-market/accounts/7/reputation": {
				body: {
					data: {
						sales_completed: 2,
						sales_disputed: 0,
						disputes_lost: 0,
						rating_sum: 9,
						rating_count: 2,
						average: "4.5",
					},
				},
			},
			"GET /portal-market/accounts/7/notifications": {
				body: {
					items: [
						{
							id: "1",
							kind: "vendido",
							ref_kind: "listing",
							ref_id: "10",
							item_name: "Espada",
							amount: null,
							read_at: null,
							created_at: "2026-12-13T12:00:00.000Z",
						},
						{
							id: "2",
							kind: "lance_recebido",
							ref_kind: "listing",
							ref_id: "10",
							item_name: null,
							amount: "50",
							read_at: "2026-12-14T12:00:00.000Z",
							created_at: "2026-12-13T12:00:00.000Z",
						},
					],
					unread: 1,
				},
			},
			"POST /portal-market/accounts/7/notifications/read": {
				body: { read: 2 },
			},
			"GET /portal-market/accounts/7/wallet": {
				body: {
					data: {
						balance: "100",
						currency: "portal_credit",
						ledger_sum: "100",
					},
				},
			},
			"GET /portal-market/accounts/7/ledger": {
				body: {
					data: [
						{
							id: "1",
							kind: "credito",
							amount: 100,
							balance_after: 100,
							ref_kind: "x",
							ref_id: null,
							created_at: "2026-12-13T12:00:00.000Z",
						},
					],
				},
			},
			"POST /portal-market/transactions/4/disputes": {
				status: 201,
				body: { data: { id: 20 } },
			},
			"POST /portal-market/disputes/20/decision": {
				body: { data: { state: "resolvida_comprador" } },
			},
			"GET /portal-market/accounts/7/disputes": {
				body: {
					data: [
						{
							id: "20",
							transaction_id: "4",
							reason_code: "outro",
							state: "aberta",
							resolution: null,
							created_at: "2026-12-13T12:00:00.000Z",
							opened_by_account_id: "7",
							price_gross: 100,
						},
					],
				},
			},
			"GET /portal-market/disputes": { body: { data: [] } },
			"GET /portal-audit": { body: { data: [] } },
			"POST /portal-market/listings/10/close": {
				body: { data: { closed: true } },
			},
			"POST /portal-market/close-expired": { body: { data: { closed: 0 } } },
			"POST /portal-market/listings/10/bids": {
				status: 201,
				body: { data: { bid_id: 2, amount: 150, reused: false } },
			},
			"GET /portal-market/listings": {
				body: {
					data: [
						{
							id: "10",
							kind: "venda",
							item_index: 100,
							qty: 1,
							refine: 0,
							ancient: false,
							price: 100,
							buyout_price: null,
							fee_bps: 500,
							ends_at: null,
							status: "ativo",
							bid_count: 0,
							created_at: "2026-12-13T12:00:00.000Z",
							item_name: "Espada",
							grade: "1",
							effect_names: null,
							stat_source: "seed",
							seller_account_id: "7",
						},
						{
							id: "11",
							kind: "leilao",
							item_index: 101,
							qty: 1,
							refine: 0,
							ancient: false,
							price: 200,
							buyout_price: null,
							fee_bps: 500,
							ends_at: "2999-01-01T00:00:00.000Z",
							status: "ativo",
							bid_count: 2,
							created_at: "2026-12-13T12:00:00.000Z",
							item_name: null,
							grade: null,
							effect_names: null,
							stat_source: null,
							seller_account_id: "7",
						},
					],
				},
			},
			"GET /portal-market/listings/10": {
				body: {
					data: {
						id: "10",
						kind: "venda",
						item_index: 100,
						qty: 1,
						refine: 0,
						ancient: false,
						price: 100,
						buyout_price: null,
						fee_bps: 500,
						ends_at: null,
						status: "ativo",
						bid_count: 0,
						created_at: "2026-12-13T12:00:00.000Z",
						item_name: "Espada",
						grade: "1",
						effect_names: null,
						stat_source: "seed",
						seller_account_id: "7",
					},
				},
			},
			"GET /portal-market/accounts/7/listings": {
				body: {
					data: [
						{
							id: "10",
							kind: "venda",
							item_index: 100,
							price: 100,
							status: "ativo",
							escrow_ref: "e",
							ends_at: null,
							created_at: "2026-12-13T12:00:00.000Z",
						},
						{
							id: "11",
							kind: "leilao",
							item_index: 101,
							price: 200,
							status: "ativo",
							escrow_ref: "e2",
							ends_at: "2999-01-01T00:00:00.000Z",
							created_at: "2026-12-13T12:00:00.000Z",
						},
					],
				},
			},
		});
		expect(
			await review({
				accountId: "7",
				transactionId: "4",
				rating: 5,
				comment: "ok",
			}),
		).toEqual({ id: "8" });
		expect(
			(await erroDe(review({ accountId: "7", transactionId: "4", rating: 0 })))
				.code,
		).toBe("nota_invalida");
		expect(await hideReview("8", true)).toEqual({ changed: true });
		expect((await reputation("7")).sales_completed).toBe(2);
		const avisos = await notifications("7");
		expect(avisos.unread).toBe(1);
		expect(avisos.items[0]?.read_at).toBeNull();
		expect(avisos.items[1]?.read_at).toBeInstanceOf(Date);
		expect(await markNotificationsRead("7")).toBe(2);
		expect((await wallet("7")).balance).toBe("100");
		expect((await ledger("7"))[0]?.created_at).toBeInstanceOf(Date);
		expect(
			await openDispute({
				accountId: "7",
				transactionId: "4",
				reasonCode: "outro",
				description: "descrição longa o suficiente",
			}),
		).toEqual({ id: "20" });
		expect(
			(
				await erroDe(
					openDispute({
						accountId: "7",
						transactionId: "4",
						reasonCode: "x",
						description: "descrição longa",
					}),
				)
			).code,
		).toBe("motivo_invalido");
		expect(
			(
				await erroDe(
					openDispute({
						accountId: "7",
						transactionId: "4",
						reasonCode: "outro",
						description: "curta",
					}),
				)
			).code,
		).toBe("descricao_curta");
		expect(
			await decideDispute({
				personId: "7",
				disputeId: "20",
				resolution: "resolvida_comprador",
			}),
		).toEqual({ state: "resolvida_comprador" });
		expect(
			(
				await erroDe(
					decideDispute({
						personId: "7",
						disputeId: "20",
						resolution: "x" as "resolvida_comprador",
					}),
				)
			).code,
		).toBe("desfecho_invalido");
		expect((await disputes("7"))[0]?.created_at).toBeInstanceOf(Date);
		expect(await disputes()).toEqual([]);
		expect(await staffAudit()).toEqual([]);
		expect(await closeAuction("10")).toEqual({ closed: true });
		expect(await closeExpired()).toEqual({ closed: 0 });
		expect(
			await bid({
				accountId: "7",
				listingId: "10",
				amount: 150,
				idempotencyKey: "chave-1234567890",
			}),
		).toEqual({ bidId: "2", amount: 150, reused: false });
		expect(
			(
				await erroDe(
					bid({
						accountId: "7",
						listingId: "10",
						amount: 0,
						idempotencyKey: "chave-1234567890",
					}),
				)
			).code,
		).toBe("lance_invalido");
		expect((await listMarket())[0]?.created_at).toBeInstanceOf(Date);
		expect(
			(await listMarket({ kind: "leilao", q: "espada", sort: "recentes" }))[1]
				?.ends_at,
		).toBeInstanceOf(Date);
		expect((await getListing("10"))?.item_name).toBe("Espada");
		expect(await getListing("abc")).toBeNull();
		expect(await getListing("404")).toBeNull();
		expect((await myListings("7"))[1]?.ends_at).toBeInstanceOf(Date);

		await usar({
			"GET /portal-market/accounts/7/reputation": { status: 404, body: {} },
			"GET /portal-market/accounts/7/notifications": { status: 404, body: {} },
			"GET /portal-market/accounts/7/wallet": { status: 404, body: {} },
			"POST /portal-market/accounts/7/notifications/read": {
				status: 404,
				body: {},
			},
		});
		expect((await reputation("7")).sales_completed).toBe(0);
		expect(await notifications("7")).toEqual({ items: [], unread: 0 });
		expect(await wallet("7")).toEqual({
			accountId: "7",
			balance: "0",
			currency: "portal_credit",
			ledgerSum: "0",
		});
		expect(await markNotificationsRead("7")).toBe(0);
	});
});
