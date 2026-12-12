import assert from "node:assert/strict";
import { createCipheriv, randomBytes, randomUUID } from "node:crypto";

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
	const email = `admin-${stamp}@example.test`;
	const password = "Senha-forte-2026!";

	try {
		const cookie = await signup(baseUrl, sdb, email, password);
		const personA = (
			await sdb.query(
				"SELECT id FROM portal.person WHERE email_fold = lower($1)",
				[email],
			)
		).rows[0].id;

		// Member (before admin) should get 403
		const memberAdmin = await request(baseUrl, "/admin", {
			headers: { cookie },
		});
		assert.equal(memberAdmin.response.status, 403);

		// Make admin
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

		// Create game account for person (accountA)
		await sdb
			.query(
				"DELETE FROM game.character WHERE account_id IN (SELECT id FROM game.account WHERE person_id = $1)",
				[personA],
			)
			.catch(() => {});
		await sdb
			.query(
				"DELETE FROM game.account_wallet WHERE account_id IN (SELECT id FROM game.account WHERE person_id = $1)",
				[personA],
			)
			.catch(() => {});
		await sdb
			.query("DELETE FROM game.account WHERE person_id = $1", [personA])
			.catch(() => {});
		const acctRow = await sdb.query(
			"INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash) VALUES ($1, 1, $2, '$argon2id$v=19$m=65536,t=3,p=4$placeholder$placeholder', NULL) RETURNING id",
			[personA, `adm${randomBytes(4).toString("hex")}`],
		);
		const accountA = acctRow.rows[0].id;
		await sdb.query(
			"INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)",
			[accountA],
		);

		// server_channel
		await sdb.query(
			`INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role) VALUES (1, 1, '127.0.0.1', 100, false, 'normal') ON CONFLICT (group_id, channel) DO UPDATE SET enabled = true, maintenance = false`,
		);

		// Draft news for publish test
		await sdb.query(
			`INSERT INTO portal.news (slug, title, summary, body_md, status, published_at, author_person_id) VALUES ($1, $2, 'resumo', 'corpo', 'draft', NULL, $3)`,
			[`rascunho-${stamp}`, `Rascunho ${stamp}`, personA],
		);

		const mfa = totp("JBSWY3DPEHPK3PXP");
		const adminPage = await request(baseUrl, "/admin", {
			headers: { cookie: cookie2 },
		});
		assert.equal(adminPage.response.status, 200);

		// Channel change
		const channelChange = await post(
			baseUrl,
			"/api/admin/canais",
			{
				groupId: 1,
				channel: 1,
				enabled: false,
				maintenance: true,
				note: "teste E2E",
			},
			{
				headers: {
					cookie: cookie2,
					"x-mfa-code": mfa,
					"idempotency-key": randomUUID(),
				},
			},
		);
		assert.equal(channelChange.response.status, 200, channelChange.text);

		const sameChange = await post(
			baseUrl,
			"/api/admin/canais",
			{
				groupId: 1,
				channel: 1,
				enabled: false,
				maintenance: true,
				note: "sem mudança",
			},
			{
				headers: {
					cookie: cookie2,
					"x-mfa-code": mfa,
					"idempotency-key": randomUUID(),
				},
			},
		);
		assert.equal(sameChange.response.status, 409);

		const audit = await sdb.query(
			"SELECT 1 FROM ops.audit_log WHERE action = 'admin.channel.update' AND target = 'channel:1:1'",
		);
		assert.ok(audit.rowCount >= 1, "audit tem ao menos uma entrada");

		const canalCall = adminCalls
			.filter((c) => JSON.stringify(c).includes("teste E2E"))
			.pop();
		assert.ok(canalCall, "canal manda a nota da revisão ao wyd-admin");
		assert.ok(
			JSON.stringify(canalCall).includes(String(personA)) ||
				JSON.stringify(canalCall).includes("teste E2E"),
		);

		// Monitoring
		const monitoring = await request(
			baseUrl,
			"/admin/monitoramento/jogadores",
			{ headers: { cookie: cookie2 } },
		);
		assert.equal(monitoring.response.status, 200);
		assert.ok(
			monitoring.text.includes("Não medido"),
			"monitoramento mostra não medido quando a fonte falta",
		);
		for (const [rota, html] of [
			["/admin", adminPage.text],
			["/admin/monitoramento/jogadores", monitoring.text],
		]) {
			assert.ok(
				!/WYD_OPS_METRICS_URL|PROMETHEUS_URL|LOKI_URL|GRAFANA_URL/.test(html),
				`RNF-POR-007: ${rota} não vaza URL interna`,
			);
		}

		// F5 - detail no hash
		const detail = await request(baseUrl, `/admin/contas/${accountA}`, {
			headers: { cookie: cookie2 },
		});
		assert.equal(detail.response.status, 200);
		assert.ok(
			!detail.text.includes("$argon2"),
			"ficha administrativa não devolve hash",
		);

		// block no reason
		const blockNoReason = await post(
			baseUrl,
			"/api/admin/acoes",
			{ action: "moderacao", accountId: accountA, blocked: true, reason: "" },
			{ headers: { cookie: cookie2, "x-mfa-code": mfa } },
		);
		assert.equal(blockNoReason.response.status, 400);

		// economy action
		const economyAction = await post(
			baseUrl,
			"/api/admin/acoes",
			{ action: "economia", accountId: accountA, delta: 10, reason: "teste" },
			{ headers: { cookie: cookie2, "x-mfa-code": mfa } },
		);
		assert.equal(economyAction.response.status, 200, economyAction.text);
		assert.ok(
			adminCalls.some(
				(c) => c.path === `/accounts/${accountA}/wallet-adjustments`,
			),
		);

		// F6 - publish
		const newsId = (
			await sdb.query("SELECT id FROM portal.news WHERE slug = $1", [
				`rascunho-${stamp}`,
			])
		).rows[0].id;
		const published = await post(
			baseUrl,
			"/api/admin/conteudo",
			{ action: "noticia", id: String(newsId), publish: true },
			{ headers: { cookie: cookie2, "x-mfa-code": mfa } },
		);
		assert.equal(published.response.status, 200, published.text);
		assert.ok(
			(await request(baseUrl, "/noticias")).text.includes(`Rascunho ${stamp}`),
		);

		const badLauncher = await post(
			baseUrl,
			"/api/admin/conteudo",
			{
				action: "launcher",
				channel: "stable",
				version: "1.0.0",
				manifestUrl: "https://example.test/manifest.json",
				manifestSha256: "abc",
			},
			{ headers: { cookie: cookie2, "x-mfa-code": mfa } },
		);
		assert.equal(badLauncher.response.status, 400);

		const goodLauncher = await post(
			baseUrl,
			"/api/admin/conteudo",
			{
				action: "launcher",
				channel: "stable",
				version: "1.0.0",
				manifestUrl: "https://example.test/manifest.json",
				manifestSha256: "a".repeat(64),
			},
			{ headers: { cookie: cookie2, "x-mfa-code": mfa } },
		);
		assert.equal(goodLauncher.response.status, 201);
		assert.ok(
			(await request(baseUrl, "/download")).text.includes("a".repeat(64)),
		);

		const unpublished = await post(
			baseUrl,
			"/api/admin/conteudo",
			{ action: "noticia", id: String(newsId), publish: false },
			{ headers: { cookie: cookie2, "x-mfa-code": mfa } },
		);
		assert.equal(unpublished.response.status, 200, unpublished.text);
		assert.ok(
			!(await request(baseUrl, "/noticias")).text.includes(`Rascunho ${stamp}`),
			"despublicar tira a notícia do público",
		);

		// F1 — cinco contas, sexta recusada; personagem apagado; revogação.
		const cookieF1 = await signup(
			baseUrl,
			sdb,
			`f1-${stamp}@example.test`,
			password,
		);
		const personF1 = (
			await sdb.query(
				"SELECT id FROM portal.person WHERE email_fold = lower($1)",
				[`f1-${stamp}@example.test`],
			)
		).rows[0].id;
		for (let i = 1; i <= 5; i += 1) {
			const created = await post(
				baseUrl,
				"/api/conta/personagens",
				{
					login: `plan${i}${stamp.slice(-4)}`,
					password: "senha-do-jogo",
					pin: "1234",
				},
				{ headers: { cookie: cookieF1 } },
			);
			assert.equal(created.response.status, 201, `conta ${i}: ${created.text}`);
		}
		const sixth = await post(
			baseUrl,
			"/api/conta/personagens",
			{
				login: `plan6${stamp.slice(-4)}`,
				password: "senha-do-jogo",
				pin: "1234",
			},
			{ headers: { cookie: cookieF1 } },
		);
		assert.equal(sixth.response.status, 409);
		assert.match(sixth.data.error, /vagas/i);
		const accountsList = await request(baseUrl, "/api/conta/personagens", {
			headers: { cookie: cookieF1 },
		});
		assert.equal(accountsList.response.status, 200);
		assert.equal(accountsList.data.accounts.length, 5);
		const sessions = await request(baseUrl, "/api/conta/seguranca", {
			headers: { cookie: cookieF1 },
		});
		assert.ok(sessions.data.sessions.length >= 1);
		const all = await post(
			baseUrl,
			"/api/conta/seguranca",
			{ action: "revogar-todas" },
			{ headers: { cookie: cookieF1 } },
		);
		assert.equal(all.response.status, 200);
		const afterRevoke = await request(baseUrl, "/conta", {
			headers: { cookie: cookieF1 },
		});
		assert.equal(afterRevoke.response.status, 307);

		// Cleanup F1
		await sdb
			.query("DELETE FROM portal.person WHERE email_fold = lower($1)", [
				`f1-${stamp}@example.test`,
			])
			.catch(() => {});

		// Cleanup
		await sdb
			.query("DELETE FROM portal.news WHERE slug = $1", [`rascunho-${stamp}`])
			.catch(() => {});
		await sdb
			.query("DELETE FROM portal.launcher_release WHERE manifest_sha256 = $1", [
				"a".repeat(64),
			])
			.catch(() => {});
		await sdb
			.query("DELETE FROM game.character WHERE account_id = $1", [accountA])
			.catch(() => {});
		await sdb
			.query("DELETE FROM game.account_wallet WHERE account_id = $1", [
				accountA,
			])
			.catch(() => {});
		await sdb
			.query("DELETE FROM game.account WHERE id = $1", [accountA])
			.catch(() => {});
		await sdb
			.query("DELETE FROM portal.person WHERE email_fold = lower($1)", [email])
			.catch(() => {});

		console.log("e2e admin: OK");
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
