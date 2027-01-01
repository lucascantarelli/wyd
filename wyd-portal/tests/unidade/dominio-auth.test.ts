import { createHash } from "node:crypto";

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const m = vi.hoisted(() => {
	const store = new Map<string, { value: string }>();
	return {
		store,
		cookiesGet: vi.fn(),
		cookiesSet: vi.fn(),
		cookiesDelete: vi.fn(),
		redirect: vi.fn((url: string): never => {
			throw new Error(`redirect:${url}`);
		}),
		pedir: vi.fn(),
		chamar: vi.fn(),
		criarRemota: vi.fn(),
		lerRemota: vi.fn(),
		revogarRemota: vi.fn(),
		hashPassword: vi.fn(async (p: string) => `hash:${p}`),
		verifyPassword: vi.fn(async (h: string, p: string) => h === `hash:${p}`),
		burnCheck: vi.fn(async (_senha: string) => {}),
	};
});

vi.mock("next/headers", () => ({
	cookies: async () => ({
		get: (nome: string) => m.store.get(nome),
		set: (opcao: { name: string; value: string }) => {
			m.cookiesSet(opcao);
			m.store.set(opcao.name, { value: opcao.value });
		},
		delete: (nome: string) => {
			m.cookiesDelete(nome);
			m.store.delete(nome);
		},
	}),
}));
vi.mock("next/navigation", () => ({ redirect: m.redirect }));
vi.mock("@/adaptadores/saida/gateway/portal", () => ({
	pedir: (...args: unknown[]) => m.pedir(...args),
	chamar: (...args: unknown[]) => m.chamar(...args),
}));
vi.mock("@/adaptadores/saida/gateway/sessoes", () => ({
	criarSessaoRemota: (...args: unknown[]) => m.criarRemota(...args),
	lerSessaoRemota: (...args: unknown[]) => m.lerRemota(...args),
	revogarSessaoRemota: (...args: unknown[]) => m.revogarRemota(...args),
}));
vi.mock("@/auth/password", () => ({
	hashPassword: (...args: unknown[]) => m.hashPassword(...(args as [string])),
	verifyPassword: (...args: unknown[]) =>
		m.verifyPassword(...(args as [string, string])),
	burnPasswordCheck: (...args: unknown[]) => m.burnCheck(...(args as [string])),
}));

import { jwtVerify, SignJWT } from "jose";

import { DomainError } from "@/dominio/erro";

const envSalvo: Record<string, string | undefined> = {};
const VARIAVEIS = [
	"SESSION_SECRET",
	"TERMS_VERSION",
	"NODE_ENV",
	"MFA_KEY",
	"MFA_ALLOW_REPLAY",
];

beforeEach(() => {
	for (const nome of VARIAVEIS) envSalvo[nome] = process.env[nome];
	for (const nome of VARIAVEIS) delete process.env[nome];
	process.env.SESSION_SECRET = "segredo-de-teste-com-mais-de-32-caracteres";
	process.env.TERMS_VERSION = "2026-12-03";
	m.store.clear();
	vi.clearAllMocks();
});

afterEach(() => {
	for (const nome of VARIAVEIS) {
		const valor = envSalvo[nome];
		if (valor === undefined) delete process.env[nome];
		else process.env[nome] = valor;
	}
});

function erroDe(promessa: Promise<unknown>): Promise<DomainError> {
	return promessa.then(
		() => {
			throw new Error("esperava DomainError");
		},
		(erro: unknown) => {
			expect(erro).toBeInstanceOf(DomainError);
			return erro as DomainError;
		},
	);
}

const HEX64 = "a".repeat(64);

describe("domínio puro", () => {
	it("formata classe, tipo de anúncio, crédito, data e notificação", async () => {
		const classe = await import("@/dominio/classe");
		expect(classe.nomeDaClasse(0)).toBe("TransKnight");
		expect(classe.nomeDaClasse("1")).toBe("Foema");
		expect(classe.nomeDaClasse(2)).toBe("BeastMaster");
		expect(classe.nomeDaClasse(3)).toBe("Huntress");
		expect(classe.nomeDaClasse(4)).toBe("—");
		expect(classe.nomeDaClasse("x")).toBe("—");
		expect(classe.nomeDaClasse(undefined)).toBe("—");

		const mercado = await import("@/dominio/mercado");
		expect(mercado.money(1234.5)).toBe(
			new Intl.NumberFormat("pt-BR").format(1234.5),
		);
		expect(mercado.money("10")).toBe("10");
		expect(mercado.dataHora(null)).toBe("—");
		expect(mercado.dataHora(undefined)).toBe("—");
		expect(mercado.dataHora("2026-12-13T12:00:00.000Z")).toBe(
			new Date("2026-12-13T12:00:00.000Z").toLocaleString("pt-BR"),
		);
		expect(mercado.dataHora(new Date("2026-12-13T12:00:00.000Z"))).toContain(
			"2026",
		);
		expect(
			mercado.textoNotificacao({
				kind: "lance_recebido",
				item_name: " Espada ",
			}),
		).toBe("Lance recebido: Espada");
		expect(mercado.textoNotificacao({ kind: "vendido", amount: "1500" })).toBe(
			"Você vendeu o item: 1.500 créditos",
		);
		expect(mercado.textoNotificacao({ kind: "expirado" })).toBe(
			"Leilão expirado",
		);
		expect(mercado.textoNotificacao({ kind: "outro" })).toBe("outro");
		expect(mercado.tipoAnuncio("leilao")).toBe("Leilão");
		expect(mercado.tipoAnuncio("venda")).toBe("Venda direta");
		expect(mercado.tipoAnuncio("outro")).toBe("outro");

		const admin = await import("@/dominio/admin");
		expect(admin.notaValida("abc")).toBe(true);
		expect(admin.notaValida(" ab ")).toBe(false);
		expect(admin.idempotencyKeyValida("x")).toBe(true);
		expect(admin.idempotencyKeyValida("  ")).toBe(false);
		expect(
			admin.canalSemMudanca(
				{ enabled: true, maintenance: false },
				{ enabled: true, maintenance: false },
			),
		).toBe(true);
		expect(
			admin.canalSemMudanca(
				{ enabled: true, maintenance: false },
				{ enabled: false, maintenance: false },
			),
		).toBe(false);

		const cms = await import("@/dominio/cms");
		expect(cms.idValido("123")).toBe(true);
		expect(cms.idValido("12x")).toBe(false);
		expect(cms.canalLauncherValido("stable")).toBe(true);
		expect(cms.canalLauncherValido("beta")).toBe(true);
		expect(cms.canalLauncherValido("alpha")).toBe(false);
		expect(cms.versaoSemverValida("1.2.3")).toBe(true);
		expect(cms.versaoSemverValida("1.2.3-beta.1")).toBe(true);
		expect(cms.versaoSemverValida("v1")).toBe(false);
		expect(cms.manifestoHttpsValido("https://exemplo.test/m.json")).toBe(true);
		expect(cms.manifestoHttpsValido("http://exemplo.test/m.json")).toBe(false);
		expect(cms.hashSha256Valido(HEX64)).toBe(true);
		expect(cms.hashSha256Valido("abc")).toBe(false);

		const conta = await import("@/dominio/conta");
		expect(
			conta
				.charactersOf([
					{
						id: "1",
						slot: 1,
						login: "login",
						status: "active",
						role: "player",
						createdAt: new Date(0),
						characters: [{ id: "10", name: "A", level: 2, class: 0 }],
					},
					{
						id: "2",
						slot: 2,
						login: "login2",
						status: "active",
						role: "player",
						createdAt: new Date(0),
						characters: [{ id: "11", name: "B", level: 3, class: 1 }],
					},
				])
				.map((c) => c.id),
		).toEqual(["10", "11"]);
		expect(conta.loginValido(" ab_1 ")).toBe(true);
		expect(conta.loginValido("ab")).toBe(false);
		expect(conta.senhaValida("12345678")).toBe(true);
		expect(conta.senhaValida("1234567")).toBe(false);
		expect(conta.pinValido("1234")).toBe(true);
		expect(conta.pinValido("12a4")).toBe(false);

		const erro = await import("@/dominio/erro");
		expect(erro.afirmar(true, "x", "não lança")).toBeUndefined();
		const domain = await erroDe(
			Promise.resolve().then(() => erro.afirmar(false, "x", "falhou", 409)),
		);
		expect(domain.status).toBe(409);
		const direto = new DomainError("c", "m");
		expect(direto.status).toBe(400);
		expect(direto.causa).toBeUndefined();
	});

	it("filtra, ordena e monta linhas da armaria", async () => {
		const d = await import("@/dominio/armaria-filtro");
		const base = (
			over: Partial<import("@/dominio/armaria").EquipmentItem>,
		) => ({
			slot: 0,
			item_index: 1,
			qty: 1,
			refine: 0,
			ancient: false,
			gem_effect: 0,
			gem_value: 0,
			flags: 0,
			name: "Espada",
			kind_slug: "arma",
			grade: 1,
			effect_names: [],
			effect_labels: [],
			stat_source: "seed",
			...over,
		});
		const eq = [
			base({ slot: 5, name: "Espada Longa", refine: 2, grade: 2 }),
			base({ slot: 0, name: "Capacete", refine: 5, grade: 1 }),
			base({ slot: 15, name: "Acessório Mágico", refine: 0, grade: null }),
		];
		expect(d.semAcento("Acessório Ção")).toBe("acessorio cao");
		expect(d.SLOT_GROUPS.acessorio?.slots).toContain(14);
		expect(d.SLOT_GROUPS.especial?.slots).toEqual([15]);
		expect(d.normalizeFilter()).toEqual({
			grupo: undefined,
			termo: "",
			slot: undefined,
			grau: undefined,
		});
		expect(d.normalizeFilter("arma", "  Espada ", "5", "2")).toEqual({
			grupo: "arma",
			termo: "espada",
			slot: 5,
			grau: 2,
		});
		expect(d.normalizeFilter("nada", "", "99", "-1")).toEqual({
			grupo: undefined,
			termo: "",
			slot: undefined,
			grau: undefined,
		});
		expect(d.normalizeFilter("arma", "x", "abc", "abc").slot).toBeUndefined();
		expect(d.normalizeFilter("arma", "x", "1", "abc").grau).toBeUndefined();
		expect(d.normalizeFilter("arma", "x", "1", "0").grau).toBe(0);
		expect(d.filterEquipment(eq, { termo: "" }).length).toBe(3);
		expect(
			d.filterEquipment(eq, {
				grupo: "arma",
				termo: "espada",
				slot: 5,
				grau: 2,
			}).length,
		).toBe(1);
		expect(
			d.filterEquipment(eq, { termo: "acessorio" }).map((i) => i.slot),
		).toEqual([15]);
		expect(
			d
				.filterEquipment(eq, { grupo: "armadura", termo: "" })
				.map((i) => i.slot),
		).toEqual([0]);
		expect(
			d.filterEquipment(eq, { termo: "", grau: 1 }).map((i) => i.slot),
		).toEqual([0]);
		expect(
			d.filterEquipment([base({ name: null })], { termo: "abc" }).length,
		).toBe(0);
		expect(d.sortEquipment(eq).map((i) => i.slot)).toEqual([0, 5, 15]);
		expect(d.sortEquipment(eq, "nome").map((i) => i.slot)).toEqual([15, 0, 5]);
		expect(d.sortEquipment(eq, "refino").map((i) => i.slot)).toEqual([
			0, 5, 15,
		]);
		expect(
			d
				.sortEquipment(
					[base({ slot: 2, name: "B" }), base({ slot: 1, name: "B" })],
					"nome",
				)
				.map((i) => i.slot),
		).toEqual([1, 2]);
		const todas = d.equipmentRows(eq, undefined, false);
		expect(todas).toHaveLength(16);
		expect(todas[0]?.item?.name).toBe("Capacete");
		expect(todas[15]?.item?.name).toBe("Acessório Mágico");
		const porNome = d.equipmentRows(eq, "nome", false);
		expect(porNome.slice(0, 3).every((r) => r.item)).toBe(true);
		expect(porNome[15]?.slot).toBe(14);
		const porRefino = d.equipmentRows(eq, "refino", false);
		expect(porRefino[0]?.slot).toBe(0);
		expect(d.equipmentRows(eq, "nome", true)).toHaveLength(3);
		expect(d.grausDeEquipamento(eq)).toEqual([1, 2]);
		expect(d.grausDeEquipamento([base({ grade: null })])).toEqual([]);
		expect(d.hrefDoPerfil({})).toBe("?");
		expect(
			d.hrefDoPerfil({
				ordem: "nome",
				categoria: "arma",
				texto: "espada",
				slot: 5,
				grau: 2,
			}),
		).toBe("?ordem=nome&categoria=arma&texto=espada&slot=5&grau=2");
	});

	it("valida e formatar erros de formulário", async () => {
		const v = await import("@/auth/validation");
		const valido = v.esquemaCadastro.safeParse({
			email: " Pessoa@Example.Test ",
			password: "123456789012",
			displayName: " Nome ",
			acceptTerms: true,
			acceptPrivacy: true,
		});
		expect(valido.success).toBe(true);
		if (valido.success) {
			expect(valido.data.email).toBe("pessoa@example.test");
			expect(valido.data.displayName).toBe("Nome");
		}
		const invalido = v.esquemaCadastro.safeParse({
			email: "x",
			password: "curta",
			displayName: "a",
			acceptTerms: false,
			acceptPrivacy: false,
		});
		expect(invalido.success).toBe(false);
		if (!invalido.success) {
			const erros = v.errosDeCampo(invalido.error);
			expect(erros.some((e) => e.path === "email")).toBe(true);
			expect(erros.some((e) => e.path === "acceptTerms")).toBe(true);
		}
		const token = "a".repeat(43);
		expect(v.esquemaVerificacao.safeParse({ token }).success).toBe(true);
		expect(v.esquemaVerificacao.safeParse({ token: "curto" }).success).toBe(
			false,
		);
		expect(
			v.esquemaLogin.safeParse({
				email: "a@b.co",
				password: "x",
			}).success,
		).toBe(true);
		expect(
			v.esquemaLogin.safeParse({ email: "a@b.co", password: "" }).success,
		).toBe(false);
		expect(v.esquemaRecuperacao.safeParse({ email: "a@b.co" }).success).toBe(
			true,
		);
		expect(
			v.esquemaRedefinicao.safeParse({ token, password: "123456789012" })
				.success,
		).toBe(true);
	});

	it("lê variáveis de ambiente e segredo de sessão", async () => {
		const env = await import("@/infra/env");
		delete process.env.TERMS_VERSION;
		Reflect.deleteProperty(process.env, "NODE_ENV");
		expect(env.termsVersion()).toBe("2026-12-03");
		process.env.TERMS_VERSION = "v2";
		expect(env.termsVersion()).toBe("v2");
		expect(env.isProduction()).toBe(false);
		Reflect.set(process.env, "NODE_ENV", "production");
		expect(env.isProduction()).toBe(true);
		expect(env.requireEnv("SESSION_SECRET")).toContain("segredo");
		delete process.env.SESSION_SECRET;
		expect(() => env.requireEnv("SESSION_SECRET")).toThrow(
			"variável de ambiente ausente: SESSION_SECRET",
		);
		process.env.SESSION_SECRET = "curto";
		expect(() => env.sessionSecret()).toThrow("pelo menos 32");
		process.env.SESSION_SECRET = "x".repeat(32);
		expect(env.sessionSecret()).toBeInstanceOf(Uint8Array);
	});

	it("cria composição com leitura padrão", async () => {
		const { criarComposicao } = await import("@/bootstrap/composicao");
		const comp = criarComposicao();
		expect(typeof comp.leitura.homeStats).toBe("function");
	});
});

describe("TOTP, staff e sessão", () => {
	it("sela, abre e verifica TOTP com janela de um passo", async () => {
		const totp = await import("@/auth/totp");
		const segredo = "JBSWY3DPEHPK3PXP";
		process.env.MFA_KEY = HEX64;
		const selado = totp.sealTotpSecret(segredo);
		expect(totp.openTotpSecret(selado)).toBe(segredo);
		const codigo = totp.totpCode(segredo, 1_000_000);
		expect(codigo).toMatch(/^\d{6}$/);
		const atual = totp.totpCode(segredo);
		expect(totp.verifyTotp(segredo, atual)).not.toBeNull();
		expect(totp.verifyTotp(segredo, codigoInvalido(totp, segredo))).toBeNull();
		expect(() => totp.totpCode("111", 1)).toThrow("segredo TOTP inválido");
		expect(() => totp.openTotpSecret(Buffer.from("curto"))).toThrow();
		delete process.env.MFA_KEY;
		expect(() => totp.sealTotpSecret(segredo)).toThrow(
			"segundo fator não configurado",
		);
		process.env.MFA_KEY = "xyz";
		expect(() => totp.sealTotpSecret(segredo)).toThrow(
			"segundo fator não configurado",
		);
	});

	it("exige papel de staff e confirma TOTP sem replay", async () => {
		const staff = await import("@/auth/staff");
		await expect(staff.requireStaff("admin")).resolves.toBeUndefined();
		await expect(staff.requireStaff("moderator")).resolves.toBeUndefined();
		const semPapel = await erroDe(staff.requireStaff("member"));
		expect(semPapel.code).toBe("sem_permissao");
		expect(semPapel.status).toBe(403);

		expect((await erroDe(staff.confirmStaffMfa("7", null))).code).toBe(
			"mfa_obrigatorio",
		);
		expect((await erroDe(staff.confirmStaffMfa("7", "12345"))).code).toBe(
			"mfa_obrigatorio",
		);

		m.chamar.mockResolvedValueOnce({ status: 404, json: {} });
		expect((await erroDe(staff.confirmStaffMfa("7", "123456"))).code).toBe(
			"mfa_nao_inscrito",
		);
		m.chamar.mockResolvedValueOnce({ status: 500, json: {} });
		expect((await erroDe(staff.confirmStaffMfa("7", "123456"))).code).toBe(
			"gateway_recusou",
		);

		process.env.MFA_KEY = HEX64;
		const totp = await import("@/auth/totp");
		const segredo = "JBSWY3DPEHPK3PXP";
		const selado = totp.sealTotpSecret(segredo).toString("base64");
		const codigo = totp.totpCode(segredo, Math.floor(Date.now() / 30_000));
		m.chamar.mockResolvedValue({
			status: 200,
			json: {
				id: "12",
				secret_base64: selado,
				last_used_step: null,
			},
		});
		m.pedir.mockResolvedValue({});
		await staff.confirmStaffMfa("7", codigo);
		expect(m.pedir).toHaveBeenCalledWith(
			"PUT",
			"/portal-persons/7/authenticator/step",
			expect.objectContaining({ authenticator_id: 12 }),
		);

		m.chamar.mockResolvedValue({
			status: 200,
			json: {
				data: {
					id: 12,
					secret_base64: selado,
					last_used_step: String(Math.floor(Date.now() / 30_000)),
				},
			},
		});
		expect((await erroDe(staff.confirmStaffMfa("7", codigo))).code).toBe(
			"mfa_replay",
		);
		process.env.MFA_ALLOW_REPLAY = "1";
		await staff.confirmStaffMfa("7", codigo);
		process.env.MFA_ALLOW_REPLAY = "0";
		expect((await erroDe(staff.confirmStaffMfa("7", codigo))).code).toBe(
			"mfa_replay",
		);
		m.chamar.mockResolvedValue({
			status: 200,
			json: {
				id: "12",
				secret_base64: selado,
				last_used_step: null,
			},
		});
		expect(
			(await erroDe(staff.confirmStaffMfa("7", codigoInvalido(totp, segredo))))
				.code,
		).toBe("mfa_invalido");
		delete process.env.MFA_KEY;
	});

	it("cria sessão assinada e exige registro remoto vivo", async () => {
		const sessao = await import("@/auth/session");
		m.criarRemota.mockResolvedValue(undefined);
		await sessao.createSession("7", "127.0.0.1", "navegador");
		expect(m.criarRemota).toHaveBeenCalledTimes(1);
		const chamada = m.cookiesSet.mock.calls[0]?.[0] as {
			name: string;
			value: string;
			httpOnly: boolean;
		};
		expect(chamada.name).toBe("wyd_session");
		expect(chamada.httpOnly).toBe(true);
		const { payload } = await jwtVerify(
			chamada.value,
			new TextEncoder().encode(process.env.SESSION_SECRET),
		);
		expect(payload.sub).toBe("7");
		expect(typeof payload.jti).toBe("string");

		m.lerRemota.mockResolvedValue({
			personId: "7",
			email: "pessoa@example.test",
			role: "member",
			displayName: "Pessoa",
			expiresAt: new Date("2026-12-13T18:00:00.000Z"),
		});
		const lida = await sessao.getSession();
		expect(lida?.email).toBe("pessoa@example.test");
		expect(m.lerRemota).toHaveBeenCalledWith(
			createHash("sha256").update(String(payload.jti)).digest("hex"),
		);

		m.store.clear();
		expect(await sessao.getSession()).toBeNull();
		m.store.set(sessao.SESSION_COOKIE, { value: "token-invalido" });
		expect(await sessao.getSession()).toBeNull();
		const semSub = await new SignJWT({})
			.setProtectedHeader({ alg: "HS256" })
			.setExpirationTime("1h")
			.sign(new TextEncoder().encode(process.env.SESSION_SECRET));
		m.store.set(sessao.SESSION_COOKIE, { value: semSub });
		expect(await sessao.getSession()).toBeNull();

		m.store.set(sessao.SESSION_COOKIE, { value: chamada.value });
		m.lerRemota.mockResolvedValueOnce(null);
		expect(await sessao.getSession()).toBeNull();

		m.store.clear();
		let erroRedirect = "";
		try {
			await sessao.requireSession("/conta/x");
		} catch (erro) {
			erroRedirect = (erro as Error).message;
		}
		expect(erroRedirect).toBe("redirect:/login?next=%2Fconta%2Fx");

		m.store.set(sessao.SESSION_COOKIE, { value: chamada.value });
		m.lerRemota.mockResolvedValueOnce({
			personId: "7",
			email: "pessoa@example.test",
			role: "member",
			displayName: "Pessoa",
			expiresAt: new Date(),
		});
		expect((await sessao.requireSession())?.personId).toBe("7");

		m.revogarRemota.mockResolvedValue(undefined);
		await sessao.revokeCurrentSession();
		expect(m.revogarRemota).toHaveBeenCalledTimes(1);
		expect(m.cookiesDelete).toHaveBeenCalledWith(sessao.SESSION_COOKIE);

		m.store.clear();
		await sessao.revokeCurrentSession();
		expect(m.cookiesDelete).toHaveBeenCalledTimes(2);
	});
});

function codigoInvalido(
	totp: typeof import("@/auth/totp"),
	segredo: string,
): string {
	for (let n = 0; ; n += 1) {
		const codigo = String(n).padStart(6, "0");
		if (totp.verifyTotp(segredo, codigo) === null) return codigo;
	}
}

describe("fluxo de autenticação pelo gateway", () => {
	it("cadastra pessoa e traduz e-mail em uso", async () => {
		const auth = await import("@/auth/auth");
		m.pedir.mockResolvedValueOnce({ person_id: 42 });
		const criado = await auth.registerPerson({
			email: " Pessoa@Teste.BR ",
			password: "senha-de-teste-123",
			displayName: "Pessoa",
		});
		expect(criado.personId).toBe("42");
		expect(criado.verificationToken).toMatch(/^[A-Za-z0-9_-]{43}$/);
		const [, path, body] = m.pedir.mock.calls[0] as [
			string,
			string,
			Record<string, unknown>,
		];
		expect(path).toBe("/portal-persons");
		expect(body.email).toBe("pessoa@teste.br");
		expect(body.password_hash).toBe("hash:senha-de-teste-123");
		expect(body.terms_version).toBe("2026-12-03");
		expect(String(body.token_hash)).toBe(
			createHash("sha256").update(criado.verificationToken).digest("hex"),
		);

		m.pedir.mockRejectedValueOnce(new DomainError("x", "conflito", 409));
		expect(
			(
				await erroDe(
					auth.registerPerson({
						email: "a@b.co",
						password: "senha-de-teste-123",
						displayName: "A",
					}),
				)
			).code,
		).toBe("email_em_uso");
		m.pedir.mockRejectedValueOnce(new DomainError("x", "falha", 503));
		expect(
			(
				await erroDe(
					auth.registerPerson({
						email: "a@b.co",
						password: "senha-de-teste-123",
						displayName: "A",
					}),
				)
			).code,
		).toBe("x");
	});

	it("verifica e-mail conforme o gateway", async () => {
		const auth = await import("@/auth/auth");
		m.pedir.mockResolvedValueOnce({ verified: true });
		await expect(auth.verifyEmail("a".repeat(43))).resolves.toBe(true);
		m.pedir.mockResolvedValueOnce({ verified: false });
		await expect(auth.verifyEmail("a".repeat(43))).resolves.toBe(false);
	});

	it("autentica nos casos aceito, senha errada, ausente, bloqueado e pendente", async () => {
		const auth = await import("@/auth/auth");
		const base = {
			id: 7,
			email: "pessoa@example.test",
			password_hash: "hash:senha-de-teste-123",
			role: "member",
			status: "active",
			failed_login_count: 0,
			locked_until: null,
		};
		m.chamar.mockImplementation(async (method: string, path: string) => {
			if (method === "GET" && path.startsWith("/portal-persons/by-email")) {
				return { status: 200, json: { data: base } };
			}
			return { status: 201, json: {} };
		});
		const ok = await auth.authenticate(
			"Pessoa@Example.Test",
			"senha-de-teste-123",
			"127.0.0.1",
		);
		expect(ok).toEqual({
			ok: true,
			person: {
				id: "7",
				email: "pessoa@example.test",
				role: "member",
				displayName: "pessoa@example.test",
			},
		});
		expect(
			m.chamar.mock.calls.some(([, path]) => path === "/portal-login-attempts"),
		).toBe(true);

		m.chamar.mockImplementation(async (method: string, path: string) => {
			if (method === "GET" && path.startsWith("/portal-persons/by-email")) {
				return { status: 200, json: { data: { ...base, status: "pending" } } };
			}
			return { status: 201, json: {} };
		});
		await expect(
			auth.authenticate("pessoa@example.test", "senha-de-teste-123", null),
		).resolves.toEqual({ ok: false, reason: "pending" });

		m.chamar.mockImplementation(async (method: string, path: string) => {
			if (method === "GET" && path.startsWith("/portal-persons/by-email")) {
				return { status: 200, json: { ...base, status: "suspended" } };
			}
			return { status: 201, json: {} };
		});
		await expect(
			auth.authenticate("pessoa@example.test", "senha-de-teste-123", null),
		).resolves.toEqual({ ok: false, reason: "blocked" });

		m.chamar.mockImplementation(async (method: string, path: string) => {
			if (method === "GET" && path.startsWith("/portal-persons/by-email")) {
				return {
					status: 200,
					json: { data: { ...base, locked_until: "2999-01-01T00:00:00.000Z" } },
				};
			}
			return { status: 201, json: {} };
		});
		await expect(
			auth.authenticate("pessoa@example.test", "senha-de-teste-123", null),
		).resolves.toEqual({ ok: false, reason: "locked" });

		m.chamar.mockImplementation(async (method: string, path: string) => {
			if (method === "GET" && path.startsWith("/portal-persons/by-email")) {
				return { status: 200, json: { data: base } };
			}
			return { status: 201, json: {} };
		});
		m.verifyPassword.mockResolvedValueOnce(false);
		await expect(
			auth.authenticate("pessoa@example.test", "errada", null),
		).resolves.toEqual({ ok: false, reason: "invalid" });
		expect(m.pedir).toHaveBeenCalledWith(
			"POST",
			"/portal-persons/7/login-failed",
			{ limite: 5, minutos: 15 },
		);

		m.chamar.mockImplementation(async (method: string, path: string) => {
			if (method === "GET" && path.startsWith("/portal-persons/by-email")) {
				return { status: 404, json: {} };
			}
			return { status: 201, json: {} };
		});
		await expect(
			auth.authenticate("nao@example.test", "qualquer", null),
		).resolves.toEqual({ ok: false, reason: "invalid" });
		expect(m.burnCheck).toHaveBeenCalled();

		m.chamar.mockImplementation(async (method: string, path: string) => {
			if (method === "GET" && path.startsWith("/portal-persons/by-email")) {
				return { status: 503, json: {} };
			}
			return { status: 201, json: {} };
		});
		expect((await erroDe(auth.authenticate("a@b.co", "x", null))).code).toBe(
			"gateway_recusou",
		);

		m.chamar.mockImplementation(async (method: string, path: string) => {
			if (method === "GET" && path.startsWith("/portal-persons/by-email")) {
				return { status: 404, json: {} };
			}
			throw new Error("auditoria indisponível");
		});
		await expect(
			auth.authenticate("nao@example.test", "qualquer", null),
		).resolves.toEqual({ ok: false, reason: "invalid" });
	});

	it("pede e consome redefinição de senha", async () => {
		const auth = await import("@/auth/auth");
		m.pedir.mockResolvedValueOnce({ emitted: true });
		const token = await auth.requestPasswordReset("Pessoa@Teste.BR");
		expect(token).toMatch(/^[A-Za-z0-9_-]{43}$/);
		expect(m.pedir).toHaveBeenCalledWith(
			"POST",
			"/portal-password-resets",
			expect.objectContaining({ email: "pessoa@teste.br" }),
		);
		m.pedir.mockResolvedValueOnce({ emitted: false });
		await expect(auth.requestPasswordReset("x@y.co")).resolves.toBeNull();
		m.pedir.mockResolvedValueOnce({ reset: true });
		await expect(
			auth.resetPassword("a".repeat(43), "nova-senha-12345"),
		).resolves.toBe(true);
		m.pedir.mockResolvedValueOnce({ reset: false });
		await expect(
			auth.resetPassword("a".repeat(43), "nova-senha-12345"),
		).resolves.toBe(false);
	});
});
