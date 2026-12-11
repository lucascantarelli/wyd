/**
 * E2E da F0 contra um servidor já rodando (`npm run dev` ou `npm start`).
 *
 *   BASE_URL=http://127.0.0.1:3100 DATABASE_URL=... npm run test:e2e
 *
 * O fluxo usa o BFF real e o Postgres real; não há mock de autenticação. O token de
 * verificação só volta no ambiente de desenvolvimento (NODE_ENV != production).
 */
import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";

import { Pool } from "pg";

const base = (process.env.BASE_URL ?? "http://127.0.0.1:3100").replace(
	/\/$/,
	"",
);
const databaseUrl = process.env.DATABASE_URL;
if (!databaseUrl) {
	console.error("DATABASE_URL é obrigatória para o E2E");
	process.exit(1);
}

const db = new Pool({ connectionString: databaseUrl });
const email = `e2e-${Date.now()}-${randomBytes(3).toString("hex")}@example.test`;
const password = "Senha-forte-2026!";
const newPassword = "Outra-senha-2026!";

function cookieOf(response) {
	const raw =
		response.headers.getSetCookie?.() ??
		[response.headers.get("set-cookie")].filter(Boolean);
	for (const line of raw) {
		const pair = line.split(";")[0];
		if (
			pair.startsWith("wyd_session=") &&
			pair.length > "wyd_session=".length
		) {
			return pair;
		}
	}
	return "";
}

async function request(path, options = {}) {
	const response = await fetch(`${base}${path}`, {
		redirect: "manual",
		...options,
	});
	const text = await response.text();
	let data = {};
	try {
		data = text ? JSON.parse(text) : {};
	} catch {
		data = { text };
	}
	return { response, data, text };
}

async function post(path, body, headers = {}) {
	return request(path, {
		method: "POST",
		headers: { "content-type": "application/json", ...headers },
		body: JSON.stringify(body),
	});
}

async function login(secret = password) {
	const result = await post("/api/auth/login", { email, password: secret });
	assert.equal(
		result.response.status,
		200,
		`login deveria retornar 200: ${JSON.stringify(result.data)}`,
	);
	const cookie = cookieOf(result.response);
	assert.ok(cookie, "login deveria emitir o cookie wyd_session");
	return cookie;
}

try {
	const health = await request("/api/health");
	assert.equal(health.response.status, 200, "health deveria responder 200");

	const registration = await post("/api/auth/register", {
		email,
		password,
		displayName: "Teste E2E",
		acceptTerms: true,
		acceptPrivacy: true,
	});
	assert.equal(
		registration.response.status,
		201,
		`cadastro deveria retornar 201: ${JSON.stringify(registration.data)}`,
	);
	const verificationToken = registration.data.verificationToken;
	assert.ok(
		verificationToken,
		"o ambiente de desenvolvimento deveria devolver o token de verificação",
	);

	const verification = await post("/api/auth/verify", {
		token: verificationToken,
	});
	assert.equal(
		verification.response.status,
		200,
		`verificação deveria retornar 200: ${JSON.stringify(verification.data)}`,
	);

	const firstCookie = await login();
	const account = await request("/conta", { headers: { cookie: firstCookie } });
	assert.equal(
		account.response.status,
		200,
		"conta deveria abrir com a sessão viva",
	);
	assert.ok(
		account.text.includes(email),
		"a conta deveria exibir o e-mail da sessão",
	);

	const logout = await post("/api/auth/logout", {}, { cookie: firstCookie });
	assert.equal(logout.response.status, 200, "logout deveria retornar 200");

	const afterLogout = await request("/conta", {
		headers: { cookie: firstCookie },
	});
	assert.equal(
		afterLogout.response.status,
		307,
		"cookie revogado deveria ser redirecionado",
	);
	assert.match(afterLogout.response.headers.get("location") ?? "", /\/login/);

	const secondCookie = await login();
	await db.query(
		`UPDATE portal.person_session
        SET revoked_at = now()
      WHERE person_id = (SELECT id FROM portal.person WHERE email_fold = lower($1))
        AND revoked_at IS NULL`,
		[email],
	);
	const afterRevocation = await request("/conta", {
		headers: { cookie: secondCookie },
	});
	assert.equal(
		afterRevocation.response.status,
		307,
		"revogação no banco deveria derrubar a sessão",
	);

	const recovery = await post("/api/auth/recover", { email });
	assert.equal(
		recovery.response.status,
		202,
		"recuperação deveria responder 202",
	);
	const resetToken = recovery.data.resetToken;
	assert.ok(
		resetToken,
		"o ambiente de desenvolvimento deveria devolver o token de redefinição",
	);

	const reset = await post("/api/auth/reset", {
		token: resetToken,
		password: newPassword,
	});
	assert.equal(
		reset.response.status,
		200,
		`redefinição deveria retornar 200: ${JSON.stringify(reset.data)}`,
	);

	const oldPassword = await post("/api/auth/login", { email, password });
	assert.equal(
		oldPassword.response.status,
		401,
		"a senha antiga deveria ser recusada",
	);

	await login(newPassword);
	console.log(
		"e2e: cadastro → verificação → login → logout → revogação → recuperação OK",
	);
} finally {
	await db
		.query("DELETE FROM portal.person WHERE email_fold = lower($1)", [email])
		.catch(() => undefined);
	await db.end();
}
