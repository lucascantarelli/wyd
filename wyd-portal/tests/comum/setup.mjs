import { spawn } from "node:child_process";
import { randomBytes, randomUUID } from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";

import { Pool } from "pg";

export function criarAdminMock(_adminPort, db) {
	const escrows = new Map();
	let adminSequence = 1;
	const adminCalls = [];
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
						`INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash) VALUES ($1, $2, $3, $4, $5) RETURNING id, slot`,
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
						`UPDATE game.server_channel SET enabled = $3, maintenance = $4, max_players = $5, role = $6, updated_at = now() WHERE group_id = $1 AND channel = $2 RETURNING group_id, channel, enabled, max_players, maintenance, role`,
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
						`INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail) VALUES ('person', $1, 'admin.channel.update', $2, $3) RETURNING id`,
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

				// Sessão revogável do portal (`G3`): o gateway é o dono de `portal.person_session`.
				const sessaoNoCaminho = pathname.match(
					/^\/portal-sessions\/([0-9a-f]{64})$/,
				);
				if (request.method === "POST" && pathname === "/portal-sessions") {
					const corpo = body ? JSON.parse(body) : {};
					const criada = await db.query(
						`INSERT INTO portal.person_session (person_id, token_hash, ip, user_agent, expires_at)
             VALUES ($1::bigint, $2, $3::inet, $4, $5::timestamptz) RETURNING id`,
						[
							corpo.person_id,
							corpo.token_hash,
							corpo.ip ?? null,
							corpo.user_agent ?? "",
							corpo.expires_at,
						],
					);
					response.statusCode = 201;
					response.end(JSON.stringify({ id: criada.rows[0].id }));
					return;
				}
				if (sessaoNoCaminho && request.method === "GET") {
					const r = await db.query(
						`SELECT s.id, s.person_id, p.email, p.role::text AS role, pr.display_name, s.expires_at
               FROM portal.person_session s
               JOIN portal.person p ON p.id = s.person_id
               LEFT JOIN portal.person_profile pr ON pr.person_id = p.id
              WHERE s.token_hash = $1 AND s.revoked_at IS NULL
                AND s.expires_at > now() AND p.status = 'active'`,
						[sessaoNoCaminho[1]],
					);
					if (!r.rows[0]) {
						response.statusCode = 404;
						response.end(
							JSON.stringify({
								error: { code: "ADM_NOT_FOUND", trace_id: "mock" },
							}),
						);
						return;
					}
					response.end(JSON.stringify({ session: r.rows[0] }));
					return;
				}
				if (sessaoNoCaminho && request.method === "DELETE") {
					const r = await db.query(
						"UPDATE portal.person_session SET revoked_at = now() WHERE token_hash = $1 AND revoked_at IS NULL",
						[sessaoNoCaminho[1]],
					);
					response.end(JSON.stringify({ revoked: r.rowCount === 1 }));
					return;
				}
				const listaDeSessoes = pathname.match(
					/^\/portal-persons\/(\d+)\/sessions$/,
				);
				if (listaDeSessoes && request.method === "GET") {
					const r = await db.query(
						`SELECT id, created_at, last_seen_at, expires_at, user_agent
               FROM portal.person_session
              WHERE person_id = $1 AND revoked_at IS NULL AND expires_at > now()
              ORDER BY last_seen_at DESC`,
						[listaDeSessoes[1]],
					);
					response.end(JSON.stringify({ sessions: r.rows }));
					return;
				}
				if (listaDeSessoes && request.method === "DELETE") {
					const r = await db.query(
						"UPDATE portal.person_session SET revoked_at = now() WHERE person_id = $1 AND revoked_at IS NULL",
						[listaDeSessoes[1]],
					);
					response.end(JSON.stringify({ revoked: r.rowCount ?? 0 }));
					return;
				}
				const sessaoDaPessoa = pathname.match(
					/^\/portal-persons\/(\d+)\/sessions\/(\d+)$/,
				);
				if (sessaoDaPessoa && request.method === "DELETE") {
					const r = await db.query(
						"UPDATE portal.person_session SET revoked_at = now() WHERE id = $1 AND person_id = $2 AND revoked_at IS NULL",
						[sessaoDaPessoa[2], sessaoDaPessoa[1]],
					);
					response.end(JSON.stringify({ revoked: r.rowCount === 1 }));
					return;
				}

				if (request.method === "GET") {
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
					if (pathname === "/ranking") {
						const limit = Number(url.searchParams.get("limit") ?? 20);
						const r = await db.query(
							"SELECT id, name, class, level, exp, guild_name FROM portal.v_ranking ORDER BY level DESC, exp DESC, name LIMIT $1",
							[limit],
						);
						response.end(JSON.stringify({ data: r.rows }));
						return;
					}
					if (pathname === "/launcher") {
						const r = await db.query(
							"SELECT version, channel, manifest_url, manifest_sha256, notes_md, released_at FROM portal.launcher_release WHERE channel = 'stable' ORDER BY released_at DESC LIMIT 1",
						);
						if (!r.rows[0]) {
							response.statusCode = 404;
							response.end(JSON.stringify({ error: "not found" }));
							return;
						}
						response.end(JSON.stringify({ data: r.rows[0] }));
						return;
					}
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
					if (pathname === "/maps") {
						const r = await db.query(
							"SELECT map_id, name, region_id FROM content.map_definition ORDER BY map_id",
						);
						const maps = [];
						for (const row of r.rows) {
							const tr = await db.query(
								"SELECT id, to_map_id, to_x, to_y FROM content.teleport_route WHERE from_map_id = $1",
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
							"SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags FROM portal.v_character_equipment WHERE character_id = $1",
							[id],
						);
						const skills = await db.query(
							"SELECT category, skill_index, mastery FROM portal.v_character_skill WHERE character_id = $1",
							[id],
						);
						const equipRows = [];
						for (const r of equip.rows) {
							const item = (
								await db.query(
									"SELECT name, kind_slug, grade, effect_names FROM content.item_catalog WHERE item_index = $1",
									[r.item_index],
								)
							).rows[0];
							let effectNames = [];
							let effectLabels = [];
							if (item) {
								effectNames = item.effect_names || [];
								if (effectNames.length) {
									const labels = await db.query(
										"SELECT slug, name FROM content.item_effect WHERE slug = ANY($1::text[])",
										[effectNames],
									);
									const bySlug = new Map(
										labels.rows.map((x) => [x.slug, x.name]),
									);
									effectLabels = effectNames.map((s) => bySlug.get(s) || s);
								}
							}
							equipRows.push({
								...r,
								name: item?.name || "",
								kind_slug: item?.kind_slug || "",
								grade: item ? item.grade : null,
								effect_names: effectNames,
								effect_labels: effectLabels,
								stat_source: item ? "effect_names" : "",
							});
						}
						const skillRows = [];
						for (const r of skills.rows) {
							const sk = (
								await db.query(
									"SELECT c.name, l.name AS lineage_name FROM content.skill_catalog c LEFT JOIN content.skill_lineage l ON l.slug = c.lineage_slug WHERE c.skill_index = $1",
									[r.skill_index],
								)
							).rows[0];
							skillRows.push({
								...r,
								name: sk?.name || "",
								lineage_name: sk?.lineage_name || null,
							});
						}
						response.end(
							JSON.stringify({
								data: {
									character: char.rows[0],
									equipment: equipRows,
									skills: skillRows,
								},
							}),
						);
						return;
					}
				}
				response.end(JSON.stringify({ ok: true }));
			} catch (error) {
				response.statusCode = 500;
				response.end(
					JSON.stringify({ error: String(error?.message ?? "erro") }),
				);
			}
		});
	});
	return { admin, adminCalls };
}

export async function subirServidores(adminPort, port) {
	const mfaKey = process.env.MFA_KEY ?? randomBytes(32).toString("hex");
	const db = new Pool({
		connectionString:
			process.env.WYD_TEST_ADMIN_URL ?? process.env.DATABASE_URL,
	});
	const { admin, adminCalls } = criarAdminMock(adminPort, db);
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
				MFA_KEY: mfaKey,
				MFA_ALLOW_REPLAY: "1",
				MARKET_JOB_TOKEN:
					process.env.MARKET_JOB_TOKEN ??
					`job-${randomBytes(12).toString("hex")}`,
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
				const response = await fetch(`http://127.0.0.1:${port}/api/health`);
				if (response.ok) return;
			} catch {}
			await new Promise((resolve) => setTimeout(resolve, 250));
		}
		throw new Error(`servidor não respondeu:\n${serverLog}`);
	}
	await waitForServer();
	return { db, admin, adminCalls, child, serverLog, mfaKey };
}

export function cookieOf(response) {
	const raw =
		response.headers.getSetCookie?.() ??
		[response.headers.get("set-cookie")].filter(Boolean);
	for (const line of raw) {
		const pair = line.split(";")[0];
		if (pair.startsWith("wyd_session=") && pair.length > 13) return pair;
	}
	return "";
}

export async function request(base, path, options = {}) {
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

export async function post(base, path, body, options = {}) {
	return request(base, path, {
		method: "POST",
		headers: { "content-type": "application/json", ...(options.headers ?? {}) },
		body: JSON.stringify(body),
		...options,
	});
}

import { createHmac } from "node:crypto";

export function totp(secret, step = Math.floor(Date.now() / 30_000)) {
	const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
	let bits = 0,
		buffer = 0;
	const out = [];
	for (const char of secret.toUpperCase().replace(/=+$/, "")) {
		buffer = (buffer << 5) | alphabet.indexOf(char);
		bits += 5;
		if (bits >= 8) {
			out.push((buffer >>> (bits - 8)) & 0xff);
			bits -= 8;
		}
	}
	const counter = Buffer.alloc(8);
	counter.writeBigUInt64BE(BigInt(step));
	const digest = createHmac("sha1", Buffer.from(out)).update(counter).digest();
	const offset = digest[digest.length - 1] & 0x0f;
	const code =
		((digest[offset] & 0x7f) << 24) |
		((digest[offset + 1] & 0xff) << 16) |
		((digest[offset + 2] & 0xff) << 8) |
		(digest[offset + 3] & 0xff);
	return String(code % 1_000_000).padStart(6, "0");
}

export { randomBytes, randomUUID };
