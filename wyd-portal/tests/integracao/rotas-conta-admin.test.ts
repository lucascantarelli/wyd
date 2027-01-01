import { beforeEach, describe, expect, it, vi } from "vitest";

const m = vi.hoisted(() => ({
	getSession: vi.fn(),
	requireStaff: vi.fn(),
	confirmStaffMfa: vi.fn(),
	listConsents: vi.fn(),
	acceptConsent: vi.fn(),
	listGameAccounts: vi.fn(),
	createGameAccount: vi.fn(),
	listSessions: vi.fn(),
	revokeAllSessions: vi.fn(),
	revokeSession: vi.fn(),
	setNewsStatus: vi.fn(),
	setGuideStatus: vi.fn(),
	publishRelease: vi.fn(),
	updateChannel: vi.fn(),
	economy: vi.fn(),
	adminPost: vi.fn(),
}));

vi.mock("@/auth/session", () => ({
	getSession: (...a: unknown[]) => m.getSession(...a),
}));
vi.mock("@/auth/staff", () => ({
	requireStaff: (...a: unknown[]) => m.requireStaff(...a),
	confirmStaffMfa: (...a: unknown[]) => m.confirmStaffMfa(...a),
}));
vi.mock("@/aplicacao/caso_de_uso/conta", () => ({
	listConsents: (...a: unknown[]) => m.listConsents(...a),
	acceptConsent: (...a: unknown[]) => m.acceptConsent(...a),
	listGameAccounts: (...a: unknown[]) => m.listGameAccounts(...a),
	createGameAccount: (...a: unknown[]) => m.createGameAccount(...a),
	listSessions: (...a: unknown[]) => m.listSessions(...a),
	revokeAllSessions: (...a: unknown[]) => m.revokeAllSessions(...a),
	revokeSession: (...a: unknown[]) => m.revokeSession(...a),
}));
vi.mock("@/aplicacao/caso_de_uso/cms", () => ({
	setNewsStatus: (...a: unknown[]) => m.setNewsStatus(...a),
	setGuideStatus: (...a: unknown[]) => m.setGuideStatus(...a),
	publishRelease: (...a: unknown[]) => m.publishRelease(...a),
}));
vi.mock("@/aplicacao/caso_de_uso/admin", () => ({
	updateChannel: (...a: unknown[]) => m.updateChannel(...a),
	economy: (...a: unknown[]) => m.economy(...a),
}));
vi.mock("@/adaptadores/saida/admin/cliente", () => ({
	adminPost: (...a: unknown[]) => m.adminPost(...a),
}));

import { DomainError as Erro } from "@/dominio/erro";
import { POST as acoes } from "../../src/app/api/admin/acoes/route";
import { POST as canais } from "../../src/app/api/admin/canais/route";
import { POST as conteudo } from "../../src/app/api/admin/conteudo/route";
import {
	GET as consentimentosGet,
	POST as consentimentosPost,
} from "../../src/app/api/conta/consentimentos/route";
import {
	GET as personagensGet,
	POST as personagensPost,
} from "../../src/app/api/conta/personagens/route";
import {
	GET as segurancaGet,
	POST as segurancaPost,
} from "../../src/app/api/conta/seguranca/route";

const sessao = {
	personId: "7",
	email: "p@example.test",
	role: "admin",
	displayName: "Pessoa",
	expiresAt: new Date(),
};

beforeEach(() => {
	vi.clearAllMocks();
	m.getSession.mockResolvedValue(sessao);
	m.requireStaff.mockResolvedValue(undefined);
	m.confirmStaffMfa.mockResolvedValue(undefined);
	m.listConsents.mockResolvedValue([]);
	m.acceptConsent.mockResolvedValue({ created: true });
	m.listGameAccounts.mockResolvedValue([]);
	m.createGameAccount.mockResolvedValue({ id: "3", slot: 2 });
	m.listSessions.mockResolvedValue([]);
	m.revokeAllSessions.mockResolvedValue(2);
	m.revokeSession.mockResolvedValue(true);
	m.setNewsStatus.mockResolvedValue({ id: 1 });
	m.setGuideStatus.mockResolvedValue({ id: 2 });
	m.publishRelease.mockResolvedValue({ id: 3 });
	m.updateChannel.mockResolvedValue({ revisionId: "9" });
	m.economy.mockResolvedValue([{ id: 5, coin: 100 }]);
	m.adminPost.mockResolvedValue({ ok: true });
});

function post(
	url: string,
	body: unknown,
	headers: Record<string, string> = {},
) {
	return new Request(`http://localhost:3000${url}`, {
		method: "POST",
		headers: { "content-type": "application/json", ...headers },
		body: typeof body === "string" ? body : JSON.stringify(body),
	});
}

async function corpo(resposta: Response) {
	return (await resposta.json()) as Record<string, unknown>;
}

describe("rotas da conta", () => {
	it("consentimentos exige sessão, valida origem e lista/aceita", async () => {
		m.getSession.mockResolvedValueOnce(null);
		expect((await consentimentosGet()).status).toBe(401);
		expect((await corpo(await consentimentosGet())).consents).toEqual([]);

		const postSemOrigem = await consentimentosPost(
			post(
				"/api/conta/consentimentos",
				{ kind: "terms" },
				{ origin: "http://outro.test" },
			),
		);
		expect(postSemOrigem.status).toBe(403);
		m.getSession.mockResolvedValueOnce(null);
		expect(
			(await consentimentosPost(post("/api/conta/consentimentos", {}))).status,
		).toBe(401);

		const criado = await consentimentosPost(
			post("/api/conta/consentimentos", { kind: "terms", version: "v2" }),
		);
		expect(criado.status).toBe(201);
		expect(m.acceptConsent).toHaveBeenCalledWith("7", "terms", "v2");
		m.acceptConsent.mockResolvedValueOnce({ created: false });
		const existente = await consentimentosPost(
			post("/api/conta/consentimentos", { kind: "privacy" }),
		);
		expect(existente.status).toBe(200);
		expect(m.acceptConsent).toHaveBeenLastCalledWith(
			"7",
			"privacy",
			"2026-12-03",
		);
		m.acceptConsent.mockRejectedValueOnce(new Erro("x", "erro", 400));
		expect(
			(
				await consentimentosPost(
					post("/api/conta/consentimentos", { kind: "x" }),
				)
			).status,
		).toBe(400);
	});

	it("personagens lista e cria conta de jogo", async () => {
		m.getSession.mockResolvedValueOnce(null);
		expect((await personagensGet()).status).toBe(401);
		expect((await personagensGet()).status).toBe(200);

		expect(
			(
				await personagensPost(
					post("/api/conta/personagens", {}, { origin: "http://outro.test" }),
				)
			).status,
		).toBe(403);
		m.getSession.mockResolvedValueOnce(null);
		expect(
			(await personagensPost(post("/api/conta/personagens", {}))).status,
		).toBe(401);
		const criado = await personagensPost(
			post(
				"/api/conta/personagens",
				{ login: "login", password: "12345678", pin: "1234" },
				{ "idempotency-key": "chave-123" },
			),
		);
		expect(criado.status).toBe(201);
		expect(m.createGameAccount).toHaveBeenCalledWith(
			expect.objectContaining({ personId: "7", idempotencyKey: "chave-123" }),
		);
		m.createGameAccount.mockRejectedValueOnce(
			new Erro("login_invalido", "x", 400),
		);
		expect(
			(await personagensPost(post("/api/conta/personagens", {}))).status,
		).toBe(400);
	});

	it("segurança lista e revoga sessões", async () => {
		m.getSession.mockResolvedValueOnce(null);
		expect((await segurancaGet()).status).toBe(401);
		expect((await segurancaGet()).status).toBe(200);

		expect(
			(
				await segurancaPost(
					post("/api/conta/seguranca", {}, { origin: "http://outro.test" }),
				)
			).status,
		).toBe(403);
		m.getSession.mockResolvedValueOnce(null);
		expect((await segurancaPost(post("/api/conta/seguranca", {}))).status).toBe(
			401,
		);
		const todas = await segurancaPost(
			post("/api/conta/seguranca", { action: "revogar-todas" }),
		);
		expect(await corpo(todas)).toEqual({ revoked: 2 });
		const uma = await segurancaPost(
			post("/api/conta/seguranca", { sessionId: "3" }),
		);
		expect(uma.status).toBe(200);
		m.revokeSession.mockResolvedValueOnce(false);
		expect(
			(await segurancaPost(post("/api/conta/seguranca", { sessionId: "4" })))
				.status,
		).toBe(404);
		m.revokeSession.mockRejectedValueOnce(new Erro("x", "erro", 400));
		expect(
			(await segurancaPost(post("/api/conta/seguranca", { sessionId: "4" })))
				.status,
		).toBe(400);
	});
});

describe("rotas administrativas", () => {
	it("ações exige staff, MFA, e executa moderação, economia e ação desconhecida", async () => {
		expect(
			(
				await acoes(
					post("/api/admin/acoes", {}, { origin: "http://outro.test" }),
				)
			).status,
		).toBe(403);
		m.getSession.mockResolvedValueOnce(null);
		expect((await acoes(post("/api/admin/acoes", {}))).status).toBe(401);
		m.requireStaff.mockRejectedValueOnce(new Erro("sem_permissao", "x", 403));
		expect(
			(await acoes(post("/api/admin/acoes", { accountId: "5" }))).status,
		).toBe(403);
		m.confirmStaffMfa.mockRejectedValueOnce(
			new Erro("mfa_obrigatorio", "x", 401),
		);
		expect(
			(await acoes(post("/api/admin/acoes", { accountId: "5" }))).status,
		).toBe(401);
		expect(
			(
				await acoes(
					post("/api/admin/acoes", { action: "moderacao", accountId: "x" }),
				)
			).status,
		).toBe(400);
		const blockSemMotivo = await acoes(
			post("/api/admin/acoes", { action: "moderacao", accountId: "5" }),
		);
		expect(blockSemMotivo.status).toBe(400);
		expect((await corpo(blockSemMotivo)).code).toBe("motivo_obrigatorio");

		const moderado = await acoes(
			post(
				"/api/admin/acoes",
				{
					action: "moderacao",
					accountId: "5",
					blocked: true,
					reason: " motivo ",
				},
				{ "idempotency-key": "chave-123", "x-mfa-code": "123456" },
			),
		);
		expect(moderado.status).toBe(200);
		expect(m.adminPost).toHaveBeenCalledWith(
			"/accounts/5/moderation",
			"5",
			"chave-123",
			{ blocked: true, reason: "motivo" },
			"7",
		);
		expect(m.confirmStaffMfa).toHaveBeenCalledWith("7", "123456");
		await acoes(
			post("/api/admin/acoes", {
				action: "moderacao",
				accountId: "5",
				blocked: false,
			}),
		);
		expect(m.adminPost).toHaveBeenLastCalledWith(
			"/accounts/5/moderation",
			"5",
			expect.any(String),
			{ blocked: false, reason: null },
			"7",
		);

		expect(
			(
				await acoes(
					post("/api/admin/acoes", {
						action: "economia",
						accountId: "5",
						delta: 0,
						reason: "m",
					}),
				)
			).status,
		).toBe(400);
		expect(
			(
				await acoes(
					post("/api/admin/acoes", {
						action: "economia",
						accountId: "5",
						delta: 10,
						reason: " ",
					}),
				)
			).status,
		).toBe(400);
		const ajuste = await acoes(
			post(
				"/api/admin/acoes",
				{ action: "economia", accountId: "5", delta: 10, reason: " ajuste " },
				{ "idempotency-key": "chave-123" },
			),
		);
		expect(ajuste.status).toBe(200);
		expect(m.adminPost).toHaveBeenCalledWith(
			"/accounts/5/wallet-adjustments",
			"5",
			"chave-123",
			{ delta: 10, reason: "ajuste", expected_coin: 100 },
			"7",
		);
		await acoes(
			post("/api/admin/acoes", {
				action: "economia",
				accountId: "9",
				delta: 10,
				reason: "ajuste",
			}),
		);
		expect(m.adminPost).toHaveBeenLastCalledWith(
			"/accounts/9/wallet-adjustments",
			"9",
			expect.any(String),
			{ delta: 10, reason: "ajuste", expected_coin: 0 },
			"7",
		);
		const desconhecida = await acoes(
			post("/api/admin/acoes", { action: "outra", accountId: "5" }),
		);
		expect(desconhecida.status).toBe(400);
		m.adminPost.mockRejectedValueOnce(new Erro("ADM_X", "x", 409));
		expect(
			(
				await acoes(
					post("/api/admin/acoes", {
						action: "moderacao",
						accountId: "5",
						reason: "x",
					}),
				)
			).status,
		).toBe(409);
	});

	it("canais exige Idempotency-Key e chama updateChannel", async () => {
		m.getSession.mockResolvedValueOnce(null);
		expect((await canais(post("/api/admin/canais", {}))).status).toBe(401);
		expect(
			(
				await canais(
					post("/api/admin/canais", {}, { origin: "http://outro.test" }),
				)
			).status,
		).toBe(403);
		m.requireStaff.mockRejectedValueOnce(new Erro("sem_permissao", "x", 403));
		expect(
			(
				await canais(
					post("/api/admin/canais", {}, { "idempotency-key": "chave-123" }),
				)
			).status,
		).toBe(403);
		const semChave = await canais(post("/api/admin/canais", {}));
		expect(semChave.status).toBe(400);
		const ok = await canais(
			post(
				"/api/admin/canais",
				{
					groupId: 1,
					channel: 2,
					enabled: true,
					maintenance: false,
					note: "nota",
				},
				{ "idempotency-key": "chave-123", "x-mfa-code": "123456" },
			),
		);
		expect(ok.status).toBe(200);
		expect(m.updateChannel).toHaveBeenCalledWith({
			personId: "7",
			groupId: 1,
			channel: 2,
			enabled: true,
			maintenance: false,
			note: "nota",
			idempotencyKey: "chave-123",
		});
		m.updateChannel.mockRejectedValueOnce(new Erro("sem_mudanca", "x", 409));
		const erro = await canais(
			post("/api/admin/canais", {}, { "idempotency-key": "chave-123" }),
		);
		expect(erro.status).toBe(409);
	});

	it("conteúdo despacha notícia, guia e launcher", async () => {
		m.getSession.mockResolvedValueOnce(null);
		expect((await conteudo(post("/api/admin/conteudo", {}))).status).toBe(401);
		expect(
			(
				await conteudo(
					post("/api/admin/conteudo", {}, { origin: "http://outro.test" }),
				)
			).status,
		).toBe(403);
		m.requireStaff.mockRejectedValueOnce(new Erro("sem_permissao", "x", 403));
		expect((await conteudo(post("/api/admin/conteudo", {}))).status).toBe(403);
		const noticia = await conteudo(
			post(
				"/api/admin/conteudo",
				{ action: "noticia", id: "1", publish: true },
				{ "x-mfa-code": "123456" },
			),
		);
		expect(noticia.status).toBe(200);
		expect(m.setNewsStatus).toHaveBeenCalledWith("1", true);
		const guia = await conteudo(
			post("/api/admin/conteudo", { action: "guia", id: "2", publish: false }),
		);
		expect(guia.status).toBe(200);
		expect(m.setGuideStatus).toHaveBeenCalledWith("2", false);
		const launcher = await conteudo(
			post("/api/admin/conteudo", {
				action: "launcher",
				channel: "beta",
				version: "1.0.0",
				manifestUrl: "https://x.test/m",
				manifestSha256: "a".repeat(64),
				notesMd: "notas",
			}),
		);
		expect(launcher.status).toBe(201);
		expect(m.publishRelease).toHaveBeenCalledWith(
			expect.objectContaining({ channel: "beta", personId: "7" }),
		);
		await conteudo(
			post("/api/admin/conteudo", {
				action: "launcher",
				channel: "stable",
				version: "1.0.0",
				manifestUrl: "https://x.test/m",
				manifestSha256: "a".repeat(64),
			}),
		);
		expect(m.publishRelease).toHaveBeenLastCalledWith(
			expect.objectContaining({ channel: "stable", notesMd: "" }),
		);
		const desconhecida = await conteudo(
			post("/api/admin/conteudo", { action: "outra" }),
		);
		expect(desconhecida.status).toBe(400);
		m.setNewsStatus.mockRejectedValueOnce(new Erro("id_invalido", "x", 400));
		expect(
			(
				await conteudo(
					post("/api/admin/conteudo", { action: "noticia", id: "x" }),
				)
			).status,
		).toBe(400);
	});
});
