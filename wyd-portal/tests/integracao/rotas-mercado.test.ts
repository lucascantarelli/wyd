import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const m = vi.hoisted(() => ({
	getSession: vi.fn(),
	requireStaff: vi.fn(),
	confirmStaffMfa: vi.fn(),
	accountForPerson: vi.fn(),
	listMarket: vi.fn(),
	createListing: vi.fn(),
	buy: vi.fn(),
	bid: vi.fn(),
	review: vi.fn(),
	hideReview: vi.fn(),
	openDispute: vi.fn(),
	decideDispute: vi.fn(),
	notifications: vi.fn(),
	markNotificationsRead: vi.fn(),
	closeExpired: vi.fn(),
}));

vi.mock("@/auth/session", () => ({
	getSession: (...a: unknown[]) => m.getSession(...a),
}));
vi.mock("@/auth/staff", () => ({
	requireStaff: (...a: unknown[]) => m.requireStaff(...a),
	confirmStaffMfa: (...a: unknown[]) => m.confirmStaffMfa(...a),
}));
vi.mock("@/aplicacao/caso_de_uso/conta", () => ({
	accountForPerson: (...a: unknown[]) => m.accountForPerson(...a),
}));
vi.mock("@/aplicacao/caso_de_uso/mercado", () => ({
	listMarket: (...a: unknown[]) => m.listMarket(...a),
	createListing: (...a: unknown[]) => m.createListing(...a),
	buy: (...a: unknown[]) => m.buy(...a),
	bid: (...a: unknown[]) => m.bid(...a),
	review: (...a: unknown[]) => m.review(...a),
	hideReview: (...a: unknown[]) => m.hideReview(...a),
	openDispute: (...a: unknown[]) => m.openDispute(...a),
	decideDispute: (...a: unknown[]) => m.decideDispute(...a),
	notifications: (...a: unknown[]) => m.notifications(...a),
	markNotificationsRead: (...a: unknown[]) => m.markNotificationsRead(...a),
	closeExpired: (...a: unknown[]) => m.closeExpired(...a),
}));

import { DomainError } from "@/dominio/erro";

import { POST as fechar } from "../../src/app/api/mercado/fechar/route";
import {
	POST as anunciosPost,
	GET as anunciosGet,
} from "../../src/app/api/mercado/anuncios/route";
import { POST as comprar } from "../../src/app/api/mercado/anuncios/[id]/comprar/route";
import { POST as lance } from "../../src/app/api/mercado/anuncios/[id]/lance/route";
import { POST as ocultar } from "../../src/app/api/mercado/avaliacoes/[id]/ocultar/route";
import { POST as avaliacoes } from "../../src/app/api/mercado/avaliacoes/route";
import { POST as decidir } from "../../src/app/api/mercado/disputas/[id]/decidir/route";
import { POST as disputas } from "../../src/app/api/mercado/disputas/route";
import {
	GET as notificacoesGet,
	POST as notificacoesPost,
} from "../../src/app/api/mercado/notificacoes/route";

const sessao = {
	personId: "7",
	email: "p@example.test",
	role: "member",
	displayName: "Pessoa",
	expiresAt: new Date(),
};

beforeEach(() => {
	vi.clearAllMocks();
	m.getSession.mockResolvedValue(sessao);
	m.requireStaff.mockResolvedValue(undefined);
	m.confirmStaffMfa.mockResolvedValue(undefined);
	m.accountForPerson.mockResolvedValue("55");
	m.listMarket.mockResolvedValue([]);
	m.createListing.mockResolvedValue({ id: "10", reused: false });
	m.buy.mockResolvedValue({ transactionId: "4" });
	m.bid.mockResolvedValue({ bidId: "2" });
	m.review.mockResolvedValue({ id: "8" });
	m.hideReview.mockResolvedValue({ changed: true });
	m.openDispute.mockResolvedValue({ id: "20" });
	m.decideDispute.mockResolvedValue({ state: "resolvida_comprador" });
	m.notifications.mockResolvedValue({ items: [], unread: 0 });
	m.markNotificationsRead.mockResolvedValue(2);
	m.closeExpired.mockResolvedValue({ closed: 0 });
	delete process.env.MARKET_JOB_TOKEN;
});

afterEach(() => {
	delete process.env.MARKET_JOB_TOKEN;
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

const params = (id: string) => ({ params: Promise.resolve({ id }) });

describe("rotas do mercado", () => {
	it("lista e cria anúncios", async () => {
		expect(
			(
				await anunciosGet(
					new Request("http://localhost:3000/api/mercado/anuncios"),
				)
			).status,
		).toBe(200);
		expect(m.listMarket).toHaveBeenCalledWith({
			kind: undefined,
			q: undefined,
			sort: undefined,
		});
		await anunciosGet(
			new Request(
				"http://localhost:3000/api/mercado/anuncios?kind=leilao&q=espada&sort=preco",
			),
		);
		expect(m.listMarket).toHaveBeenLastCalledWith({
			kind: "leilao",
			q: "espada",
			sort: "preco",
		});
		m.listMarket.mockRejectedValueOnce(new DomainError("x", "erro", 400));
		expect(
			(
				await anunciosGet(
					new Request("http://localhost:3000/api/mercado/anuncios"),
				)
			).status,
		).toBe(400);

		expect(
			(
				await anunciosPost(
					post("/api/mercado/anuncios", {}, { origin: "http://outro.test" }),
				)
			).status,
		).toBe(403);
		m.getSession.mockResolvedValueOnce(null);
		expect((await anunciosPost(post("/api/mercado/anuncios", {}))).status).toBe(
			401,
		);
		const criado = await anunciosPost(
			post(
				"/api/mercado/anuncios",
				{
					accountId: "55",
					characterId: "9",
					slot: 5,
					itemIndex: 100,
					qty: 2,
					price: 100,
					kind: "leilao",
					endsAt: "2999-01-01T00:00:00.000Z",
					buyoutPrice: 200,
				},
				{ "idempotency-key": "chave-123" },
			),
		);
		expect(criado.status).toBe(201);
		expect(m.accountForPerson).toHaveBeenCalledWith("7", "55");
		expect(m.createListing).toHaveBeenCalledWith({
			accountId: "55",
			characterId: "9",
			slot: 5,
			itemIndex: 100,
			qty: 2,
			price: 100,
			kind: "leilao",
			endsAt: "2999-01-01T00:00:00.000Z",
			buyoutPrice: 200,
			idempotencyKey: "chave-123",
		});
		m.createListing.mockResolvedValueOnce({ id: "10", reused: true });
		const repetido = await anunciosPost(
			post("/api/mercado/anuncios", { kind: "venda", price: 10, qty: 1 }),
		);
		expect(repetido.status).toBe(200);
		expect(m.createListing).toHaveBeenLastCalledWith(
			expect.objectContaining({
				qty: 1,
				kind: "venda",
				endsAt: null,
				buyoutPrice: null,
			}),
		);
		m.createListing.mockRejectedValueOnce(
			new DomainError("preco_invalido", "x", 400),
		);
		expect((await anunciosPost(post("/api/mercado/anuncios", {}))).status).toBe(
			400,
		);
	});

	it("compra e lance usam o id da rota e a conta da sessão", async () => {
		m.getSession.mockResolvedValueOnce(null);
		expect(
			(
				await comprar(
					post("/api/mercado/anuncios/10/comprar", {}),
					params("10"),
				)
			).status,
		).toBe(401);
		expect(
			(
				await comprar(
					post(
						"/api/mercado/anuncios/10/comprar",
						{},
						{ origin: "http://outro.test" },
					),
					params("10"),
				)
			).status,
		).toBe(403);
		const compra = await comprar(
			post(
				"/api/mercado/anuncios/10/comprar",
				{ characterId: "9", accountId: "55" },
				{ "idempotency-key": "chave-123" },
			),
			params("10"),
		);
		expect(compra.status).toBe(200);
		expect(m.buy).toHaveBeenCalledWith({
			accountId: "55",
			listingId: "10",
			characterId: "9",
			idempotencyKey: "chave-123",
		});

		const lanceRes = await lance(
			post(
				"/api/mercado/anuncios/10/lance",
				{ amount: 150, accountId: "55" },
				{ "idempotency-key": "chave-123" },
			),
			params("10"),
		);
		expect(lanceRes.status).toBe(201);
		expect(m.bid).toHaveBeenCalledWith({
			accountId: "55",
			listingId: "10",
			amount: 150,
			idempotencyKey: "chave-123",
		});
		m.bid.mockRejectedValueOnce(new DomainError("lance_invalido", "x", 400));
		expect(
			(
				await lance(
					post("/api/mercado/anuncios/10/lance", { amount: 0 }),
					params("10"),
				)
			).status,
		).toBe(400);
	});

	it("avaliações e disputas aplicam staff e validações", async () => {
		m.getSession.mockResolvedValueOnce(null);
		expect((await avaliacoes(post("/api/mercado/avaliacoes", {}))).status).toBe(
			401,
		);
		const avaliacao = await avaliacoes(
			post("/api/mercado/avaliacoes", {
				transactionId: "4",
				rating: 5,
				comment: "bom",
				accountId: "55",
			}),
		);
		expect(avaliacao.status).toBe(201);
		expect(m.review).toHaveBeenCalledWith(
			expect.objectContaining({ accountId: "55", rating: 5 }),
		);
		m.review.mockRejectedValueOnce(new DomainError("nota_invalida", "x", 400));
		expect((await avaliacoes(post("/api/mercado/avaliacoes", {}))).status).toBe(
			400,
		);

		m.requireStaff.mockRejectedValueOnce(
			new DomainError("sem_permissao", "x", 403),
		);
		expect(
			(
				await ocultar(
					post("/api/mercado/avaliacoes/8/ocultar", { hidden: true }),
					params("8"),
				)
			).status,
		).toBe(403);
		const oculto = await ocultar(
			post("/api/mercado/avaliacoes/8/ocultar", { hidden: false }),
			params("8"),
		);
		expect(oculto.status).toBe(200);
		expect(m.hideReview).toHaveBeenCalledWith("8", false);
		await ocultar(post("/api/mercado/avaliacoes/8/ocultar", {}), params("8"));
		expect(m.hideReview).toHaveBeenLastCalledWith("8", true);

		const aberta = await disputas(
			post("/api/mercado/disputas", {
				transactionId: "4",
				reasonCode: "outro",
				description: "descrição longa",
			}),
		);
		expect(aberta.status).toBe(201);
		expect(m.openDispute).toHaveBeenCalledWith(
			expect.objectContaining({ accountId: "55", reasonCode: "outro" }),
		);
		m.openDispute.mockRejectedValueOnce(new DomainError("x", "erro", 400));
		expect((await disputas(post("/api/mercado/disputas", {}))).status).toBe(
			400,
		);

		m.requireStaff.mockRejectedValueOnce(
			new DomainError("sem_permissao", "x", 403),
		);
		expect(
			(
				await decidir(
					post("/api/mercado/disputas/20/decidir", {
						resolution: "resolvida_comprador",
					}),
					params("20"),
				)
			).status,
		).toBe(403);
		const decidida = await decidir(
			post("/api/mercado/disputas/20/decidir", {
				resolution: "resolvida_vendedor",
			}),
			params("20"),
		);
		expect(decidida.status).toBe(200);
		expect(m.decideDispute).toHaveBeenCalledWith({
			personId: "7",
			disputeId: "20",
			resolution: "resolvida_vendedor",
		});
		m.decideDispute.mockRejectedValueOnce(new DomainError("x", "erro", 400));
		expect(
			(
				await decidir(
					post("/api/mercado/disputas/20/decidir", {}),
					params("20"),
				)
			).status,
		).toBe(400);
	});

	it("fechamento exige token do job e notificações exigem sessão", async () => {
		expect((await fechar(post("/api/mercado/fechar", {}))).status).toBe(401);
		process.env.MARKET_JOB_TOKEN = "segredo-job";
		expect(
			(
				await fechar(
					post("/api/mercado/fechar", {}, { authorization: "Bearer errado" }),
				)
			).status,
		).toBe(401);
		const fechado = await fechar(
			post("/api/mercado/fechar", {}, { authorization: "Bearer segredo-job" }),
		);
		expect(fechado.status).toBe(200);
		expect(m.closeExpired).toHaveBeenCalled();
		m.closeExpired.mockRejectedValueOnce(new DomainError("x", "erro", 400));
		expect(
			(
				await fechar(
					post(
						"/api/mercado/fechar",
						{},
						{ authorization: "Bearer segredo-job" },
					),
				)
			).status,
		).toBe(400);

		m.getSession.mockResolvedValueOnce(null);
		expect((await notificacoesGet()).status).toBe(401);
		expect((await notificacoesGet()).status).toBe(200);
		m.notifications.mockRejectedValueOnce(new DomainError("x", "erro", 400));
		expect((await notificacoesGet()).status).toBe(400);

		expect(
			(
				await notificacoesPost(
					post(
						"/api/mercado/notificacoes",
						{},
						{ origin: "http://outro.test" },
					),
				)
			).status,
		).toBe(403);
		m.getSession.mockResolvedValueOnce(null);
		expect(
			(await notificacoesPost(post("/api/mercado/notificacoes", {}))).status,
		).toBe(401);
		const lidas = await notificacoesPost(post("/api/mercado/notificacoes", {}));
		expect(await lidas.json()).toEqual({ read: 2 });
		m.markNotificationsRead.mockRejectedValueOnce(
			new DomainError("x", "erro", 400),
		);
		expect(
			(await notificacoesPost(post("/api/mercado/notificacoes", {}))).status,
		).toBe(400);
	});
});
