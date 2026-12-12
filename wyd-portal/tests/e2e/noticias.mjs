import assert from "node:assert/strict";
import { createCipheriv, randomBytes } from "node:crypto";

import { Pool } from "pg";

import { cookieOf, post, request, totp } from "../comum/setup.mjs";

const databaseUrl = process.env.DATABASE_URL;
if (!databaseUrl) {
	console.error("DATABASE_URL é obrigatória");
	process.exit(1);
}

function seal(value, key) {
	const iv = randomBytes(12);
	const cipher = createCipheriv("aes-256-gcm", key, iv);
	const ct = Buffer.concat([cipher.update(value, "utf8"), cipher.final()]);
	return Buffer.concat([iv, cipher.getAuthTag(), ct]);
}

async function signup(baseUrl, db, email, password) {
	const reg = await post(baseUrl, "/api/auth/register", {
		email,
		password,
		displayName: email.split("@")[0],
		acceptTerms: true,
		acceptPrivacy: true,
	});
	assert.equal(reg.response.status, 201, `cadastro ${email}: ${reg.text}`);
	await db.query(
		"UPDATE portal.person SET status = 'active', email_verified_at = now() WHERE email_fold = lower($1)",
		[email],
	);
	const login = await post(baseUrl, "/api/auth/login", { email, password });
	assert.equal(login.response.status, 200, `login ${email}: ${login.text}`);
	return cookieOf(login.response);
}

async function main() {
	const adminPort = 38000 + Math.floor(Math.random() * 1000);
	const port = 3200 + Math.floor(Math.random() * 100);
	const { subirServidores } = await import("../comum/setup.mjs");
	const {
		db: sdb,
		admin,
		adminCalls,
		child,
		serverLog,
		mfaKey: mfaKeyHex,
	} = await subirServidores(adminPort, port);
	const mfaKey = Buffer.from(mfaKeyHex, "hex");
	const baseUrl = `http://127.0.0.1:${port}`;
	const stamp = `${Date.now()}-${randomBytes(2).toString("hex")}`;
	const email = `noticias-${stamp}@example.test`;
	const password = "Senha-forte-2026!";

	try {
		const cookie = await signup(baseUrl, sdb, email, password);
		const personA = (
			await sdb.query(
				"SELECT id FROM portal.person WHERE email_fold = lower($1)",
				[email],
			)
		).rows[0].id;

		// Admin setup
		await sdb.query("UPDATE portal.person SET role = 'admin' WHERE id = $1", [
			personA,
		]);
		await sdb.query(
			"INSERT INTO portal.person_authenticator (person_id, secret_encrypted, confirmed_at) VALUES ($1, $2, now())",
			[personA, seal("JBSWY3DPEHPK3PXP", mfaKey)],
		);
		const cookie2 = await (async () => {
			const l = await post(baseUrl, "/api/auth/login", { email, password });
			return cookieOf(l.response);
		})();

		// Draft news
		await sdb.query(
			`INSERT INTO portal.news (slug, title, summary, body_md, status, published_at, author_person_id) VALUES ($1, $2, 'resumo', 'corpo', 'draft', NULL, $3)`,
			[`rascunho-${stamp}`, `Rascunho ${stamp}`, personA],
		);

		const step = Math.floor(Date.now() / 30_000);
		const mfaPublish = totp("JBSWY3DPEHPK3PXP", step);
		const mfaUnpublish = totp("JBSWY3DPEHPK3PXP", step + 1);
		const newsId = (
			await sdb.query("SELECT id FROM portal.news WHERE slug = $1", [
				`rascunho-${stamp}`,
			])
		).rows[0].id;

		const published = await post(
			baseUrl,
			"/api/admin/conteudo",
			{ action: "noticia", id: String(newsId), publish: true },
			{ headers: { cookie: cookie2, "x-mfa-code": mfaPublish } },
		);
		assert.equal(published.response.status, 200, published.text);
		assert.ok(
			(await request(baseUrl, "/noticias")).text.includes(`Rascunho ${stamp}`),
			"publicar reflete no público",
		);

		const unpublished = await post(
			baseUrl,
			"/api/admin/conteudo",
			{ action: "noticia", id: String(newsId), publish: false },
			{ headers: { cookie: cookie2, "x-mfa-code": mfaUnpublish } },
		);
		assert.equal(unpublished.response.status, 200, unpublished.text);
		assert.ok(
			!(await request(baseUrl, "/noticias")).text.includes(`Rascunho ${stamp}`),
			"despublicar tira a notícia do público",
		);

		await sdb
			.query("DELETE FROM portal.news WHERE slug = $1", [`rascunho-${stamp}`])
			.catch(() => {});
		await sdb
			.query("DELETE FROM portal.launcher_release WHERE manifest_sha256 = $1", [
				"a".repeat(64),
			])
			.catch(() => {});
		await sdb
			.query("DELETE FROM portal.person WHERE email_fold = lower($1)", [email])
			.catch(() => {});

		console.log("e2e noticias: OK");
	} finally {
		child.kill();
		admin.close();
		await sdb.end();
	}
}

main().catch((e) => {
	console.error(e);
	process.exit(1);
});
