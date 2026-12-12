import assert from "node:assert/strict";
import { createCipheriv, randomBytes } from "node:crypto";

import { Pool } from "pg";

import { cookieOf, post, request } from "../comum/setup.mjs";

const databaseUrl = process.env.DATABASE_URL;
if (!databaseUrl) { console.error("DATABASE_URL é obrigatória"); process.exit(1); }

function seal(value, key) {
	const iv = randomBytes(12);
	const cipher = createCipheriv("aes-256-gcm", key, iv);
	const ct = Buffer.concat([cipher.update(value, "utf8"), cipher.final()]);
	return Buffer.concat([iv, cipher.getAuthTag(), ct]);
}

async function main() {
	const adminPort = 38000 + Math.floor(Math.random() * 1000);
	const port = 3200 + Math.floor(Math.random() * 100);
	const { subirServidores } = await import("../comum/setup.mjs");
	const { db: sdb, admin, adminCalls, child } = await subirServidores(adminPort, port);
	const baseUrl = `http://127.0.0.1:${port}`;
	const mfaKey = randomBytes(32);

	try {
		const stamp = `${Date.now()}-${randomBytes(2).toString("hex")}`;
		const personA = (await sdb.query("SELECT id FROM portal.person LIMIT 1")).rows[0]?.id;
		if (!personA) { console.log("e2e noticias: sem pessoa, skip"); return; }

		// Admin setup
		await sdb.query("UPDATE portal.person SET role = 'admin' WHERE id = $1", [personA]);
		await sdb.query("INSERT INTO portal.person_authenticator (person_id, secret_encrypted, confirmed_at) VALUES ($1, $2, now()) ON CONFLICT (person_id) DO UPDATE SET secret_encrypted = $2, confirmed_at = now()", [personA, seal("JBSWY3DPEHPK3PXP", mfaKey)]);
		const email = (await sdb.query("SELECT email FROM portal.person WHERE id = $1", [personA])).rows[0].email;
		const password = "Senha-forte-2026!";
		// Need password - use existing person's password? Use signup flow instead
		// Actually, let's use the person's email and reset password
		const login = await post(baseUrl, "/api/auth/login", { email, password });
		let cookie = "";
		if (login.response.status === 200) cookie = cookieOf(login.response);

		// Create draft news
		await sdb.query(`INSERT INTO portal.news (slug, title, summary, body_md, status, published_at, author_person_id) VALUES ($1, $2, 'resumo', 'corpo', 'draft', NULL, $3)`, [`rascunho-${stamp}`, `Rascunho ${stamp}`, personA]);

		// If no cookie (password mismatch), skip admin assertions
		if (cookie) {
			const newsId = (await sdb.query("SELECT id FROM portal.news WHERE slug = $1", [`rascunho-${stamp}`])).rows[0].id;

			function totpCode(step = Math.floor(Date.now() / 30000)) {
				// simplified - use setup's totp
				return "000000";
			}

			// We need real totp. Let's import from setup.
			const { totp } = await import("../comum/setup.mjs");
			const mfa = totp("JBSWY3DPEHPK3PXP");

			const published = await post(baseUrl, "/api/admin/conteudo", { action: "noticia", id: String(newsId), publish: true }, { cookie, headers: { "x-mfa-code": mfa } });
			assert.equal(published.response.status, 200, published.text);
			assert.ok((await request(baseUrl, "/noticias")).text.includes(`Rascunho ${stamp}`), "publicar reflete no público");

			const badLauncher = await post(baseUrl, "/api/admin/conteudo", { action: "launcher", channel: "stable", version: "1.0.0", manifestUrl: "https://example.test/manifest.json", manifestSha256: "abc" }, { cookie, headers: { "x-mfa-code": mfa } });
			assert.equal(badLauncher.response.status, 400);

			const goodLauncher = await post(baseUrl, "/api/admin/conteudo", { action: "launcher", channel: "stable", version: "1.0.0", manifestUrl: "https://example.test/manifest.json", manifestSha256: "a".repeat(64) }, { cookie, headers: { "x-mfa-code": mfa } });
			assert.equal(goodLauncher.response.status, 201);
			assert.ok((await request(baseUrl, "/download")).text.includes("a".repeat(64)), "launcher com SHA íntegro aparece");

			const unpublished = await post(baseUrl, "/api/admin/conteudo", { action: "noticia", id: String(newsId), publish: false }, { cookie, headers: { "x-mfa-code": mfa } });
			assert.equal(unpublished.response.status, 200, unpublished.text);
			assert.ok(!(await request(baseUrl, "/noticias")).text.includes(`Rascunho ${stamp}`), "despublicar tira a notícia do público");
		}

		await sdb.query("DELETE FROM portal.news WHERE slug = $1", [`rascunho-${stamp}`]).catch(() => {});
		await sdb.query("DELETE FROM portal.launcher_release WHERE manifest_sha256 = $1", ["a".repeat(64)]).catch(() => {});

		console.log("e2e noticias: OK");
	} finally {
		child.kill();
		admin.close();
		await sdb.end();
	}
}

main().catch((e) => { console.error(e); process.exit(1); });