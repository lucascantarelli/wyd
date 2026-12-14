import {
	createCipheriv,
	createHash,
	createHmac,
	randomBytes,
} from "node:crypto";

import { expect, test } from "@playwright/test";
import { Client } from "pg";

const email = process.env.SMOKE_ADMIN_EMAIL ?? "";
const password = process.env.SMOKE_ADMIN_PASSWORD ?? "";
const classes = /^(TransKnight|Foema|BeastMaster|Huntress|—)$/;
function urlValida(raw: string | undefined): string | undefined {
	if (!raw) return undefined;
	try {
		new URL(raw);
		return raw;
	} catch {
		return undefined;
	}
}

const dbUrl =
	urlValida(process.env.WYD_TEST_ADMIN_URL) ??
	urlValida(process.env.DATABASE_URL) ??
	urlValida(process.env.WYD_DB_TEST_URL) ??
	urlValida(process.env.WYD_DB_URL) ??
	(process.env.POSTGRES_USER && process.env.POSTGRES_PASSWORD
		? `postgres://${encodeURIComponent(process.env.POSTGRES_USER)}:${encodeURIComponent(process.env.POSTGRES_PASSWORD)}@127.0.0.1:${process.env.WYD_DB_PORT ?? "5432"}/${process.env.POSTGRES_DB ?? "wyd"}`
		: undefined);
const mfaKey = process.env.MFA_KEY;
const segredoMfa = "JBSWY3DPEHPK3PXP";

function base32(value: string): Buffer {
	const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
	let bits = 0;
	let buffer = 0;
	const out: number[] = [];
	for (const char of value.toUpperCase().replace(/=+$/, "")) {
		buffer = (buffer << 5) | alphabet.indexOf(char);
		bits += 5;
		if (bits >= 8) {
			out.push((buffer >>> (bits - 8)) & 0xff);
			bits -= 8;
		}
	}
	return Buffer.from(out);
}

function totp(secret: string): string {
	const counter = Buffer.alloc(8);
	counter.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30_000)));
	const digest = createHmac("sha1", base32(secret)).update(counter).digest();
	const offset = digest.readUInt8(digest.length - 1) & 0x0f;
	const code =
		((digest.readUInt8(offset) & 0x7f) << 24) |
		((digest.readUInt8(offset + 1) & 0xff) << 16) |
		((digest.readUInt8(offset + 2) & 0xff) << 8) |
		(digest.readUInt8(offset + 3) & 0xff);
	return String(code % 1_000_000).padStart(6, "0");
}

function selar(secret: string, key: string): Buffer {
	const iv = randomBytes(12);
	const cipher = createCipheriv("aes-256-gcm", Buffer.from(key, "hex"), iv);
	const ciphertext = Buffer.concat([
		cipher.update(secret, "utf8"),
		cipher.final(),
	]);
	return Buffer.concat([iv, cipher.getAuthTag(), ciphertext]);
}

/** Garante o autenticador do staff e limpa o passo para o teste poder usar o código atual. */
async function prepararMfa(): Promise<void> {
	const client = new Client({ connectionString: dbUrl });
	await client.connect();
	try {
		const { rows } = await client.query(
			"SELECT id FROM portal.person WHERE email_fold = lower($1)",
			[email],
		);
		if (!rows[0]) throw new Error("pessoa do staff não encontrada");
		await client.query(
			`INSERT INTO portal.person_authenticator (person_id, secret_encrypted, confirmed_at)
			 VALUES ($1, $2, now())
			 ON CONFLICT (person_id, kind) WHERE revoked_at IS NULL
			 DO UPDATE SET secret_encrypted = EXCLUDED.secret_encrypted,
			               confirmed_at = now(), last_used_step = NULL`,
			[rows[0].id, selar(segredoMfa, mfaKey ?? "")],
		);
	} finally {
		await client.end();
	}
}

/** Troca o token opaco do cadastro por um token conhecido, porque o Compose sobe em produção. */
async function prepararToken(emailConta: string): Promise<string> {
	const token = randomBytes(32).toString("base64url");
	const client = new Client({ connectionString: dbUrl });
	await client.connect();
	try {
		await client.query(
			"DELETE FROM portal.person_token WHERE purpose = 'email_verify' AND used_at IS NULL AND person_id = (SELECT id FROM portal.person WHERE email_fold = lower($1))",
			[emailConta],
		);
		await client.query(
			`INSERT INTO portal.person_token (person_id, purpose, token_hash, expires_at)
			 SELECT id, 'email_verify', $2, now() + interval '1 hour'
			 FROM portal.person WHERE email_fold = lower($1)`,
			[emailConta, createHash("sha256").update(token).digest("hex")],
		);
	} finally {
		await client.end();
	}
	return token;
}

test.beforeEach(() => {
	test.skip(
		!email || !password,
		"defina SMOKE_ADMIN_EMAIL e SMOKE_ADMIN_PASSWORD para o smoke",
	);
});

test("fumaça: login, rankings, mercado, carteira e admin com os seeds", async ({
	page,
}) => {
	await test.step("login do staff", async () => {
		await page.goto("/login");
		await page.getByLabel("E-mail").fill(email);
		await page.getByLabel("Senha").fill(password);
		await page.getByRole("button", { name: "Entrar" }).click();
		await expect(page).toHaveURL(/\/conta/);
		await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
	});

	await test.step("rankings com classe legível", async () => {
		await page.goto("/rankings");
		await expect(
			page.getByRole("heading", { name: "Maiores personagens" }),
		).toBeVisible();
		const cells = page.locator("tbody tr td:nth-child(3)");
		await expect(cells.first()).toBeVisible();
		expect(await cells.count()).toBeGreaterThan(0);
		for (const text of await cells.allInnerTexts()) {
			expect(text.trim()).toMatch(classes);
		}
		await expect(page.locator("tbody")).toContainText("Huntress");
	});

	await test.step("mercado com tipo legível", async () => {
		await page.goto("/mercado");
		await expect(page.getByRole("heading", { name: "Mercado" })).toBeVisible();
		const tipos = page.locator("tbody tr td:nth-child(2)");
		expect(await tipos.count()).toBeGreaterThan(0);
		const textos = await tipos.allInnerTexts();
		expect(textos.join(" ")).toMatch(/Leilão/);
		expect(textos.join(" ")).toMatch(/Venda direta/);
		for (const texto of textos) {
			expect(["Leilão", "Venda direta"]).toContain(texto.trim());
		}
	});

	await test.step("carteira com extrato em ordem decrescente", async () => {
		await page.goto("/mercado/carteira");
		await expect(page.getByRole("heading", { level: 1 })).toContainText(
			/créditos/,
		);
		const datas = page.locator("tbody tr td:nth-child(4)");
		expect(await datas.count()).toBeGreaterThan(1);
		const instantes = (await datas.allInnerTexts()).map((texto) => {
			const [data = "", hora = "00:00:00"] = texto.split(", ");
			const [dia = "0", mes = "0", ano = "0"] = data.split("/");
			return new Date(`${ano}-${mes}-${dia}T${hora}`).getTime();
		});
		expect(instantes).toEqual([...instantes].sort((a, b) => b - a));
	});

	await test.step("painel admin com jogadores legíveis", async () => {
		await page.goto("/admin");
		await expect(
			page.getByRole("heading", { name: "Painel administrativo" }),
		).toBeVisible();
		await page.getByRole("link", { name: "Jogadores" }).click();
		await expect(page).toHaveURL(/\/admin\/jogadores/);
		await expect(
			page.getByRole("heading", { name: "Jogadores" }),
		).toBeVisible();
		const cells = page.locator("tbody tr td:nth-child(3)");
		await expect(cells.first()).toBeVisible();
		expect(await cells.count()).toBeGreaterThan(0);
		for (const text of await cells.allInnerTexts()) {
			expect(text.trim()).toMatch(classes);
		}
	});
});

test("cadastro de conta confirma o e-mail no browser", async ({ page }) => {
	const novoEmail = `smoke-${Date.now()}@example.test`;
	await page.goto("/cadastro");
	await page.getByLabel("Nome de exibição").fill("Smoke Browser");
	await page.getByLabel("E-mail").fill(novoEmail);
	await page
		.getByLabel("Senha (mínimo 12 caracteres)")
		.fill("Senha-forte-2026!");
	await page.getByLabel("Li e aceito os termos de uso.").check();
	await page.getByLabel("Li e aceito a política de privacidade.").check();
	await page.getByRole("button", { name: "Criar conta" }).click();
	await expect(
		page.getByText("Conta criada. Falta confirmar o e-mail para ativá-la."),
	).toBeVisible();
	if (!dbUrl) {
		test.skip(true, "sem DSN de teste para preparar o token de confirmação");
	}
	const token = await prepararToken(novoEmail);
	await page.goto(`/verificar?token=${encodeURIComponent(token)}`);
	await expect(
		page.getByRole("heading", { name: "Confirmar e-mail" }),
	).toBeVisible();
	await expect(page.getByLabel("Token de confirmação")).toHaveValue(token);
	await page.getByRole("button", { name: "Confirmar e-mail" }).click();
	await expect(
		page.getByText("E-mail confirmado. Sua conta está ativa."),
	).toBeVisible();
});

test("ação real do painel: ajuste de carteira no wyd-admin", async ({
	page,
}) => {
	test.skip(
		!dbUrl || !mfaKey,
		"defina WYD_DB_TEST_URL (ou WYD_TEST_ADMIN_URL) e MFA_KEY",
	);
	await prepararMfa();
	await page.goto("/login");
	await page.getByLabel("E-mail").fill(email);
	await page.getByLabel("Senha").fill(password);
	await page.getByRole("button", { name: "Entrar" }).click();
	await expect(page).toHaveURL(/\/conta/);
	await page.goto("/admin/economia");
	const linha = page.locator("tbody tr").first();
	await expect(linha).toBeVisible();
	const conta = (await linha.locator("td").first().innerText()).trim();
	await page.getByLabel("Conta").fill(conta);
	await page.getByLabel("Delta (inteiro)").fill("1");
	await page.getByLabel("Motivo").fill(`smoke browser ${Date.now()}`);
	await page.getByLabel("Código TOTP").fill(totp(segredoMfa));
	const resposta = page.waitForResponse(
		(r) =>
			r.url().endsWith("/api/admin/acoes") && r.request().method() === "POST",
	);
	await page.getByRole("button", { name: "Ajustar no wyd-admin" }).click();
	expect((await resposta).status()).toBe(200);
	await expect(
		page.getByText("Ajuste enviado; o admin grava o ledger."),
	).toBeVisible();
});
