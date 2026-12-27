import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const m = vi.hoisted(() => ({
	authenticate: vi.fn(),
	registerPerson: vi.fn(),
	requestPasswordReset: vi.fn(),
	resetPassword: vi.fn(),
	verifyEmail: vi.fn(),
	createSession: vi.fn(),
	revokeCurrentSession: vi.fn(),
	chamar: vi.fn(),
}));

vi.mock("@/auth/auth", () => ({
	authenticate: (...a: unknown[]) => m.authenticate(...a),
	registerPerson: (...a: unknown[]) => m.registerPerson(...a),
	requestPasswordReset: (...a: unknown[]) => m.requestPasswordReset(...a),
	resetPassword: (...a: unknown[]) => m.resetPassword(...a),
	verifyEmail: (...a: unknown[]) => m.verifyEmail(...a),
}));
vi.mock("@/auth/session", () => ({
	createSession: (...a: unknown[]) => m.createSession(...a),
	revokeCurrentSession: (...a: unknown[]) => m.revokeCurrentSession(...a),
}));
vi.mock("@/adaptadores/saida/gateway/portal", () => ({
	chamar: (...a: unknown[]) => m.chamar(...a),
}));

import { DomainError } from "@/dominio/erro";

import { GET as healthGet } from "../../src/app/api/health/route";
import { POST as login } from "../../src/app/api/auth/login/route";
import { POST as logout } from "../../src/app/api/auth/logout/route";
import { POST as recover } from "../../src/app/api/auth/recover/route";
import { POST as register } from "../../src/app/api/auth/register/route";
import { POST as reset } from "../../src/app/api/auth/reset/route";
import { POST as verify } from "../../src/app/api/auth/verify/route";

beforeEach(() => {
	vi.clearAllMocks();
	m.authenticate.mockResolvedValue({
		ok: true,
		person: { id: "7", email: "p@example.test" },
	});
	m.registerPerson.mockResolvedValue({
		personId: "7",
		verificationToken: "token-verificacao",
	});
	m.requestPasswordReset.mockResolvedValue("token-reset");
	m.resetPassword.mockResolvedValue(true);
	m.verifyEmail.mockResolvedValue(true);
	m.createSession.mockResolvedValue(undefined);
	m.revokeCurrentSession.mockResolvedValue(undefined);
	m.chamar.mockResolvedValue({ status: 200, json: {} });
	Reflect.deleteProperty(process.env, "NODE_ENV");
});

afterEach(() => {
	Reflect.deleteProperty(process.env, "NODE_ENV");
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

describe("rotas de autenticação", () => {
	it("login valida corpo, traduz recusas e cria sessão", async () => {
		expect((await login(post("/api/auth/login", "x"))).status).toBe(422);
		expect(
			(await login(post("/api/auth/login", { email: "x", password: "curta" })))
				.status,
		).toBe(422);

		m.authenticate.mockResolvedValueOnce({ ok: true, person: { id: "7" } });
		const ok = await login(
			post(
				"/api/auth/login",
				{ email: "P@Example.Test", password: "senha-de-teste" },
				{ "x-forwarded-for": "127.0.0.1", "user-agent": "nav" },
			),
		);
		expect(ok.status).toBe(200);
		expect(await corpo(ok)).toEqual({ ok: true, redirect: "/conta" });
		expect(m.createSession).toHaveBeenCalledWith("7", "127.0.0.1", "nav");

		m.authenticate.mockResolvedValueOnce({ ok: false, reason: "pending" });
		const pendente = await login(
			post("/api/auth/login", { email: "a@b.co", password: "x" }),
		);
		expect(pendente.status).toBe(403);
		expect((await corpo(pendente)).code).toBe("pending");

		m.authenticate.mockResolvedValueOnce({ ok: false, reason: "locked" });
		expect(
			(await login(post("/api/auth/login", { email: "a@b.co", password: "x" })))
				.status,
		).toBe(429);

		m.authenticate.mockResolvedValueOnce({ ok: false, reason: "invalid" });
		const invalido = await login(
			post("/api/auth/login", { email: "a@b.co", password: "x" }),
		);
		expect(invalido.status).toBe(401);
		expect((await corpo(invalido)).error).toBe("e-mail ou senha inválidos");

		const spy = vi.spyOn(console, "error").mockImplementation(() => {});
		m.authenticate.mockRejectedValueOnce(new Error("falha"));
		expect(
			(await login(post("/api/auth/login", { email: "a@b.co", password: "x" })))
				.status,
		).toBe(503);
		spy.mockRestore();
	});

	it("cadastro responde 201, oculta token em produção e traduz conflito e falha", async () => {
		expect((await register(post("/api/auth/register", "x"))).status).toBe(422);
		const base = {
			email: "Pessoa@Example.Test",
			password: "123456789012",
			displayName: "Pessoa",
			acceptTerms: true,
			acceptPrivacy: true,
		};
		const criado = await register(post("/api/auth/register", base));
		expect(criado.status).toBe(201);
		expect((await corpo(criado)).verificationToken).toBe("token-verificacao");
		expect(m.registerPerson).toHaveBeenCalledWith(
			expect.objectContaining({ email: "pessoa@example.test" }),
		);

		Reflect.set(process.env, "NODE_ENV", "production");
		const prod = await register(post("/api/auth/register", base));
		expect(prod.status).toBe(201);
		expect((await corpo(prod)).verificationToken).toBeUndefined();
		Reflect.set(process.env, "NODE_ENV", "test");

		m.registerPerson.mockRejectedValueOnce(
			new DomainError("email_em_uso", "x", 409),
		);
		const conflito = await register(post("/api/auth/register", base));
		expect(conflito.status).toBe(409);

		const spy = vi.spyOn(console, "error").mockImplementation(() => {});
		m.registerPerson.mockRejectedValueOnce(new Error("falha"));
		expect((await register(post("/api/auth/register", base))).status).toBe(503);
		spy.mockRestore();
	});

	it("recuperação valida e esconde token em produção ou em falha", async () => {
		expect((await recover(post("/api/auth/recover", "x"))).status).toBe(422);
		const ok = await recover(
			post("/api/auth/recover", { email: "pessoa@example.test" }),
		);
		expect(ok.status).toBe(202);
		expect((await corpo(ok)).resetToken).toBe("token-reset");

		Reflect.set(process.env, "NODE_ENV", "production");
		const prod = await recover(
			post("/api/auth/recover", { email: "pessoa@example.test" }),
		);
		expect(prod.status).toBe(202);
		expect((await corpo(prod)).resetToken).toBeUndefined();
		Reflect.deleteProperty(process.env, "NODE_ENV");

		m.requestPasswordReset.mockResolvedValueOnce(null);
		expect(
			(
				await recover(
					post("/api/auth/recover", { email: "pessoa@example.test" }),
				)
			).status,
		).toBe(202);

		const spy = vi.spyOn(console, "error").mockImplementation(() => {});
		m.requestPasswordReset.mockRejectedValueOnce(new Error("falha"));
		const falha = await recover(
			post("/api/auth/recover", { email: "pessoa@example.test" }),
		);
		expect(falha.status).toBe(202);
		expect((await corpo(falha)).resetToken).toBeUndefined();
		spy.mockRestore();
	});

	it("redefinição e verificação validam token e respondem sucesso, recusa e falha", async () => {
		const token = "a".repeat(43);
		expect((await reset(post("/api/auth/reset", "x"))).status).toBe(422);
		const redefinido = await reset(
			post("/api/auth/reset", { token, password: "123456789012" }),
		);
		expect(redefinido.status).toBe(200);
		m.resetPassword.mockResolvedValueOnce(false);
		expect(
			(
				await reset(
					post("/api/auth/reset", { token, password: "123456789012" }),
				)
			).status,
		).toBe(400);
		const spy = vi.spyOn(console, "error").mockImplementation(() => {});
		m.resetPassword.mockRejectedValueOnce(new Error("falha"));
		expect(
			(
				await reset(
					post("/api/auth/reset", { token, password: "123456789012" }),
				)
			).status,
		).toBe(503);
		spy.mockRestore();

		expect((await verify(post("/api/auth/verify", "x"))).status).toBe(422);
		expect((await verify(post("/api/auth/verify", { token }))).status).toBe(
			200,
		);
		m.verifyEmail.mockResolvedValueOnce(false);
		expect((await verify(post("/api/auth/verify", { token }))).status).toBe(
			400,
		);
		const spy2 = vi.spyOn(console, "error").mockImplementation(() => {});
		m.verifyEmail.mockRejectedValueOnce(new Error("falha"));
		expect((await verify(post("/api/auth/verify", { token }))).status).toBe(
			503,
		);
		spy2.mockRestore();
	});

	it("logout e health respondem conforme o serviço", async () => {
		const saiu = await logout();
		expect(saiu.status).toBe(200);
		const spy = vi.spyOn(console, "error").mockImplementation(() => {});
		m.revokeCurrentSession.mockRejectedValueOnce(new Error("falha"));
		expect((await logout()).status).toBe(503);
		spy.mockRestore();

		const pronto = await healthGet();
		expect(pronto.status).toBe(200);
		m.chamar.mockResolvedValueOnce({ status: 503, json: {} });
		expect((await healthGet()).status).toBe(503);
		m.chamar.mockRejectedValueOnce(new Error("fora"));
		expect((await healthGet()).status).toBe(503);
	});
});
