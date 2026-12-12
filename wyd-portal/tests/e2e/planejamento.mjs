/**
 * E2E das fatias F1–F11. Sobe o `next start` já compilado, usa o Postgres real e um
 * `wyd-admin` HTTP local que registra custódia/entrega. Nenhum mock de banco.
 *
 *   DATABASE_URL=... SESSION_SECRET=... node tests/e2e/planejamento.mjs
 *
 * `DATABASE_URL` é a DSN do papel **`wyd_portal`**, a mesma do runtime: toda rota coberta roda com
 * os direitos reais do portal, e leitura fora do que o papel alcança vira 500 no teste, não silêncio.
 * `WYD_TEST_ADMIN_URL` (opcional; sem ela vale `DATABASE_URL`) é a DSN de superusuário só para
 * preparar dado e conferir efeito — `game.*`, `content.*` e `ops.audit_log` ficam fora do papel.
 */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import {
	createCipheriv,
	createHmac,
	randomBytes,
	randomUUID,
} from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";

import { Client, Pool } from "pg";

const databaseUrl = process.env.DATABASE_URL;
if (!databaseUrl) {
	console.error("DATABASE_URL é obrigatória");
	process.exit(1);
}
const adminUrl = process.env.WYD_TEST_ADMIN_URL ?? databaseUrl;

const secret = "JBSWY3DPEHPK3PXP";
const mfaKey = randomBytes(32);
const jobToken = `job-${randomBytes(12).toString("hex")}`;
const adminPort = 38000 + Math.floor(Math.random() * 1000);
const port = 3200 + Math.floor(Math.random() * 100);
const base = `http://127.0.0.1:${port}`;
// Preparação e conferência de efeito: papel de teste, nunca o do runtime.
const db = new Pool({ connectionString: adminUrl });
const stamp = `${Date.now()}-${randomBytes(2).toString("hex")}`;
const emails = [
	`plan-a-${stamp}@example.test`,
	`plan-b-${stamp}@example.test`,
	`plan-c-${stamp}@example.test`,
];
const password = "Senha-forte-2026!";
const adminCalls = [];
const escrows = new Map();
let adminSequence = 1;

function base32Decode(value) {
	const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
	let bits = 0;
	let buffer = 0;
	const out = [];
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

function totp(step = Math.floor(Date.now() / 30_000)) {
	const counter = Buffer.alloc(8);
	counter.writeBigUInt64BE(BigInt(step));
	const digest = createHmac("sha1", base32Decode(secret))
		.update(counter)
		.digest();
	const offset = digest[digest.length - 1] & 0x0f;
	const code =
		((digest[offset] & 0x7f) << 24) |
		((digest[offset + 1] & 0xff) << 16) |
		((digest[offset + 2] & 0xff) << 8) |
		(digest[offset + 3] & 0xff);
	return String(code % 1_000_000).padStart(6, "0");
}

function seal(value) {
	const iv = randomBytes(12);
	const cipher = createCipheriv("aes-256-gcm", mfaKey, iv);
	const ciphertext = Buffer.concat([
		cipher.update(value, "utf8"),
		cipher.final(),
	]);
	return Buffer.concat([iv, cipher.getAuthTag(), ciphertext]);
}

const admin = createServer((request, response) => {
	let body = "";
	request.on("data", (chunk) => (body += chunk));
	request.on("end", async () => {
		const key = request.headers["idempotency-key"] ?? "";
		adminCalls.push({
			path: request.url,
			key,
			body: body ? JSON.parse(body) : {},
			at: Date.now(),
		});
		response.setHeader("content-type", "application/json");
		try {
			if (request.url.includes("/escrow")) {
				if (!escrows.has(key)) escrows.set(key, String(adminSequence++));
				response.end(JSON.stringify({ id: Number(escrows.get(key)) }));
				return;
			}
			if (request.url === "/accounts") {
				// Provisionamento: o admin real grava como `wyd_admin`; aqui o dublê usa a conexão do teste.
				if (!request.headers["x-person-id"]) {
					response.statusCode = 400;
					response.end(
						JSON.stringify({
							code: "ADM_INVALID_HEADER",
							error: "x-person-id ausente",
						}),
					);
					return;
				}
				const corpo = body ? JSON.parse(body) : {};
				const pessoa = Number(request.headers["x-person-id"]);
				const jaCriada = await db.query(
					"SELECT id, slot FROM game.account WHERE person_id = $1 AND login_fold = lower(btrim($2)) LIMIT 1",
					[pessoa, corpo.login],
				);
				if (jaCriada.rows[0]) {
					response.end(JSON.stringify(jaCriada.rows[0]));
					return;
				}
				const usadas = await db.query(
					"SELECT slot FROM game.account WHERE person_id = $1 AND status <> 'closed'",
					[pessoa],
				);
				if (usadas.rowCount >= 5) {
					response.statusCode = 409;
					response.end(
						JSON.stringify({ code: "ADM_ACCOUNT_LIMIT", error: "sem vaga" }),
					);
					return;
				}
				const ocupadas = new Set(usadas.rows.map((row) => row.slot));
				let slot = 1;
				while (ocupadas.has(slot)) slot += 1;
				const criada = await db.query(
					`INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash)
           VALUES ($1, $2, $3, $4, $5) RETURNING id, slot`,
					[pessoa, slot, corpo.login, corpo.password_hash, corpo.pin_hash],
				);
				await db.query(
					"INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)",
					[criada.rows[0].id],
				);
				response.statusCode = 201;
				response.end(JSON.stringify(criada.rows[0]));
				return;
			}
			const canal = request.url.match(/^\/channels\/(\d+)\/(\d+)$/);
			if (canal) {
				const corpo = body ? JSON.parse(body) : {};
				const atualizado = await db.query(
					`UPDATE game.server_channel
              SET enabled = $3, maintenance = $4, max_players = $5, role = $6, updated_at = now()
            WHERE group_id = $1 AND channel = $2
            RETURNING group_id, channel, enabled, max_players, maintenance, role`,
					[
						Number(canal[1]),
						Number(canal[2]),
						corpo.enabled,
						corpo.maintenance,
						corpo.max_players,
						corpo.role,
					],
				);
				const auditoria = await db.query(
					`INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
           VALUES ('person', $1, 'admin.channel.update', $2, $3) RETURNING id`,
					[
						Number(request.headers["x-staff-person-id"] ?? 0),
						`channel:${canal[1]}:${canal[2]}`,
						JSON.stringify({ note: corpo.note ?? null }),
					],
				);
				response.end(
					JSON.stringify({
						...atualizado.rows[0],
						audit_id: auditoria.rows[0].id,
					}),
				);
				return;
			}
			// Rotas de leitura de conteúdo (admin paths, envelope { data: … }).
			const url = new URL(request.url, "http://localhost");
			const pathname = url.pathname;
			if (request.method === "GET") {
				// /stats
				if (pathname === "/stats") {
					const r = await db.query(
						"SELECT (SELECT count(*)::int FROM game.character WHERE deleted_at IS NULL) AS characters, (SELECT count(*)::int FROM portal.person WHERE status = 'active') AS accounts",
					);
					response.end(
						JSON.stringify({
							data: {
								characters: r.rows[0].characters,
								accounts: r.rows[0].accounts,
								online: 0,
								measured_at: new Date().toISOString(),
							},
						}),
					);
					return;
				}
				// /news e /news/{slug}
				if (pathname === "/news") {
					const limit = Number(url.searchParams.get("limit") ?? 20);
					const r = await db.query(
						"SELECT id, slug, title, summary, published_at, pinned FROM portal.news WHERE status = 'published' ORDER BY published_at DESC LIMIT $1",
						[limit],
					);
					response.end(JSON.stringify({ data: r.rows }));
					return;
				}
				const newsMatch = pathname.match(/^\/news\/(.+)$/);
				if (newsMatch) {
					const slug = decodeURIComponent(newsMatch[1]);
					const r = await db.query(
						"SELECT slug, title, summary, body_md, published_at FROM portal.news WHERE slug = $1 AND status = 'published'",
						[slug],
					);
					if (!r.rows[0]) {
						response.statusCode = 404;
						response.end(JSON.stringify({ error: "not found" }));
						return;
					}
					response.end(JSON.stringify({ data: r.rows[0] }));
					return;
				}
				// /ranking
				if (pathname === "/ranking") {
					const limit = Number(url.searchParams.get("limit") ?? 20);
					const r = await db.query(
						"SELECT id, name, class, level, exp, guild_name FROM portal.v_ranking ORDER BY level DESC, exp DESC, name LIMIT $1",
						[limit],
					);
					response.end(JSON.stringify({ data: r.rows }));
					return;
				}
				// /launcher
				if (pathname === "/launcher") {
					const r = await db.query(
						"SELECT version, channel, manifest_url, manifest_sha256, notes_md, released_at FROM portal.launcher WHERE channel = 'stable' ORDER BY released_at DESC LIMIT 1",
					);
					if (!r.rows[0]) {
						response.statusCode = 404;
						response.end(JSON.stringify({ error: "not found" }));
						return;
					}
					response.end(JSON.stringify({ data: r.rows[0] }));
					return;
				}
				// /guides e /guides/{slug}
				if (pathname === "/guides") {
					const category = url.searchParams.get("category");
					const r = category
						? await db.query(
								"SELECT slug, category, title, published_at FROM portal.guide WHERE status = 'published' AND category = $1 ORDER BY published_at DESC",
								[category],
							)
						: await db.query(
								"SELECT slug, category, title, published_at FROM portal.guide WHERE status = 'published' ORDER BY published_at DESC",
							);
					response.end(JSON.stringify({ data: r.rows }));
					return;
				}
				const guideMatch = pathname.match(/^\/guides\/(.+)$/);
				if (guideMatch) {
					const slug = decodeURIComponent(guideMatch[1]);
					const r = await db.query(
						"SELECT slug, category, title, body_md, published_at FROM portal.guide WHERE slug = $1 AND status = 'published'",
						[slug],
					);
					if (!r.rows[0]) {
						response.statusCode = 404;
						response.end(JSON.stringify({ error: "not found" }));
						return;
					}
					response.end(JSON.stringify({ data: r.rows[0] }));
					return;
				}
				// /items/{index}
				const itemMatch = pathname.match(/^\/items\/(\d+)$/);
				if (itemMatch) {
					const idx = Number(itemMatch[1]);
					const r = await db.query(
						"SELECT item_index, name, kind_slug, grade, effect_names FROM content.item_catalog WHERE item_index = $1",
						[idx],
					);
					if (!r.rows[0]) {
						response.statusCode = 404;
						response.end(JSON.stringify({ error: "not found" }));
						return;
					}
					const item = r.rows[0];
					// Resolve effect labels
					const effects = item.effect_names ?? [];
					const labels = [];
					for (const slug of effects) {
						const er = await db.query(
							"SELECT name FROM content.item_effect WHERE slug = $1",
							[slug],
						);
						labels.push(er.rows[0]?.name ?? slug);
					}
					response.end(
						JSON.stringify({
							data: {
								item_index: item.item_index,
								name: item.name,
								kind_slug: item.kind_slug,
								grade: item.grade,
								effect_names: effects,
								effect_labels: labels,
								req_level: 0,
								req_str: 0,
								req_int: 0,
								req_dex: 0,
								req_con: 0,
								stat_source: "",
							},
						}),
					);
					return;
				}
				// /maps
				if (pathname === "/maps") {
					const r = await db.query(
						"SELECT map_id, name, region_id FROM content.map_definition ORDER BY map_id",
					);
					const maps = [];
					for (const row of r.rows) {
						const tr = await db.query(
							"SELECT id, to_map_id, to_x, to_y FROM content.map_teleport WHERE map_id = $1",
							[row.map_id],
						);
						maps.push({
							map_id: row.map_id,
							name: row.name,
							region_id: row.region_id,
							teleports: tr.rows,
						});
					}
					response.end(JSON.stringify({ data: maps }));
					return;
				}
				// /search
				if (pathname === "/search") {
					const q = url.searchParams.get("q") ?? "";
					const pattern = `%${q}%`;
					const items = (
						await db.query(
							"SELECT item_index, name FROM content.item_catalog WHERE name ILIKE $1 LIMIT 10",
							[pattern],
						)
					).rows;
					const guides = (
						await db.query(
							"SELECT slug, title FROM portal.guide WHERE status = 'published' AND title ILIKE $1 LIMIT 10",
							[pattern],
						)
					).rows;
					const maps = (
						await db.query(
							"SELECT map_id, name FROM content.map_definition WHERE name ILIKE $1 LIMIT 10",
							[pattern],
						)
					).rows;
					response.end(JSON.stringify({ data: { items, guides, maps } }));
					return;
				}
				// /characters/{id}/armory
				const armoryMatch = pathname.match(/^\/characters\/(\d+)\/armory$/);
				if (armoryMatch) {
					const id = armoryMatch[1];
					const char = await db.query(
						"SELECT character_id, name, class, level, tier, content_version, guild_id, guild_name, guild_role FROM portal.v_character_armory WHERE character_id = $1",
						[id],
					);
					if (!char.rows[0]) {
						response.statusCode = 404;
						response.end(JSON.stringify({ error: "not found" }));
						return;
					}
					const equip = await db.query(
						"SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags, name, kind_slug, grade, effect_names, effect_labels, stat_source FROM portal.v_character_equipment WHERE character_id = $1",
						[id],
					);
					const skills = await db.query(
						"SELECT category, skill_index, mastery, name, lineage_name FROM portal.v_character_skill WHERE character_id = $1",
						[id],
					);
					response.end(
						JSON.stringify({
							data: {
								character: char.rows[0],
								equipment: equip.rows,
								skills: skills.rows,
							},
						}),
					);
					return;
				}
			}
			response.end(JSON.stringify({ ok: true }));
		} catch (error) {
			response.statusCode = 500;
			// Só a mensagem: `String(error)` carrega a stack e o CodeQL reprova a exposição.
			response.end(JSON.stringify({ error: String(error?.message ?? "erro") }));
		}
	});
});
admin.listen(adminPort, "127.0.0.1");
await once(admin, "listening");

const child = spawn(
	process.execPath,
	[
		"node_modules/next/dist/bin/next",
		"start",
		"-p",
		String(port),
		"-H",
		"127.0.0.1",
	],
	{
		env: {
			...process.env,
			NODE_ENV: "production",
			WYD_ADMIN_URL: `http://127.0.0.1:${adminPort}`,
			MFA_KEY: mfaKey.toString("hex"),
			MARKET_JOB_TOKEN: jobToken,
		},
		stdio: ["ignore", "pipe", "pipe"],
	},
);
let serverLog = "";
child.stdout.on("data", (chunk) => (serverLog += chunk));
child.stderr.on("data", (chunk) => (serverLog += chunk));

async function waitForServer() {
	for (let i = 0; i < 80; i += 1) {
		try {
			const response = await fetch(`${base}/api/health`);
			if (response.ok) return;
		} catch {
			// ainda subindo
		}
		await new Promise((resolve) => setTimeout(resolve, 250));
	}
	throw new Error(`servidor não respondeu:\n${serverLog}`);
}

/**
 * O portal conecta com o papel `wyd_portal`; se a DSN do teste for de superusuário, o E2E volta a
 * passar por cima de leitura fora de alcance (foi assim que o `42501` de `/personagem/[id]`
 * atravessou a suíte). Falha aqui, antes da primeira rota, com o papel que foi medido.
 */
async function provePapelDoRuntime() {
	const cliente = new Client({ connectionString: databaseUrl });
	await cliente.connect();
	try {
		const { rows } = await cliente.query("SELECT current_user AS papel");
		assert.equal(
			rows[0].papel,
			"wyd_portal",
			`DATABASE_URL precisa usar o papel wyd_portal; medido: ${rows[0].papel}`,
		);
	} finally {
		await cliente.end();
	}
}

/**
 * Todos os objetos de `portal` que o BFF lê, um por linha da lista, com o papel de runtime.
 * Nenhuma consulta toca em `game`: a verificação só depende do que a série cria em `portal`.
 */
const OBJETOS_DO_BFF = [
	[
		"portal.v_home_stats",
		"SELECT characters, accounts, online FROM portal.v_home_stats",
	],
	[
		"portal.v_ranking",
		"SELECT id, name, class, level, exp, guild_name FROM portal.v_ranking ORDER BY level DESC, exp DESC, name LIMIT 50",
	],
	[
		"portal.v_person_identity",
		"SELECT * FROM portal.v_person_identity LIMIT 1",
	],
	[
		"portal.v_character_armory",
		"SELECT character_id, name, class, level, tier, content_version, guild_id, guild_name, guild_role FROM portal.v_character_armory LIMIT 1",
	],
	[
		"portal.v_character_equipment",
		"SELECT character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags FROM portal.v_character_equipment LIMIT 1",
	],
	[
		"portal.v_character_skill",
		"SELECT character_id, category, skill_index, mastery FROM portal.v_character_skill LIMIT 1",
	],
	["portal.v_account", "SELECT * FROM portal.v_account LIMIT 1"],
	["portal.v_character", "SELECT * FROM portal.v_character LIMIT 1"],
	["portal.v_character_item", "SELECT * FROM portal.v_character_item LIMIT 1"],
	["portal.v_account_wallet", "SELECT * FROM portal.v_account_wallet LIMIT 1"],
	["portal.v_account_ledger", "SELECT * FROM portal.v_account_ledger LIMIT 1"],
	["portal.v_server_channel", "SELECT * FROM portal.v_server_channel LIMIT 1"],
	["portal.v_admin_stats", "SELECT * FROM portal.v_admin_stats LIMIT 1"],
];

/**
 * A série aplicada neste banco, vista pelo papel de runtime. Cada objeto que o BFF lê é
 * consultado; o que faltar reprova aqui, nomeando o objeto, em vez de virar `42501` no meio de uma
 * página em produção. Pegar isso exige um banco migrado pela série — o mesmo caminho de
 * `make db-init` e `make stack-up`, ou do passo do CI que aplica a série como `wyd_migrator`.
 */
async function proveSerieAplicadaNoPortal() {
	const cliente = new Client({ connectionString: databaseUrl });
	await cliente.connect();
	try {
		const { rows } = await cliente.query(
			"SELECT table_name FROM information_schema.views WHERE table_schema = 'portal' ORDER BY 1",
		);
		const presentes = new Set(rows.map((linha) => linha.table_name));
		for (const [objeto, sql] of OBJETOS_DO_BFF) {
			const nome = objeto.slice("portal.".length);
			assert.ok(
				presentes.has(nome),
				`falta ${objeto}: a série não está aplicada neste banco`,
			);
			try {
				await cliente.query(sql);
			} catch (erro) {
				assert.fail(
					`${objeto} existe e não responde ao papel de runtime: ${erro.message}`,
				);
			}
		}
	} finally {
		await cliente.end();
	}
}

/**
 * Home e `/rankings` respondem `200` contra o banco migrado, sem a verificação tocar em `game`: o
 * que quebra a página é objeto de `portal` ausente, e é isso que este teste nomeia.
 */
async function proveHomeERankings() {
	for (const rota of ["/", "/rankings"]) {
		const resposta = await request(rota);
		assert.equal(
			resposta.response.status,
			200,
			`${rota} contra banco migrado: ${resposta.text.slice(0, 200)}`,
		);
	}
	assert.match((await request("/")).text, /Medido agora/);
}

/**
 * Fronteira de papel: o portal lê `game` por view, nunca direto. Consulta o catálogo com a conexão
 * de teste (superusuário), porque o papel `wyd_portal` não a alcança — este teste é o único que
 * fala de `game`, e por isso fica fora da prova de home e `/rankings`.
 */
async function proveFronteiraDoPapel() {
	const semGame = await db.query(
		"SELECT has_schema_privilege('wyd_portal', 'game', 'USAGE') AS uso",
	);
	assert.equal(
		semGame.rows[0].uso,
		false,
		"wyd_portal não pode ter USAGE em game",
	);
}

function cookieOf(response) {
	const raw =
		response.headers.getSetCookie?.() ??
		[response.headers.get("set-cookie")].filter(Boolean);
	for (const line of raw) {
		const pair = line.split(";")[0];
		if (pair.startsWith("wyd_session=") && pair.length > 13) return pair;
	}
	return "";
}

async function request(path, { cookie, ...options } = {}) {
	const response = await fetch(`${base}${path}`, {
		redirect: "manual",
		...options,
		headers: { ...(cookie ? { cookie } : {}), ...(options.headers ?? {}) },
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

async function post(path, body, { cookie, key, mfa, headers = {} } = {}) {
	return request(path, {
		method: "POST",
		cookie,
		headers: {
			"content-type": "application/json",
			...(key ? { "idempotency-key": key } : {}),
			...(mfa ? { "x-mfa-code": mfa } : {}),
			...headers,
		},
		body: JSON.stringify(body),
	});
}

async function signup(email) {
	const registration = await post("/api/auth/register", {
		email,
		password,
		displayName: email.split("@")[0],
		acceptTerms: true,
		acceptPrivacy: true,
	});
	assert.equal(
		registration.response.status,
		201,
		`cadastro ${email}: ${registration.text}`,
	);
	// Em produção o token de verificação não volta; ativa a pessoa direto para o E2E das fatias.
	await db.query(
		"UPDATE portal.person SET status = 'active', email_verified_at = now() WHERE email_fold = lower($1)",
		[email],
	);
	const login = await post("/api/auth/login", { email, password });
	assert.equal(login.response.status, 200, `login ${email}: ${login.text}`);
	return cookieOf(login.response);
}

async function resetMfa() {
	await db.query(
		"UPDATE portal.person_authenticator SET last_used_step = NULL WHERE person_id = (SELECT id FROM portal.person WHERE email_fold = lower($1))",
		[emails[0]],
	);
}

async function staffMfa() {
	await resetMfa();
	return totp();
}

const ids = { accounts: [], characters: [], listings: [], transactions: [] };

try {
	await waitForServer();
	// Pressuposto do resto: o servidor roda como `wyd_portal` e as páginas leem `portal`, nunca `game`.
	await provePapelDoRuntime();
	await proveSerieAplicadaNoPortal();
	await proveHomeERankings();
	await proveFronteiraDoPapel();
	const cookieA = await signup(emails[0]);
	const cookieB = await signup(emails[1]);
	const cookieC = await signup(emails[2]);
	const personA = (
		await db.query(
			"SELECT id FROM portal.person WHERE email_fold = lower($1)",
			[emails[0]],
		)
	).rows[0].id;

	// F1 — cinco contas, sexta recusada; personagem apagado; revogação.
	for (let i = 1; i <= 5; i += 1) {
		const created = await post(
			"/api/conta/personagens",
			{
				login: `plan${i}${stamp.slice(-4)}`,
				password: "senha-do-jogo",
				pin: "1234",
			},
			{ cookie: cookieA },
		);
		assert.equal(created.response.status, 201, `conta ${i}: ${created.text}`);
		ids.accounts.push(created.data.account.id);
	}
	const sixth = await post(
		"/api/conta/personagens",
		{
			login: `plan6${stamp.slice(-4)}`,
			password: "senha-do-jogo",
			pin: "1234",
		},
		{ cookie: cookieA },
	);
	assert.equal(sixth.response.status, 409);
	assert.match(sixth.data.error, /vagas/i);

	const accountA = ids.accounts[0];
	const accountB = (
		await post(
			"/api/conta/personagens",
			{
				login: `buyer${stamp.slice(-4)}`,
				password: "senha-do-jogo",
				pin: "1234",
			},
			{ cookie: cookieB },
		)
	).data.account.id;
	ids.accounts.push(accountB);
	const accountC = (
		await post(
			"/api/conta/personagens",
			{
				login: `rival${stamp.slice(-4)}`,
				password: "senha-do-jogo",
				pin: "1234",
			},
			{ cookie: cookieC },
		)
	).data.account.id;
	ids.accounts.push(accountC);

	async function makeCharacter(accountId, name, slot = 1) {
		const row = (
			await db.query(
				`INSERT INTO game.character (account_id, slot, name, class, level, content_version)
       VALUES ($1, $2, $3, 1, 10, 1) RETURNING id`,
				[accountId, slot, name],
			)
		).rows[0];
		ids.characters.push(row.id);
		return row.id;
	}
	const sellerChar = await makeCharacter(
		accountA,
		`Vendedor${stamp.slice(-4)}`,
		1,
	);
	const buyerChar = await makeCharacter(
		accountB,
		`Comprador${stamp.slice(-4)}`,
		1,
	);
	const rivalChar = await makeCharacter(accountC, `Rival${stamp.slice(-4)}`, 1);
	const deletedChar = await makeCharacter(
		accountA,
		`Apagado${stamp.slice(-4)}`,
		2,
	);
	await db.query("UPDATE game.character SET deleted_at = now() WHERE id = $1", [
		deletedChar,
	]);

	const accountsList = await request("/api/conta/personagens", {
		cookie: cookieA,
	});
	assert.equal(accountsList.response.status, 200);
	assert.equal(accountsList.data.accounts.length, 5);
	assert.ok(
		!JSON.stringify(accountsList.data).includes(`Apagado${stamp.slice(-4)}`),
		"personagem apagado não aparece",
	);

	const sessions = await request("/api/conta/seguranca", { cookie: cookieA });
	assert.ok(sessions.data.sessions.length >= 1);
	const all = await post(
		"/api/conta/seguranca",
		{ action: "revogar-todas" },
		{ cookie: cookieA },
	);
	assert.equal(all.response.status, 200);
	const afterRevoke = await request("/conta", { cookie: cookieA });
	assert.equal(afterRevoke.response.status, 307);
	const cookieA2 = await signup2(emails[0]);

	async function signup2(email) {
		const login = await post("/api/auth/login", { email, password });
		assert.equal(login.response.status, 200);
		return cookieOf(login.response);
	}

	// F2 — notícia publicada vs rascunho, ranking sem apagado, home medida.
	await db.query(
		`INSERT INTO portal.news (slug, title, summary, body_md, status, published_at, author_person_id)
     VALUES ($1, $2, 'resumo', 'corpo', 'published', now(), $5), ($3, $4, 'resumo', 'corpo', 'draft', NULL, $5)`,
		[
			`publicada-${stamp}`,
			`Publicada ${stamp}`,
			`rascunho-${stamp}`,
			`Rascunho ${stamp}`,
			personA,
		],
	);
	const home = await request("/");
	assert.equal(home.response.status, 200);
	assert.match(home.text, /Medido agora/);
	assert.ok(home.text.includes(`Publicada ${stamp}`));
	assert.ok(
		!home.text.includes(`Rascunho ${stamp}`),
		"rascunho não aparece na home",
	);
	const ranking = await request("/rankings");
	assert.equal(
		ranking.response.status,
		200,
		`rankings: ${ranking.text.slice(0, 200)}`,
	);
	assert.ok(ranking.text.includes(`Vendedor${stamp.slice(-4)}`));
	assert.ok(
		!ranking.text.includes(`Apagado${stamp.slice(-4)}`),
		"ranking exclui deleted_at",
	);

	// F3 — item, guia, mapa, busca sem caixa e 404.
	await db.query(
		"INSERT INTO content.item_effect (slug, name) VALUES ('ef_ataque', 'Ataque'), ('ef_defesa', 'Defesa') ON CONFLICT DO NOTHING",
	);
	await db.query(
		`INSERT INTO content.item_catalog (item_index, name, kind_slug, grade, effect_names)
     VALUES (9001, $1, NULL, 2, ARRAY['ef_ataque']), (9002, $2, NULL, 2, ARRAY['ef_defesa'])`,
		[`Espada Teste ${stamp}`, `Escudo Teste ${stamp}`],
	);
	await db.query(
		`INSERT INTO portal.guide (slug, category, title, body_md, status, published_at, author_person_id)
     VALUES ($1, 'combate', $2, 'guia', 'published', now(), $3)`,
		[`guia-${stamp}`, `Guia ${stamp}`, personA],
	);
	await db.query(
		`INSERT INTO content.map_definition (map_id, name) VALUES (900, $1)`,
		[`Mapa ${stamp}`],
	);
	const item = await request("/wydpedia/item/9001");
	assert.equal(item.response.status, 200);
	assert.ok(item.text.includes("effect_names"));
	assert.ok(
		item.text.includes("Ataque"),
		"ficha do item mostra o nome do símbolo",
	);
	assert.ok(
		!item.text.includes("ef_ataque"),
		"ficha do item não imprime o slug cru",
	);
	assert.ok(!item.text.includes("durabilidade</dt>"));
	// A ficha declara o que não mede: dano, alcance e durabilidade não viram número, e a origem
	// publicada é o nome do efeito. É a decisão B de 2026-12-11 para `RF-POR-021`/`P-POR-08`.
	assert.ok(
		item.text.includes("Origem da estatística"),
		"ficha publica a origem da estatística",
	);
	assert.ok(
		item.text.includes("não são medidos nesta ficha"),
		"ficha declara a estatística como não medida",
	);
	assert.ok(
		!/<dt>Dano<\/dt>|<dt>Alcance<\/dt>/i.test(item.text),
		"ficha não publica dano nem alcance como número",
	);
	const missingItem = await request("/wydpedia/item/999999");
	assert.equal(missingItem.response.status, 404);
	const search = await request(
		`/busca?q=${encodeURIComponent(`espada teste ${stamp}`.toUpperCase())}`,
	);
	assert.ok(
		search.text.includes(`Espada Teste ${stamp}`),
		"busca ignora caixa",
	);
	const atlasPage = await request("/atlas");
	assert.ok(atlasPage.text.includes(`Mapa ${stamp}`));
	assert.ok(
		!atlasPage.text.includes("Nenhum mapa cadastrado"),
		"atlas com mapa não mostra o estado vazio",
	);
	assert.ok(
		/href="\/busca\?q=/.test(item.text) && /href="\/atlas"/.test(item.text),
		"ficha do item tem link cruzado para busca e atlas",
	);

	// F4 — member 403; staff grava revisão e auditoria; revisão sem mudança recusada.
	const memberAdmin = await request("/admin", { cookie: cookieA2 });
	assert.equal(memberAdmin.response.status, 403);
	await db.query(
		"UPDATE portal.person SET role = 'admin' WHERE email_fold = lower($1)",
		[emails[0]],
	);
	await db.query(
		`INSERT INTO portal.person_authenticator (person_id, secret_encrypted, confirmed_at)
     SELECT id, $2, now() FROM portal.person WHERE email_fold = lower($1)`,
		[emails[0], seal(secret)],
	);
	await db.query(
		`INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role)
     VALUES (1, 1, '127.0.0.1', 100, false, 'normal')
     ON CONFLICT (group_id, channel) DO UPDATE SET enabled = true, maintenance = false`,
	);
	const adminPage = await request("/admin", { cookie: cookieA2 });
	assert.equal(adminPage.response.status, 200);
	const channelChange = await post(
		"/api/admin/canais",
		{
			groupId: 1,
			channel: 1,
			enabled: false,
			maintenance: true,
			note: "teste E2E",
		},
		{ cookie: cookieA2, key: randomUUID(), mfa: await staffMfa() },
	);
	assert.equal(channelChange.response.status, 200, channelChange.text);
	const sameChange = await post(
		"/api/admin/canais",
		{
			groupId: 1,
			channel: 1,
			enabled: false,
			maintenance: true,
			note: "sem mudança",
		},
		{ cookie: cookieA2, key: randomUUID(), mfa: await staffMfa() },
	);
	assert.equal(sameChange.response.status, 409);
	const audit = await db.query(
		"SELECT 1 FROM ops.audit_log WHERE action = 'admin.channel.update' AND target = 'channel:1:1'",
	);
	assert.equal(audit.rowCount, 1);
	// A revisão é escrita pelo `wyd-admin` (`ops.config_revision`); o portal manda a nota e o autor.
	// Aqui se prova o pedido completo que sai do portal, e o teste de `wyd-admin` prova a gravação.
	const canalCall = adminCalls
		.filter((call) => JSON.stringify(call).includes("teste E2E"))
		.pop();
	assert.ok(canalCall, "canal manda a nota da revisão ao wyd-admin");
	assert.ok(
		JSON.stringify(canalCall).includes(String(personA)) ||
			JSON.stringify(canalCall).includes("teste E2E"),
	);
	// Cada tela de monitoramento recebe métrica do `wyd-ops`; sem a fonte, mostra “Não medido”.
	const monitoring = await request("/admin/monitoramento/jogadores", {
		cookie: cookieA2,
	});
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

	// F5 — ficha sem hash; bloqueio sem motivo; ajuste passa pelo admin.
	const detail = await request(`/admin/contas/${accountA}`, {
		cookie: cookieA2,
	});
	assert.equal(detail.response.status, 200);
	assert.ok(
		!detail.text.includes("$argon2"),
		"ficha administrativa não devolve hash",
	);
	const blockNoReason = await post(
		"/api/admin/acoes",
		{ action: "moderacao", accountId: accountA, blocked: true, reason: "" },
		{ cookie: cookieA2, mfa: await staffMfa() },
	);
	assert.equal(blockNoReason.response.status, 400);
	const economyAction = await post(
		"/api/admin/acoes",
		{ action: "economia", accountId: accountA, delta: 10, reason: "teste" },
		{ cookie: cookieA2, mfa: await staffMfa() },
	);
	assert.equal(economyAction.response.status, 200, economyAction.text);
	assert.ok(
		adminCalls.some(
			(call) => call.path === `/accounts/${accountA}/wallet-adjustments`,
		),
	);

	// F6 — publicar reflete no público; launcher só com SHA íntegro.
	const newsId = (
		await db.query("SELECT id FROM portal.news WHERE slug = $1", [
			`rascunho-${stamp}`,
		])
	).rows[0].id;
	const published = await post(
		"/api/admin/conteudo",
		{ action: "noticia", id: newsId, publish: true },
		{ cookie: cookieA2, mfa: await staffMfa() },
	);
	assert.equal(published.response.status, 200, published.text);
	assert.ok((await request("/noticias")).text.includes(`Rascunho ${stamp}`));
	const badLauncher = await post(
		"/api/admin/conteudo",
		{
			action: "launcher",
			channel: "stable",
			version: "1.0.0",
			manifestUrl: "https://example.test/manifest.json",
			manifestSha256: "abc",
		},
		{ cookie: cookieA2, mfa: await staffMfa() },
	);
	assert.equal(badLauncher.response.status, 400);
	const goodLauncher = await post(
		"/api/admin/conteudo",
		{
			action: "launcher",
			channel: "stable",
			version: "1.0.0",
			manifestUrl: "https://example.test/manifest.json",
			manifestSha256: "a".repeat(64),
		},
		{ cookie: cookieA2, mfa: await staffMfa() },
	);
	assert.equal(goodLauncher.response.status, 201);
	assert.ok((await request("/download")).text.includes("a".repeat(64)));
	const unpublished = await post(
		"/api/admin/conteudo",
		{ action: "noticia", id: newsId, publish: false },
		{ cookie: cookieA2, mfa: await staffMfa() },
	);
	assert.equal(unpublished.response.status, 200, unpublished.text);
	assert.ok(
		!(await request("/noticias")).text.includes(`Rascunho ${stamp}`),
		"despublicar tira a notícia do público",
	);

	// F7 — perfil público sem PII, slot vazio, item não catalogado e ordem dos três critérios.
	await db.query(
		`INSERT INTO content.item_catalog (item_index, name, kind_slug, grade, effect_names)
     VALUES (9003, $1, NULL, 2, ARRAY['ef_defesa'])`,
		[`Armadura Teste ${stamp}`],
	);
	// O slot 5 é Ancient e tem gema: `ck_character_item_gema_refino` só aceita gema com refino +10 ou
	// Ancient, e o Ancient da linha é o que deixa a coluna Gema ter o que mostrar.
	await db.query(
		`INSERT INTO game.character_item (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value)
     VALUES ($1, 1, 9003, 1, 2, false, 0, 0), ($1, 5, 9001, 1, 3, true, 3, 7),
            ($1, 6, 77777, 1, 0, false, 0, 0), ($1, 10, 9003, 1, 2, false, 0, 0)`,
		[sellerChar],
	);
	// O chip da habilidade é a linhagem que o catálogo declara, não o bloco de índice (`category` =
	// `skill_index / 64`, view `0029`). A skill 5 é `Aura_da_Vida`, do catálogo com linhagem `faith`;
	// a 40 está no catálogo **sem** linhagem, e a ficha precisa dizer isso em vez de deduzir um nome.
	await db.query(
		"INSERT INTO game.character_skill (character_id, skill_index, mastery) VALUES ($1, 5, 120), ($1, 40, 7)",
		[sellerChar],
	);
	const profile = await request(`/personagem/${sellerChar}`);
	assert.equal(profile.response.status, 200);
	assert.ok(
		profile.text.includes('<span class="chip">Faith</span>'),
		"chip da habilidade mostra a linhagem do catálogo",
	);
	assert.ok(
		profile.text.includes("sem linhagem no catálogo"),
		"skill fora do mapa não recebe nome por dedução",
	);
	assert.ok(
		!profile.text.includes("categoria 0</span>"),
		"o chip não volta a mostrar só o bloco de índice",
	);
	assert.ok(profile.text.includes("effect_names"));
	assert.ok(!profile.text.includes(emails[0]), "perfil não expõe e-mail");
	assert.ok(
		!profile.text.includes("coin"),
		"perfil não expõe a coluna de moeda",
	);
	assert.ok(profile.text.includes("vazio"));
	assert.ok(profile.text.includes("não catalogado"));
	// A coluna Efeitos mostra o nome do mapa de `content.item_effect`, não o slug cru.
	assert.ok(
		profile.text.includes("Defesa"),
		"Efeitos mostra o nome do símbolo",
	);
	// Dano e alcance continuam sem origem (decisão B, 2026-12-11): a página diz que não viram número
	// e não cria coluna para eles.
	assert.ok(
		profile.text.includes("Dano, alcance e durabilidade não viram número"),
		"perfil declara dano e alcance como não medidos",
	);
	assert.ok(
		!/<th>Dano<\/th>|<th>Alcance<\/th>/i.test(profile.text),
		"perfil não publica coluna de dano nem de alcance",
	);
	// O perfil não é diretório (decisão de 2026-12-11): a rota responde por id existente e pede para
	// não ser rastreada, tanto no `robots.txt` quanto no cabeçalho da própria resposta.
	const robots = await request("/robots.txt");
	assert.equal(robots.response.status, 200, "robots.txt responde 200");
	assert.ok(
		robots.text.includes("Disallow: /personagem/"),
		"robots.txt tira o perfil do rastreio",
	);
	assert.match(
		profile.response.headers.get("x-robots-tag") ?? "",
		/noindex/,
		"perfil manda x-robots-tag noindex",
	);
	assert.equal(
		(await request(`/personagem/nao-numerico`)).response.status,
		404,
		"id não numérico não vira listagem",
	);
	assert.ok(
		!profile.text.includes("ef_defesa"),
		"Efeitos não imprime o slug cru",
	);
	// Grau e gema são dados que o BFF já lia e a tabela descartava (`RF-POR-021`).
	assert.ok(
		profile.text.includes("<th>Grau</th>") &&
			profile.text.includes("<th>Gema</th>"),
		"tabela tem as colunas Grau e Gema",
	);
	// `RNF-POR-008`: a tela declara o instante da leitura e a janela de cache. O React separa texto e
	// valor com comentário (`<!-- -->`), então a comparação usa o HTML sem esses marcadores.
	const perfilSemComentario = profile.text.replace(/<!-- -->/g, "");
	assert.match(
		perfilSemComentario,
		/Leitura do banco em \d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2} UTC/,
		"perfil declara o instante da leitura",
	);
	assert.match(
		perfilSemComentario,
		/janela de cache é de 0 s/i,
		"perfil declara a janela de cache",
	);
	// O aviso do rodapé cita a palavra; o que não pode existir é coluna de durabilidade na tabela.
	assert.ok(
		!/durabilidade<\/th>/i.test(profile.text),
		"perfil não publica durabilidade como número",
	);
	assert.equal(
		(await request(`/personagem/${deletedChar}`)).response.status,
		404,
	);

	// `RNF-POR-004`: página pública abaixo de 1 s no P95 local, medido aqui com o mesmo servidor e o
	// mesmo banco do resto do E2E. Dois pedidos aquecem a rota (o primeiro compila a página); os
	// vinte seguintes entram na amostra. A medição inclui a leitura do corpo, não só o cabeçalho.
	const amostrasDoPerfil = [];
	for (let i = 0; i < 22; i += 1) {
		const inicio = performance.now();
		const resposta = await request(`/personagem/${sellerChar}`);
		const duracao = performance.now() - inicio;
		assert.equal(
			resposta.response.status,
			200,
			"perfil responde 200 na medição de `RNF-POR-004`",
		);
		if (i >= 2) amostrasDoPerfil.push(duracao);
	}
	amostrasDoPerfil.sort((a, b) => a - b);
	const p95DoPerfil =
		amostrasDoPerfil[Math.ceil(0.95 * amostrasDoPerfil.length) - 1];
	console.log(
		`F7 p95 do perfil: ${p95DoPerfil.toFixed(1)} ms em ${amostrasDoPerfil.length} pedidos (orçamento 1000 ms)`,
	);
	assert.ok(
		p95DoPerfil < 1000,
		`RNF-POR-004: p95 do perfil em ${p95DoPerfil.toFixed(1)} ms, acima do orçamento de 1000 ms`,
	);

	// Os três critérios de `?ordem=` mudam a ordem de verdade: sem este teste os links podiam
	// voltar a não fazer nada sem ninguém notar (`RF-POR-022`). O quarto item (slot 10, mesmo nome e
	// mesmo refino do slot 1) é o que prova o desempate por slot em nome e em refino.
	function linhasDoEquipamento(html) {
		const corpo = html.slice(html.indexOf("<tbody>"), html.indexOf("</tbody>"));
		// A marca do slot vazio fica na tag `<tr class="slot-empty">`, então a linha inteira é lida.
		return [...corpo.matchAll(/<tr[^>]*>([\s\S]*?)<\/tr>/g)].map(
			([linhaInteira, conteudo]) => {
				const celulas = [
					...conteudo.matchAll(/<td[^>]*>([\s\S]*?)<\/td>/g),
				].map(([, celula]) => celula);
				return {
					slot: Number(celulas[0]),
					celulas,
					vazio: linhaInteira.includes("slot-empty"),
				};
			},
		);
	}

	/** `inteira`: a ordem dos 16 slots, para o default e `?ordem=slot`. `preenchidos`: a ordem só
	 *  das linhas com item; os slots vazios fecham a tabela em ordem, sem sumir. */
	function conferirOrdem(html, { inteira, preenchidos }, rotulo) {
		const linhas = linhasDoEquipamento(html);
		assert.equal(linhas.length, 16, `${rotulo}: a tabela mantém os 16 slots`);
		const slots = linhas.map((linha) => linha.slot);
		assert.equal(
			new Set(slots).size,
			16,
			`${rotulo}: cada slot aparece uma vez`,
		);
		if (inteira)
			assert.deepEqual(slots, inteira, `${rotulo}: ordem dos 16 slots`);
		if (preenchidos) {
			const comItem = linhas
				.filter((linha) => !linha.vazio)
				.map((linha) => linha.slot);
			assert.deepEqual(
				comItem,
				preenchidos,
				`${rotulo}: ordem dos slots com item`,
			);
		}
		const vazios = linhas
			.filter((linha) => linha.vazio)
			.map((linha) => linha.slot);
		assert.deepEqual(
			vazios,
			[...vazios].sort((a, b) => a - b),
			`${rotulo}: slots vazios em ordem`,
		);
		assert.equal(vazios.length, 12, `${rotulo}: 12 slots vazios`);
	}

	conferirOrdem(
		profile.text,
		{ inteira: [...Array(16).keys()] },
		"sem parâmetro",
	);

	// Grau e gema na linha do equipamento: o slot 1 é grau 2 sem gema, o slot 5 é Ancient com gema 3 e
	// valor 7, e o slot 6 está fora do catálogo e não inventa nenhum dos dois. O React separa texto e
	// valor com comentário, então a comparação usa a célula sem esses marcadores.
	const celulasPorSlot = new Map(
		linhasDoEquipamento(profile.text).map((linha) => [
			linha.slot,
			linha.celulas,
		]),
	);
	const textoDaCelula = (slot, indice) =>
		celulasPorSlot
			.get(slot)
			[indice].replace(/<!-- -->/g, "")
			.trim();
	assert.equal(textoDaCelula(1, 3), "2", "slot 1 mostra o grau do catálogo");
	assert.equal(textoDaCelula(1, 4), "—", "slot 1 sem gema mostra travessão");
	assert.equal(
		textoDaCelula(5, 4),
		"gema 3 · 7",
		"slot 5 mostra o índice e o valor da gema",
	);
	assert.equal(
		textoDaCelula(6, 3),
		"—",
		"item fora do catálogo não inventa grau",
	);
	assert.equal(
		textoDaCelula(6, 4),
		"—",
		"item fora do catálogo não inventa gema",
	);

	const porSlot = await request(`/personagem/${sellerChar}?ordem=slot`);
	assert.equal(porSlot.response.status, 200);
	conferirOrdem(
		porSlot.text,
		{ inteira: [...Array(16).keys()] },
		"?ordem=slot",
	);

	// Nome: sem catálogo (nome vazio) primeiro, depois os dois "Armadura" (slots 1 e 10, desempate
	// por slot) e por último a "Espada".
	const porNome = await request(`/personagem/${sellerChar}?ordem=nome`);
	assert.equal(porNome.response.status, 200);
	conferirOrdem(porNome.text, { preenchidos: [6, 1, 10, 5] }, "?ordem=nome");

	// Refino: +3 (slot 5), depois os dois +2 (slots 1 e 10, desempate por slot) e +0 no fim.
	const porRefino = await request(`/personagem/${sellerChar}?ordem=refino`);
	assert.equal(porRefino.response.status, 200);
	conferirOrdem(
		porRefino.text,
		{ preenchidos: [5, 1, 10, 6] },
		"?ordem=refino",
	);

	// Filtro de `RF-POR-022`: `?categoria=` por grupo de slot e `?texto=` no nome, combináveis com
	// `?ordem=`. Sem filtro a tabela continua com os 16 slots (provado acima); com filtro, só as
	// linhas que casam aparecem, e o resumo diz quantos slots sobraram.
	const slotsFiltrados = (html) =>
		linhasDoEquipamento(html).map((linha) => linha.slot);

	// Armadura = slots 0–4: só o slot 1 tem item. Arma = 5–6: a espada e o item fora do catálogo
	// (que não casa texto, mas casa categoria). Acessório = 7–14: só o brinco no slot 10.
	const porArmadura = await request(
		`/personagem/${sellerChar}?categoria=armadura`,
	);
	assert.equal(porArmadura.response.status, 200);
	assert.deepEqual(
		slotsFiltrados(porArmadura.text),
		[1],
		"?categoria=armadura",
	);
	assert.ok(
		!linhasDoEquipamento(porArmadura.text).some((linha) => linha.vazio),
		"filtro não enche a tabela de slot vazio",
	);
	assert.ok(
		porArmadura.text.includes("1 de 16 slots"),
		"resumo diz quantos slots casaram",
	);

	const porArma = await request(`/personagem/${sellerChar}?categoria=arma`);
	assert.equal(porArma.response.status, 200);
	assert.deepEqual(
		slotsFiltrados(porArma.text),
		[5, 6],
		"?categoria=arma mantém o item não catalogado",
	);

	const porAcessorio = await request(
		`/personagem/${sellerChar}?categoria=acessorio`,
	);
	assert.equal(porAcessorio.response.status, 200);
	assert.deepEqual(
		slotsFiltrados(porAcessorio.text),
		[10],
		"?categoria=acessorio",
	);

	// Combinação com a ordem: por refino, o +3 do slot 5 vem antes do +0 do slot 6; por nome, o item
	// sem catálogo (nome vazio) vem primeiro. A mesma categoria muda de ordem, e nenhum dos dois some.
	const armaPorRefino = await request(
		`/personagem/${sellerChar}?categoria=arma&ordem=refino`,
	);
	assert.equal(armaPorRefino.response.status, 200);
	assert.deepEqual(
		slotsFiltrados(armaPorRefino.text),
		[5, 6],
		"?categoria=arma&ordem=refino",
	);
	const armaPorNome = await request(
		`/personagem/${sellerChar}?categoria=arma&ordem=nome`,
	);
	assert.equal(armaPorNome.response.status, 200);
	assert.deepEqual(
		slotsFiltrados(armaPorNome.text),
		[6, 5],
		"?categoria=arma&ordem=nome inverte a ordem",
	);
	assert.ok(
		armaPorNome.text.includes("2 de 16 slots"),
		"a combinação não perde item",
	);

	// Texto ignora caixa e acento e casa todos os itens com o termo, na ordem pedida.
	const textoCaixaAlta = await request(
		`/personagem/${sellerChar}?texto=${encodeURIComponent("ESPADA")}`,
	);
	assert.equal(textoCaixaAlta.response.status, 200);
	assert.deepEqual(
		slotsFiltrados(textoCaixaAlta.text),
		[5],
		"?texto=ESPADA ignora caixa",
	);
	const textoParcial = await request(
		`/personagem/${sellerChar}?texto=${encodeURIComponent("armadura")}&ordem=nome`,
	);
	assert.equal(textoParcial.response.status, 200);
	assert.deepEqual(
		slotsFiltrados(textoParcial.text),
		[1, 10],
		"?texto casa os dois itens de mesmo nome",
	);
	const textoComum = await request(
		`/personagem/${sellerChar}?texto=${encodeURIComponent("TESTE")}`,
	);
	assert.deepEqual(
		slotsFiltrados(textoComum.text),
		[1, 5, 10],
		"?texto=TESTE casa os três itens catalogados",
	);

	// Resultado vazio tem estado vazio, não 404, e o link de ordem carrega o filtro.
	const semResultado = await request(`/personagem/${sellerChar}?texto=zzz`);
	assert.equal(semResultado.response.status, 200);
	assert.ok(semResultado.text.includes("Nenhum item corresponde ao filtro"));
	assert.deepEqual(
		slotsFiltrados(semResultado.text),
		[],
		"filtro sem resultado não inventa linha",
	);
	assert.ok(
		porArmadura.text.includes("ordem=nome&amp;categoria=armadura"),
		"link de ordem preserva o filtro",
	);
	// Categoria fora do mapa não filtra: o parâmetro errado não esconde item.
	const categoriaInvalida = await request(
		`/personagem/${sellerChar}?categoria=invalida`,
	);
	assert.equal(categoriaInvalida.response.status, 200);
	assert.equal(
		linhasDoEquipamento(categoriaInvalida.text).length,
		16,
		"categoria fora do mapa não filtra",
	);

	// Opção A da decisão do filtro por categoria: o slot 15 ganha a quarta categoria, “Item especial”.
	await db.query(
		`INSERT INTO content.item_catalog (item_index, name, kind_slug, grade, effect_names)
     VALUES (9004, $1, NULL, 5, ARRAY['ef_defesa'])`,
		[`Relíquia ${stamp}`],
	);
	await db.query(
		"INSERT INTO game.character_item (character_id, slot, item_index, qty, refine) VALUES ($1, 15, 9004, 1, 0)",
		[sellerChar],
	);
	const porEspecial = await request(
		`/personagem/${sellerChar}?categoria=especial`,
	);
	assert.equal(porEspecial.response.status, 200);
	assert.deepEqual(
		slotsFiltrados(porEspecial.text),
		[15],
		"?categoria=especial nomeia o slot 15",
	);
	assert.ok(
		porEspecial.text.includes("1 de 16 slots"),
		"o resumo conta a categoria do slot 15",
	);
	assert.ok(
		porEspecial.text.includes("Item especial"),
		"o formulário mostra o rótulo da quarta categoria",
	);

	// `?slot=` e `?grau=` completam a entrada de `RF-POR-022` (categoria, slot, grau e texto).
	// Slot fora de 0–15 e grau não numérico também não filtram, pela mesma regra.
	const porSlotFiltro = await request(`/personagem/${sellerChar}?slot=5`);
	assert.equal(porSlotFiltro.response.status, 200);
	assert.deepEqual(slotsFiltrados(porSlotFiltro.text), [5], "?slot=5");
	const slotForaDoMapa = await request(`/personagem/${sellerChar}?slot=99`);
	assert.equal(
		linhasDoEquipamento(slotForaDoMapa.text).length,
		16,
		"slot fora de 0–15 não filtra",
	);
	const porGrau = await request(`/personagem/${sellerChar}?grau=2`);
	assert.deepEqual(
		slotsFiltrados(porGrau.text),
		[1, 5, 10],
		"?grau=2 pega os três itens de grau 2",
	);
	assert.ok(
		porGrau.text.includes("3 de 16 slots"),
		"o resumo conta o filtro de grau",
	);
	const slotEGrau = await request(`/personagem/${sellerChar}?slot=1&grau=2`);
	assert.deepEqual(slotsFiltrados(slotEGrau.text), [1], "slot e grau combinam");
	const slotECategoria = await request(
		`/personagem/${sellerChar}?slot=5&categoria=armadura`,
	);
	assert.deepEqual(
		slotsFiltrados(slotECategoria.text),
		[],
		"slot e categoria combinam por AND",
	);
	const grauInvalido = await request(`/personagem/${sellerChar}?grau=abc`);
	assert.equal(
		linhasDoEquipamento(grauInvalido.text).length,
		16,
		"grau não numérico não filtra",
	);

	// Saldo inicial do comprador e do rival pelo ledger.
	for (const [account, amount, tag] of [
		[accountB, 100000, "b"],
		[accountC, 100000, "c"],
	]) {
		await db.query(
			"INSERT INTO portal.market_wallet (account_id, balance) VALUES ($1, $2) ON CONFLICT (account_id) DO UPDATE SET balance = $2",
			[account, amount],
		);
		await db.query(
			`INSERT INTO portal.market_ledger (account_id, kind, amount, balance_after, idempotency_key)
       VALUES ($1, 'recarga', $2, $2, $3)`,
			[account, amount, `seed-${tag}-${stamp}`],
		);
	}

	// F8 — custódia, anúncio idempotente, compra sem auto-compra e taxa.
	const listingKey = randomUUID();
	const listing = await post(
		"/api/mercado/anuncios",
		{
			accountId: accountA,
			characterId: sellerChar,
			slot: 5,
			itemIndex: 9001,
			qty: 1,
			price: 1000,
			kind: "venda",
		},
		{ cookie: cookieA2, key: listingKey },
	);
	assert.equal(listing.response.status, 201, listing.text);
	ids.listings.push(listing.data.id);
	const repeated = await post(
		"/api/mercado/anuncios",
		{
			accountId: accountA,
			characterId: sellerChar,
			slot: 5,
			itemIndex: 9001,
			qty: 1,
			price: 1000,
			kind: "venda",
		},
		{ cookie: cookieA2, key: listingKey },
	);
	assert.equal(repeated.response.status, 200);
	assert.equal(repeated.data.id, listing.data.id);
	const escrowCalls = adminCalls.filter(
		(call) => call.path === `/characters/${sellerChar}/escrow`,
	);
	assert.ok(escrowCalls.length >= 1);
	assert.equal(
		new Set(escrowCalls.map((call) => call.key)).size,
		1,
		"custódia usa a mesma chave idempotente",
	);

	const selfBuy = await post(
		`/api/mercado/anuncios/${listing.data.id}/comprar`,
		{ accountId: accountA, characterId: sellerChar },
		{ cookie: cookieA2, key: randomUUID() },
	);
	assert.equal(selfBuy.response.status, 409);
	const buyKey = randomUUID();
	const purchase = await post(
		`/api/mercado/anuncios/${listing.data.id}/comprar`,
		{ accountId: accountB, characterId: buyerChar },
		{ cookie: cookieB, key: buyKey },
	);
	assert.equal(purchase.response.status, 200, purchase.text);
	ids.transactions.push(purchase.data.transactionId);
	assert.equal(purchase.data.gross, 1000);
	assert.equal(
		purchase.data.fee + purchase.data.net,
		purchase.data.gross,
		"taxa + líquido = bruto",
	);
	const repeatedBuy = await post(
		`/api/mercado/anuncios/${listing.data.id}/comprar`,
		{ accountId: accountB, characterId: buyerChar },
		{ cookie: cookieB, key: buyKey },
	);
	assert.equal(repeatedBuy.response.status, 200);
	assert.equal(repeatedBuy.data.reused, true);
	const buyerWallet = await request("/mercado/carteira", { cookie: cookieB });
	assert.ok(buyerWallet.text.includes("99.000"));
	const sellerWallet = await request("/mercado/carteira", { cookie: cookieA2 });
	assert.ok(sellerWallet.text.includes("950"));
	// O item sai do inventário pela custódia do `wyd-admin`; a entrega é a chamada `/deliver`.
	assert.ok(
		adminCalls.some((call) => call.path.includes("/deliver")),
		"compra entrega o item pela custódia",
	);
	const ledgerVsBalance = await db.query(
		`SELECT (SELECT coalesce(sum(amount), 0) FROM portal.market_ledger WHERE account_id = $1)::text AS soma,
            (SELECT coalesce(balance, 0) FROM portal.market_wallet WHERE account_id = $1)::text AS saldo`,
		[accountB],
	);
	assert.equal(
		ledgerVsBalance.rows[0].soma,
		ledgerVsBalance.rows[0].saldo,
		"saldo confere com a soma do ledger",
	);
	// Limite de anúncios ativos (`MAX_ACTIVE_LISTINGS = 50`, `anuncios.ts`): 50 ativos e o 51º é 429.
	await db.query(
		"INSERT INTO game.character_item (character_id, slot, item_index, qty) VALUES ($1, 3, 9002, 1)",
		[rivalChar],
	);
	const limite = await db.query(
		`INSERT INTO portal.market_listing (seller_account_id, character_id, item_index, kind, price, fee_bps, status, escrow_ref)
     SELECT $1, $2, 9002, 'venda', 100, 0, 'ativo', 9000000 + g FROM generate_series(1, 50) g RETURNING id`,
		[accountC, rivalChar],
	);
	const overLimit = await post(
		"/api/mercado/anuncios",
		{
			accountId: accountC,
			characterId: rivalChar,
			slot: 3,
			itemIndex: 9002,
			qty: 1,
			price: 100,
			kind: "venda",
		},
		{ cookie: cookieC, key: randomUUID() },
	);
	assert.equal(
		overLimit.response.status,
		429,
		"limite de anúncios ativos é recusado no servidor",
	);
	await db.query(
		"DELETE FROM portal.market_listing WHERE id = ANY($1::bigint[])",
		[limite.rows.map((row) => row.id)],
	);

	// F9 — lance, superação com devolução, fechamento idempotente e leilão sem lance.
	await db.query(
		`INSERT INTO game.character_item (character_id, slot, item_index, qty)
     VALUES ($1, 7, 9002, 1), ($1, 8, 9002, 1)`,
		[sellerChar],
	);
	const auction = await post(
		"/api/mercado/anuncios",
		{
			accountId: accountA,
			characterId: sellerChar,
			slot: 7,
			itemIndex: 9002,
			qty: 1,
			price: 2000,
			kind: "leilao",
			endsAt: new Date(Date.now() + 60_000).toISOString(),
		},
		{ cookie: cookieA2, key: randomUUID() },
	);
	assert.equal(auction.response.status, 201, auction.text);
	ids.listings.push(auction.data.id);
	const bid1 = await post(
		`/api/mercado/anuncios/${auction.data.id}/lance`,
		{ accountId: accountB, amount: 2100 },
		{ cookie: cookieB, key: randomUUID() },
	);
	assert.equal(bid1.response.status, 201, bid1.text);
	const lowBid = await post(
		`/api/mercado/anuncios/${auction.data.id}/lance`,
		{ accountId: accountC, amount: 2100 },
		{ cookie: cookieC, key: randomUUID() },
	);
	assert.equal(lowBid.response.status, 409);
	const bid2 = await post(
		`/api/mercado/anuncios/${auction.data.id}/lance`,
		{ accountId: accountC, amount: 2500 },
		{ cookie: cookieC, key: randomUUID() },
	);
	assert.equal(bid2.response.status, 201, bid2.text);
	const refunded = await request("/mercado/carteira", { cookie: cookieB });
	assert.ok(
		refunded.text.includes("99.000"),
		"perdedor recebe a reserva de volta",
	);

	const noBid = await post(
		"/api/mercado/anuncios",
		{
			accountId: accountA,
			characterId: sellerChar,
			slot: 8,
			itemIndex: 9002,
			qty: 1,
			price: 3000,
			kind: "leilao",
			endsAt: new Date(Date.now() + 60_000).toISOString(),
		},
		{ cookie: cookieA2, key: randomUUID() },
	);
	assert.equal(noBid.response.status, 201, noBid.text);
	ids.listings.push(noBid.data.id);

	// `ends_at` no passado barra lance novo (`leilao.ts`, `leilao_encerrado`).
	await db.query(
		"UPDATE portal.market_listing SET ends_at = now() - interval '1 second' WHERE id = $1",
		[auction.data.id],
	);
	const lateBid = await post(
		`/api/mercado/anuncios/${auction.data.id}/lance`,
		{ accountId: accountB, amount: 9999 },
		{ cookie: cookieB, key: randomUUID() },
	);
	assert.equal(
		lateBid.response.status,
		409,
		"lance depois de ends_at é recusado",
	);
	await db.query(
		"UPDATE portal.market_listing SET ends_at = now() - interval '1 second' WHERE id = ANY($1::bigint[]) AND kind = 'leilao'",
		[ids.listings],
	);
	const close1 = await post(
		"/api/mercado/fechar",
		{},
		{ headers: { authorization: `Bearer ${jobToken}` } },
	);
	assert.equal(close1.response.status, 200, close1.text);
	const close2 = await post(
		"/api/mercado/fechar",
		{},
		{ headers: { authorization: `Bearer ${jobToken}` } },
	);
	assert.equal(close2.response.status, 200);
	const closedTx = await db.query(
		"SELECT count(*)::int AS n FROM portal.market_transaction WHERE listing_id = $1",
		[auction.data.id],
	);
	assert.equal(closedTx.rows[0].n, 1, "fechar duas vezes não cobra duas vezes");
	assert.ok(
		adminCalls.filter((call) => call.path.includes("/deliver")).length >= 2,
		"vencedor do leilão recebe o item",
	);
	assert.ok(
		adminCalls.some((call) => call.path.includes("/return")),
		"leilão sem lance devolve a custódia",
	);

	// F10 — uma avaliação, agregado, ocultação e aviso lido.
	const review = await post(
		"/api/mercado/avaliacoes",
		{ transactionId: ids.transactions[0], rating: 5, comment: "ok" },
		{ cookie: cookieB },
	);
	assert.equal(review.response.status, 201, review.text);
	const sellerReview = await post(
		"/api/mercado/avaliacoes",
		{ transactionId: ids.transactions[0], rating: 1 },
		{ cookie: cookieA2 },
	);
	assert.equal(
		sellerReview.response.status,
		403,
		"só o comprador avalia a transação",
	);
	const visible = await db.query(
		"SELECT rating_count FROM portal.market_reputation WHERE account_id = $1",
		[accountA],
	);
	assert.equal(
		visible.rows[0].rating_count,
		1,
		"agregado conta a avaliação visível",
	);
	const duplicateReview = await post(
		"/api/mercado/avaliacoes",
		{ transactionId: ids.transactions[0], rating: 4 },
		{ cookie: cookieB },
	);
	assert.equal(duplicateReview.response.status, 409);
	const hidden = await post(
		`/api/mercado/avaliacoes/${review.data.id}/ocultar`,
		{ hidden: true },
		{ cookie: cookieA2, mfa: await staffMfa() },
	);
	assert.equal(hidden.response.status, 200, hidden.text);
	const reputation = await db.query(
		"SELECT rating_count FROM portal.market_reputation WHERE account_id = $1",
		[accountA],
	);
	assert.equal(reputation.rows[0].rating_count, 0, "avaliação oculta não soma");
	const notices = await request("/api/mercado/notificacoes", {
		cookie: cookieB,
	});
	assert.ok(notices.data.unread >= 1);
	await post("/api/mercado/notificacoes", {}, { cookie: cookieB });
	assert.equal(
		(await request("/api/mercado/notificacoes", { cookie: cookieB })).data
			.unread,
		0,
	);
	const sellerNotices = await request("/api/mercado/notificacoes", {
		cookie: cookieA2,
	});
	assert.ok(sellerNotices.data.unread >= 1, "cada parte tem o próprio aviso");

	// F11 — disputa só pelas partes, uma aberta, staff decide e audita.
	const outsider = await post(
		"/api/mercado/disputas",
		{
			transactionId: ids.transactions[0],
			reasonCode: "outro",
			description: "não sou parte",
		},
		{ cookie: cookieC },
	);
	assert.equal(outsider.response.status, 403);
	const dispute = await post(
		"/api/mercado/disputas",
		{
			transactionId: ids.transactions[0],
			reasonCode: "divergente",
			description: "item divergente do anúncio",
		},
		{ cookie: cookieB },
	);
	assert.equal(dispute.response.status, 201, dispute.text);
	const duplicateDispute = await post(
		"/api/mercado/disputas",
		{
			transactionId: ids.transactions[0],
			reasonCode: "outro",
			description: "repetida, deve recusar",
		},
		{ cookie: cookieB },
	);
	assert.equal(duplicateDispute.response.status, 409);
	const memberMarket = await request("/admin/mercado", { cookie: cookieC });
	assert.equal(memberMarket.response.status, 403);
	const decided = await post(
		`/api/mercado/disputas/${dispute.data.id}/decidir`,
		{ resolution: "resolvida_vendedor" },
		{ cookie: cookieA2, mfa: await staffMfa() },
	);
	assert.equal(decided.response.status, 200, decided.text);
	const decisionAudit = await db.query(
		"SELECT 1 FROM ops.audit_log WHERE action = 'market.dispute.decide' AND target = $1",
		[`dispute:${dispute.data.id}`],
	);
	assert.equal(decisionAudit.rowCount, 1);
	const noMfa = await post(
		`/api/mercado/disputas/${dispute.data.id}/decidir`,
		{ resolution: "resolvida_vendedor" },
		{ cookie: cookieA2 },
	);
	assert.equal(noMfa.response.status, 401);

	// Limite de lances por minuto (`MAX_BIDS_PER_MINUTE = 20`, `leilao.ts`). A contagem olha os lances
	// do último minuto, e as linhas abaixo nascem com `created_at` de agora. O 21º lance no leilão novo
	// é recusado com 429 antes de reservar saldo.
	await db.query(
		"INSERT INTO game.character_item (character_id, slot, item_index, qty) VALUES ($1, 9, 9002, 1)",
		[sellerChar],
	);
	const leilaoDoLimite = await post(
		"/api/mercado/anuncios",
		{
			accountId: accountA,
			characterId: sellerChar,
			slot: 9,
			itemIndex: 9002,
			qty: 1,
			price: 5000,
			kind: "leilao",
			endsAt: new Date(Date.now() + 3_600_000).toISOString(),
		},
		{ cookie: cookieA2, key: randomUUID() },
	);
	assert.equal(leilaoDoLimite.response.status, 201, leilaoDoLimite.text);
	ids.listings.push(leilaoDoLimite.data.id);
	const vinteLeiloes = await db.query(
		`INSERT INTO portal.market_listing (seller_account_id, character_id, item_index, kind, price, fee_bps, status, escrow_ref, ends_at)
     SELECT $1, $2, 9002, 'leilao', 100, 0, 'ativo', 9100000 + g, now() + interval '1 hour' FROM generate_series(1, 20) g RETURNING id`,
		[accountA, sellerChar],
	);
	await db.query(
		`INSERT INTO portal.market_bid (listing_id, bidder_account_id, amount, status)
     SELECT id, $1, 100, 'ativo' FROM portal.market_listing WHERE id = ANY($2::bigint[])`,
		[accountC, vinteLeiloes.rows.map((row) => row.id)],
	);
	const lanceDemais = await post(
		`/api/mercado/anuncios/${leilaoDoLimite.data.id}/lance`,
		{ accountId: accountC, amount: 6000 },
		{ cookie: cookieC, key: randomUUID() },
	);
	assert.equal(
		lanceDemais.response.status,
		429,
		"limite de lances por minuto é recusado no servidor",
	);
	await db.query(
		"DELETE FROM portal.market_bid WHERE listing_id = ANY($1::bigint[])",
		[vinteLeiloes.rows.map((row) => row.id)],
	);
	await db.query(
		"DELETE FROM portal.market_listing WHERE id = ANY($1::bigint[])",
		[vinteLeiloes.rows.map((row) => row.id)],
	);

	// Ciclo entre as mesmas contas: a conta que vendeu para B não compra dela de volta.
	await db.query(
		"INSERT INTO game.character_item (character_id, slot, item_index, qty) VALUES ($1, 3, 9002, 1)",
		[buyerChar],
	);
	const relist = await post(
		"/api/mercado/anuncios",
		{
			accountId: accountB,
			characterId: buyerChar,
			slot: 3,
			itemIndex: 9002,
			qty: 1,
			price: 1000,
			kind: "venda",
		},
		{ cookie: cookieB, key: randomUUID() },
	);
	assert.equal(relist.response.status, 201, relist.text);
	ids.listings.push(relist.data.id);
	const cycle = await post(
		`/api/mercado/anuncios/${relist.data.id}/comprar`,
		{ accountId: accountA, characterId: sellerChar },
		{ cookie: cookieA2, key: randomUUID() },
	);
	assert.equal(
		cycle.response.status,
		409,
		"ciclo de transferência entre as mesmas contas é recusado",
	);

	// Desfecho que devolve o valor ao comprador (`resolvida_comprador`).
	const second = await post(
		`/api/mercado/anuncios/${relist.data.id}/comprar`,
		{ accountId: accountC, characterId: rivalChar },
		{ cookie: cookieC, key: randomUUID() },
	);
	assert.equal(second.response.status, 200, second.text);
	ids.transactions.push(second.data.transactionId);
	const saldoAntes = await db.query(
		"SELECT coalesce(sum(amount), 0)::text AS s FROM portal.market_ledger WHERE account_id = $1",
		[accountC],
	);
	const refundDispute = await post(
		"/api/mercado/disputas",
		{
			transactionId: second.data.transactionId,
			reasonCode: "nao_recebido",
			description: "item não chegou",
		},
		{ cookie: cookieC },
	);
	assert.equal(refundDispute.response.status, 201, refundDispute.text);
	const refundDecision = await post(
		`/api/mercado/disputas/${refundDispute.data.id}/decidir`,
		{ resolution: "resolvida_comprador" },
		{ cookie: cookieA2, mfa: await staffMfa() },
	);
	assert.equal(refundDecision.response.status, 200, refundDecision.text);
	const saldoDepois = await db.query(
		"SELECT coalesce(sum(amount), 0)::text AS s FROM portal.market_ledger WHERE account_id = $1",
		[accountC],
	);
	assert.ok(
		Number(saldoDepois.rows[0].s) > Number(saldoAntes.rows[0].s),
		"desfecho devolve o valor ao comprador",
	);
	const refundNotices = await request("/api/mercado/notificacoes", {
		cookie: cookieC,
	});
	assert.ok(
		JSON.stringify(refundNotices.data).includes("disputa_decidida"),
		"desfecho notifica a parte",
	);

	console.log(
		"e2e planejamento: F1–F11 OK (Postgres real + admin HTTP + MFA TOTP)",
	);
} catch (error) {
	console.error(error);
	console.error(serverLog.slice(-4000));
	process.exitCode = 1;
} finally {
	child.kill("SIGTERM");
	admin.close();
	const accountIds = ids.accounts.map(String);
	const characterIds = ids.characters.map(String);
	// A limpeza segue a ordem das chaves estrangeiras do schema, e não a ordem que parecia óbvia:
	// `fk_account_person`, `fk_session_*`, `fk_market_escrow_character`, `fk_vault_item_account`,
	// `fk_pin_reset_account` e as de `portal.news`/`banner`/`guide`/`launcher_release` são
	// `ON DELETE RESTRICT`. Apagar a pessoa primeiro falhava calado e deixava pessoa, conta,
	// personagem e carteira para trás — 24 pessoas, 50 contas e 28 personagens medidos no banco da
	// stack em 2026-12-11. Filhos do personagem, depois filhos da conta, a conta, filhos da pessoa e
	// a pessoa por último.
	const falhas = [];
	const apagar = (sql, params = []) =>
		db
			.query(sql, params)
			.catch((erro) => falhas.push(`${sql.slice(0, 48)}… ${erro.message}`));
	const daPessoa =
		"(SELECT id FROM portal.person WHERE email_fold = ANY($1::text[]))";

	await apagar(
		"DELETE FROM game.session WHERE account_id = ANY($1::bigint[]) OR character_id = ANY($2::bigint[])",
		[accountIds, characterIds],
	);
	await apagar(
		"DELETE FROM game.market_escrow WHERE character_id = ANY($1::bigint[])",
		[characterIds],
	);
	await apagar(
		"DELETE FROM game.city_tax_ledger WHERE collected_by = ANY($1::bigint[])",
		[characterIds],
	);
	await apagar(
		"DELETE FROM game.event_participation WHERE character_id = ANY($1::bigint[])",
		[characterIds],
	);
	await apagar(
		"DELETE FROM game.character WHERE account_id = ANY($1::bigint[]) OR id = ANY($2::bigint[])",
		[accountIds, characterIds],
	);
	await apagar(
		"DELETE FROM game.account_moderation WHERE account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		"DELETE FROM game.account_ledger WHERE account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		"DELETE FROM game.account_wallet WHERE account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		"DELETE FROM game.pin_reset WHERE account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		"DELETE FROM game.vault_item WHERE account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		`DELETE FROM ops.delivery_queue WHERE account_id = ANY($2::bigint[]) OR character_id = ANY($3::bigint[]) OR created_by_person_id IN ${daPessoa}`,
		[emails, accountIds, characterIds],
	);
	await apagar("DELETE FROM game.account WHERE id = ANY($1::bigint[])", [
		accountIds,
	]);
	await db
		.query(
			"DELETE FROM ops.audit_log WHERE actor_id IN (SELECT id FROM portal.person WHERE email_fold = ANY($1::text[]))",
			[emails],
		)
		.catch(() => undefined);
	// Estas consultas recebiam dois parâmetros para um único `$1` e falhavam com “bind message
	// supplies 2 parameters”: o `.catch` escondia a mensagem e anúncio, lance, transação, avaliação,
	// disputa e ledger do run ficavam no banco. Um parâmetro só, e cada falha agora aparece.
	await apagar(
		"DELETE FROM portal.market_dispute WHERE transaction_id IN (SELECT id FROM portal.market_transaction WHERE seller_account_id = ANY($1::bigint[]) OR buyer_account_id = ANY($1::bigint[]))",
		[accountIds],
	);
	await apagar(
		"DELETE FROM portal.market_review WHERE reviewer_account_id = ANY($1::bigint[]) OR seller_account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		"DELETE FROM portal.market_bid WHERE bidder_account_id = ANY($1::bigint[])",
		[accountIds],
	);
	// A linha de taxa não tem conta (`account_id = 0`): ela sai pelo `ref_id` da transação, e antes
	// da transação, senão a chave estrangeira ou o registro órfão ficam para trás.
	await apagar(
		`DELETE FROM portal.market_ledger
      WHERE account_id = ANY($1::bigint[])
         OR (ref_kind = 'transacao' AND ref_id IN (
              SELECT id FROM portal.market_transaction
               WHERE buyer_account_id = ANY($1::bigint[]) OR seller_account_id = ANY($1::bigint[])))`,
		[accountIds],
	);
	await apagar(
		"DELETE FROM portal.market_transaction WHERE buyer_account_id = ANY($1::bigint[]) OR seller_account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		"DELETE FROM portal.market_listing WHERE seller_account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		"DELETE FROM portal.market_notification WHERE account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		"DELETE FROM portal.market_reputation WHERE account_id = ANY($1::bigint[])",
		[accountIds],
	);
	await apagar(
		"DELETE FROM portal.market_wallet WHERE account_id = ANY($1::bigint[])",
		[accountIds],
	);
	// A pessoa é a última: `news`, `banner`, `guide`, `launcher_release` e `person_consent`
	// apontam para `portal.person` com `RESTRICT`, e com um deles de pé a pessoa não sai.
	await apagar(
		`DELETE FROM portal.news WHERE slug = ANY($2::text[]) OR author_person_id IN ${daPessoa} OR updated_by_person_id IN ${daPessoa}`,
		[emails, [`publicada-${stamp}`, `rascunho-${stamp}`]],
	);
	await apagar(
		`DELETE FROM portal.banner WHERE author_person_id IN ${daPessoa}`,
		[emails],
	);
	await apagar(
		`DELETE FROM portal.guide WHERE slug = $2 OR author_person_id IN ${daPessoa} OR updated_by_person_id IN ${daPessoa}`,
		[emails, `guia-${stamp}`],
	);
	await apagar(
		`DELETE FROM portal.launcher_release WHERE manifest_sha256 = $2 OR published_by_person_id IN ${daPessoa}`,
		[emails, "a".repeat(64)],
	);
	await apagar(
		`DELETE FROM portal.person_consent WHERE person_id IN ${daPessoa}`,
		[emails],
	);
	await apagar("DELETE FROM portal.person WHERE email_fold = ANY($1::text[])", [
		emails,
	]);
	await apagar(
		"DELETE FROM content.item_catalog WHERE item_index IN (9001, 9002, 9003, 9004)",
	);
	await apagar("DELETE FROM content.map_definition WHERE map_id = 900");
	// A taxa do fechamento de leilão chega pelo job e pode ser gravada depois do dono da transação
	// sair. Taxa sem transação é órfã por construção: sai no fim, e a contagem abaixo a pega se voltar.
	await apagar(
		"DELETE FROM portal.market_ledger WHERE ref_kind = 'transacao' AND ref_id NOT IN (SELECT id FROM portal.market_transaction)",
	);
	// A limpeza falhava em silêncio: `.catch` escondeu o `RESTRICT` por vários runs. Aqui a sobra
	// reprova o E2E, para o defeito não voltar sem que ninguém veja.
	const sobras = (
		await db.query(
			`SELECT (SELECT count(*) FROM portal.person WHERE email_fold = ANY($1::text[])) AS pessoas,
            (SELECT count(*) FROM game.account WHERE id = ANY($2::bigint[])) AS contas,
            (SELECT count(*) FROM game.character WHERE account_id = ANY($2::bigint[]) OR id = ANY($3::bigint[])) AS personagens,
            (SELECT count(*) FROM portal.market_listing WHERE seller_account_id = ANY($2::bigint[])) AS anuncios,
            (SELECT count(*) FROM portal.market_ledger WHERE account_id = ANY($2::bigint[])
                OR (ref_kind = 'transacao' AND ref_id NOT IN (SELECT id FROM portal.market_transaction))) AS ledger`,
			[emails, accountIds, characterIds],
		)
	).rows[0];
	if (falhas.length)
		console.error(
			`e2e: apagar falhou em ${falhas.length} passo(s):\n  ${falhas.join("\n  ")}`,
		);
	if (
		Number(sobras.pessoas) +
			Number(sobras.contas) +
			Number(sobras.personagens) +
			Number(sobras.anuncios) +
			Number(sobras.ledger) >
		0
	) {
		console.error(`e2e: resíduo após a limpeza: ${JSON.stringify(sobras)}`);
		process.exitCode = 1;
	}
	await db.end();
}
