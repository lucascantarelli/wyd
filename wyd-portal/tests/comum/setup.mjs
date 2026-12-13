import { spawn } from "node:child_process";
import { randomBytes, randomUUID } from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";

import { Pool } from "pg";

/**
 * Dublê do `wyd-admin` para o E2E do portal.
 *
 * Fala as rotas do catálogo `Rota::Portal` (`/portal-*`), a leitura pública (`G1`) e as rotas de
 * escrita que o portal ainda pede ao `wyd-admin` (`/accounts` e `/channels/...`). A resposta segue
 * o contrato do gateway: leitura em `{data: …}`, escrita enxuta e erro `{error: {code, trace_id}}`.
 * O SQL aqui é o mesmo do `wyd-db` — é duplicação de teste, não de runtime.
 */
/** Erro de contrato do dublê. */
class ApiError extends Error {
	constructor(status, code = "ADM_CONFLICT") {
		super(code);
		this.status = status;
		this.code = code;
	}
}

function resposta(response, status, corpo) {
	response.statusCode = status;
	response.end(JSON.stringify(corpo));
}

function dados(response, corpo, status = 200) {
	resposta(response, status, { data: corpo });
}

function falha(response, status, code = "ADM_CONFLICT") {
	resposta(response, status, { error: { code, trace_id: "mock" } });
}

/** Inteiro positivo do corpo, ou `null`. */
function inteiro(corpo, nome) {
	const valor = corpo?.[nome];
	return typeof valor === "number" && Number.isSafeInteger(valor)
		? valor
		: null;
}

/** Chave de idempotência no formato de `ops.idempotency_record`. */
function chaveValida(valor) {
	return (
		typeof valor === "string" &&
		/^[A-Za-z0-9_-]{16,64}$/.test(valor) &&
		valor.length >= 16 &&
		valor.length <= 64
	);
}

export function criarAdminMock(_adminPort, db) {
	const adminCalls = [];
	const admin = createServer((request, response) => {
		let body = "";
		request.on("data", (chunk) => (body += chunk));
		request.on("end", async () => {
			const url = new URL(request.url, "http://localhost");
			const caminho = url.pathname;
			const corpo = body ? JSON.parse(body) : {};
			adminCalls.push({
				path: caminho,
				method: request.method,
				key: request.headers["idempotency-key"] ?? "",
				body: corpo,
				at: Date.now(),
			});
			response.setHeader("content-type", "application/json");
			try {
				await atender({
					db,
					request,
					response,
					metodo: request.method,
					caminho,
					consulta: url.searchParams,
					corpo,
				});
			} catch (error) {
				if (error instanceof ApiError) {
					falha(response, error.status, error.code);
					return;
				}
				console.error("mock", caminho, error);
				response.statusCode = 500;
				response.end(
					JSON.stringify({
						error: {
							code: "ADM_INTERNAL",
							trace_id: "mock",
							detail: String(error?.message ?? error),
						},
					}),
				);
			}
		});
	});
	return { admin, adminCalls };
}

async function atender({
	db,
	request,
	response,
	metodo,
	caminho,
	consulta,
	corpo,
}) {
	// Leitura pública (`G1`).
	if (metodo === "GET" && caminho === "/ready")
		return resposta(response, 200, { ok: true });
	if (
		metodo === "GET" &&
		(await leituraPublica({ db, response, caminho, consulta }))
	)
		return;
	// Sessão revogável (`G3`).
	if (await sessoes({ db, metodo, response, caminho, corpo })) return;
	// Famílias do gateway.
	if (await pessoa({ db, metodo, response, caminho, consulta, corpo })) return;
	if (await conta({ db, metodo, response, caminho, consulta, corpo })) return;
	if (await cms({ db, metodo, response, caminho, corpo })) return;
	if (await painel({ db, response, caminho, consulta })) return;
	if (await mercado({ db, metodo, response, caminho, consulta, corpo })) return;
	// Escrita que o portal ainda pede ao `wyd-admin`.
	if (await adminDireto({ db, metodo, response, caminho, corpo, request }))
		return;
	resposta(response, 200, { ok: true });
}

/** Transação curta em um cliente do pool. */
async function emTransacao(db, trabalho) {
	const cliente = await db.connect();
	try {
		await cliente.query("BEGIN");
		const resultado = await trabalho(cliente);
		await cliente.query("COMMIT");
		return resultado;
	} catch (error) {
		await cliente.query("ROLLBACK").catch(() => undefined);
		throw error;
	} finally {
		cliente.release();
	}
}

/** Traduz o erro do banco no código do contrato. */
function codigoDoErro(error) {
	const code = error?.code;
	if (code === "23505") return 409;
	if (code === "23503") return 404;
	if (code === "23514") return 422;
	if (code === "42501") return 503;
	return null;
}

/* --------------------------------------------------------------------------------------------- */
/* Leitura pública (G1)                                                                          */
/* --------------------------------------------------------------------------------------------- */

async function leituraPublica({ db, response, caminho, consulta }) {
	if (caminho === "/stats") {
		const r = await db.query(
			"SELECT (SELECT count(*)::int FROM game.character WHERE deleted_at IS NULL) AS characters, (SELECT count(*)::int FROM portal.person WHERE status = 'active') AS accounts",
		);

		dados(response, {
			characters: r.rows[0].characters,
			accounts: r.rows[0].accounts,
			online: 0,
			measured_at: new Date().toISOString(),
		});
		return true;
	}
	if (caminho === "/news") {
		const limit = Number(consulta.get("limit") ?? 20);
		const r = await db.query(
			"SELECT id, slug, title, summary, published_at, pinned FROM portal.news WHERE status = 'published' ORDER BY published_at DESC LIMIT $1",
			[limit],
		);
		dados(response, r.rows);
		return true;
	}
	if (caminho.startsWith("/news/")) {
		const slug = decodeURIComponent(caminho.slice("/news/".length));
		const r = await db.query(
			"SELECT slug, title, summary, body_md, published_at FROM portal.news WHERE slug = $1 AND status = 'published'",
			[slug],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	if (caminho === "/ranking") {
		const limit = Number(consulta.get("limit") ?? 20);
		const r = await db.query(
			"SELECT id, name, class, level, exp, guild_name FROM portal.v_ranking ORDER BY level DESC, exp DESC, name LIMIT $1",
			[limit],
		);
		dados(response, r.rows);
		return true;
	}
	if (caminho === "/launcher") {
		const r = await db.query(
			"SELECT version, channel, manifest_url, manifest_sha256, notes_md, released_at FROM portal.launcher_release WHERE channel = 'stable' ORDER BY released_at DESC LIMIT 1",
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	if (caminho === "/guides") {
		const categoria = consulta.get("category");
		const r = categoria
			? await db.query(
					"SELECT slug, category, title, published_at FROM portal.guide WHERE status = 'published' AND category = $1 ORDER BY published_at DESC",
					[categoria],
				)
			: await db.query(
					"SELECT slug, category, title, published_at FROM portal.guide WHERE status = 'published' ORDER BY published_at DESC",
				);
		dados(response, r.rows);
		return true;
	}
	if (caminho.startsWith("/guides/")) {
		const slug = decodeURIComponent(caminho.slice("/guides/".length));
		const r = await db.query(
			"SELECT slug, category, title, body_md, published_at FROM portal.guide WHERE slug = $1 AND status = 'published'",
			[slug],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	const item = caminho.match(/^\/items\/(\d+)$/);
	if (item) {
		const r = await db.query(
			"SELECT item_index, name, kind_slug, grade, effect_names FROM content.item_catalog WHERE item_index = $1",
			[Number(item[1])],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		const catálogo = r.rows[0];
		const efeitos = catálogo.effect_names ?? [];
		const rotulos = [];
		for (const slug of efeitos) {
			const er = await db.query(
				"SELECT name FROM content.item_effect WHERE slug = $1",
				[slug],
			);
			rotulos.push(er.rows[0]?.name ?? slug);
		}

		dados(response, {
			item_index: catálogo.item_index,
			name: catálogo.name,
			kind_slug: catálogo.kind_slug,
			grade: catálogo.grade,
			effect_names: efeitos,
			effect_labels: rotulos,
			req_level: 0,
			req_str: 0,
			req_int: 0,
			req_dex: 0,
			req_con: 0,
			stat_source: "",
		});
		return true;
	}
	if (caminho === "/maps") {
		const r = await db.query(
			"SELECT map_id, name, region_id FROM content.map_definition ORDER BY map_id",
		);
		const mapas = [];
		for (const linha of r.rows) {
			const tr = await db.query(
				"SELECT id, to_map_id, to_x, to_y FROM content.teleport_route WHERE from_map_id = $1",
				[linha.map_id],
			);
			mapas.push({
				map_id: linha.map_id,
				name: linha.name,
				region_id: linha.region_id,
				teleports: tr.rows,
			});
		}
		dados(response, mapas);
		return true;
	}
	if (caminho === "/search") {
		const termo = consulta.get("q") ?? "";
		const padrao = `%${termo}%`;
		const itens = (
			await db.query(
				"SELECT item_index, name FROM content.item_catalog WHERE name ILIKE $1 LIMIT 10",
				[padrao],
			)
		).rows;
		const guias = (
			await db.query(
				"SELECT slug, title FROM portal.guide WHERE status = 'published' AND title ILIKE $1 LIMIT 10",
				[padrao],
			)
		).rows;
		const mapas = (
			await db.query(
				"SELECT map_id, name FROM content.map_definition WHERE name ILIKE $1 LIMIT 10",
				[padrao],
			)
		).rows;
		dados(response, { items: itens, guides: guias, maps: mapas });
		return true;
	}
	const armory = caminho.match(/^\/characters\/(\d+)\/armory$/);
	if (armory) {
		await armoryDe(db, response, armory[1]);
		return true;
	}
	return false;
}

async function armoryDe(db, response, id) {
	const personagem = await db.query(
		"SELECT character_id, name, class, level, tier, content_version, guild_id, guild_name, guild_role FROM portal.v_character_armory WHERE character_id = $1",
		[id],
	);
	if (!personagem.rows[0]) {
		falha(response, 404, "ADM_NOT_FOUND");
		return;
	}
	const equipamento = await db.query(
		"SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags FROM portal.v_character_equipment WHERE character_id = $1",
		[id],
	);
	const habilidades = await db.query(
		"SELECT category, skill_index, mastery FROM portal.v_character_skill WHERE character_id = $1",
		[id],
	);
	const equipamentoMontado = [];
	for (const linha of equipamento.rows) {
		const catalogo = (
			await db.query(
				"SELECT name, kind_slug, grade, effect_names FROM content.item_catalog WHERE item_index = $1",
				[linha.item_index],
			)
		).rows[0];
		const efeitos = catalogo?.effect_names ?? [];
		const rotulos = [];
		if (efeitos.length) {
			const nomes = await db.query(
				"SELECT slug, name FROM content.item_effect WHERE slug = ANY($1::text[])",
				[efeitos],
			);
			const porSlug = new Map(nomes.rows.map((x) => [x.slug, x.name]));
			for (const slug of efeitos) rotulos.push(porSlug.get(slug) || slug);
		}
		equipamentoMontado.push({
			...linha,
			name: catalogo?.name || "",
			kind_slug: catalogo?.kind_slug || "",
			grade: catalogo ? catalogo.grade : null,
			effect_names: efeitos,
			effect_labels: rotulos,
			stat_source: catalogo ? "effect_names" : "",
		});
	}
	const habilidadesMontadas = [];
	for (const linha of habilidades.rows) {
		const catalogo = (
			await db.query(
				"SELECT c.name, l.name AS lineage_name FROM content.skill_catalog c LEFT JOIN content.skill_lineage l ON l.slug = c.lineage_slug WHERE c.skill_index = $1",
				[linha.skill_index],
			)
		).rows[0];
		habilidadesMontadas.push({
			...linha,
			name: catalogo?.name || "",
			lineage_name: catalogo?.lineage_name || null,
		});
	}
	dados(response, {
		character: personagem.rows[0],
		equipment: equipamentoMontado,
		skills: habilidadesMontadas,
	});
}

/* --------------------------------------------------------------------------------------------- */
/* Sessão (G3)                                                                                   */
/* --------------------------------------------------------------------------------------------- */

async function sessoes({ db, metodo, response, caminho, corpo }) {
	if (caminho === "/portal-sessions" && metodo === "POST") {
		const criada = await db.query(
			"INSERT INTO portal.person_session (person_id, token_hash, ip, user_agent, expires_at) VALUES ($1::bigint, $2, $3::inet, $4, $5::timestamptz) RETURNING id",
			[
				inteiro(corpo, "person_id"),
				corpo.token_hash,
				corpo.ip ?? null,
				corpo.user_agent ?? "",
				corpo.expires_at,
			],
		);
		resposta(response, 201, { id: criada.rows[0].id });
		return true;
	}
	const sessao = caminho.match(/^\/portal-sessions\/([0-9a-f]{64})$/);
	if (sessao && metodo === "GET") {
		const r = await db.query(
			`SELECT s.id, s.person_id, p.email, p.role::text AS role, pr.display_name, s.expires_at
               FROM portal.person_session s
               JOIN portal.person p ON p.id = s.person_id
               LEFT JOIN portal.person_profile pr ON pr.person_id = p.id
              WHERE s.token_hash = $1 AND s.revoked_at IS NULL
                AND s.expires_at > now() AND p.status = 'active'`,
			[sessao[1]],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		resposta(response, 200, { session: r.rows[0] });
		return true;
	}
	if (sessao && metodo === "DELETE") {
		const r = await db.query(
			"UPDATE portal.person_session SET revoked_at = now() WHERE token_hash = $1 AND revoked_at IS NULL",
			[sessao[1]],
		);
		resposta(response, 200, { revoked: r.rowCount === 1 });
		return true;
	}
	const lista = caminho.match(/^\/portal-persons\/(\d+)\/sessions$/);
	if (lista && metodo === "GET") {
		const r = await db.query(
			`SELECT id, created_at, last_seen_at, expires_at, user_agent
               FROM portal.person_session
              WHERE person_id = $1 AND revoked_at IS NULL AND expires_at > now()
              ORDER BY last_seen_at DESC`,
			[lista[1]],
		);
		resposta(response, 200, { sessions: r.rows });
		return true;
	}
	if (lista && metodo === "DELETE") {
		const r = await db.query(
			"UPDATE portal.person_session SET revoked_at = now() WHERE person_id = $1 AND revoked_at IS NULL",
			[lista[1]],
		);
		resposta(response, 200, { revoked: r.rowCount ?? 0 });
		return true;
	}
	const uma = caminho.match(/^\/portal-persons\/(\d+)\/sessions\/(\d+)$/);
	if (uma && metodo === "DELETE") {
		const r = await db.query(
			"UPDATE portal.person_session SET revoked_at = now() WHERE id = $1 AND person_id = $2 AND revoked_at IS NULL",
			[uma[2], uma[1]],
		);
		resposta(response, 200, { revoked: r.rowCount === 1 });
		return true;
	}
	return false;
}

/* --------------------------------------------------------------------------------------------- */
/* Pessoa, login e credencial (G2/G5)                                                            */
/* --------------------------------------------------------------------------------------------- */

async function pessoa({ db, metodo, response, caminho, consulta, corpo }) {
	if (caminho === "/portal-persons" && metodo === "POST") {
		try {
			const id = await emTransacao(db, async (cliente) => {
				const criada = await cliente.query(
					"INSERT INTO portal.person (email, password_hash, status) VALUES ($1, $2, 'pending') RETURNING id",
					[corpo.email, corpo.password_hash],
				);
				const pessoaId = criada.rows[0].id;
				await cliente.query(
					"INSERT INTO portal.person_profile (person_id, display_name) VALUES ($1, $2)",
					[pessoaId, corpo.display_name],
				);
				await cliente.query(
					"INSERT INTO portal.person_consent (person_id, kind, version) VALUES ($1, 'terms', $2), ($1, 'privacy', $2)",
					[pessoaId, corpo.terms_version],
				);
				await cliente.query(
					"UPDATE portal.person_token SET used_at = now() WHERE person_id = $1 AND purpose = 'email_verify' AND used_at IS NULL",
					[pessoaId],
				);
				await cliente.query(
					"INSERT INTO portal.person_token (person_id, purpose, token_hash, expires_at) VALUES ($1, 'email_verify', $2, $3::timestamptz)",
					[pessoaId, corpo.token_hash, corpo.expires_at],
				);
				return pessoaId;
			});
			resposta(response, 201, { person_id: id });
		} catch (error) {
			const status = codigoDoErro(error);
			if (status)
				falha(
					response,
					status,
					status === 409 ? "ADM_EMAIL_TAKEN" : "ADM_CONFLICT",
				);
			else throw error;
		}
		return true;
	}
	if (caminho === "/portal-persons/by-email" && metodo === "GET") {
		const email = consulta.get("email");
		if (!email) {
			falha(response, 400, "ADM_CORPO");
			return true;
		}
		const r = await db.query(
			`SELECT id, email, password_hash, role::text AS role, status::text AS status,
                    failed_login_count,
                    to_char(locked_until AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"') AS locked_until
               FROM portal.person WHERE email_fold = lower(btrim($1))`,
			[email],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	if (caminho === "/portal-login-attempts" && metodo === "POST") {
		await db.query(
			"INSERT INTO ops.login_attempt (surface, identifier_hash, ip, result) VALUES ('portal', $1, $2::inet, $3)",
			[corpo.identifier_hash, corpo.ip ?? null, corpo.result],
		);
		resposta(response, 202, { recorded: true });
		return true;
	}
	if (caminho === "/portal-email-verifications" && metodo === "POST") {
		const verificado = await emTransacao(db, async (cliente) => {
			const token = await cliente.query(
				"UPDATE portal.person_token SET used_at = now() WHERE token_hash = $1 AND purpose = 'email_verify' AND used_at IS NULL AND expires_at > now() RETURNING person_id",
				[corpo.token_hash],
			);
			if (!token.rows[0]) return false;
			const mudou = await cliente.query(
				"UPDATE portal.person SET status = 'active', email_verified_at = now() WHERE id = $1 AND status = 'pending'",
				[token.rows[0].person_id],
			);
			return mudou.rowCount === 1;
		});
		resposta(response, 200, { verified: verificado });
		return true;
	}
	if (caminho === "/portal-password-resets" && metodo === "POST") {
		const emitido = await emTransacao(db, async (cliente) => {
			const pessoa = await cliente.query(
				"SELECT id FROM portal.person WHERE email_fold = lower(btrim($1)) AND status = 'active'",
				[corpo.email],
			);
			if (!pessoa.rows[0]) return false;
			const id = pessoa.rows[0].id;
			await cliente.query(
				"UPDATE portal.person_token SET used_at = now() WHERE person_id = $1 AND purpose = 'password_reset' AND used_at IS NULL",
				[id],
			);
			await cliente.query(
				"INSERT INTO portal.person_token (person_id, purpose, token_hash, expires_at) VALUES ($1, 'password_reset', $2, $3::timestamptz)",
				[id, corpo.token_hash, corpo.expires_at],
			);
			return true;
		});
		resposta(response, 200, { emitted: emitido });
		return true;
	}
	if (caminho === "/portal-password-resets/consume" && metodo === "POST") {
		const trocado = await emTransacao(db, async (cliente) => {
			const token = await cliente.query(
				"UPDATE portal.person_token SET used_at = now() WHERE token_hash = $1 AND purpose = 'password_reset' AND used_at IS NULL AND expires_at > now() RETURNING person_id",
				[corpo.token_hash],
			);
			if (!token.rows[0]) return false;
			const id = token.rows[0].person_id;
			await cliente.query(
				"UPDATE portal.person SET password_hash = $2, password_changed_at = now(), failed_login_count = 0, locked_until = NULL WHERE id = $1",
				[id, corpo.password_hash],
			);
			await cliente.query(
				"UPDATE portal.person_session SET revoked_at = now() WHERE person_id = $1 AND revoked_at IS NULL",
				[id],
			);
			return true;
		});
		resposta(response, 200, { reset: trocado });
		return true;
	}
	const falhou = caminho.match(/^\/portal-persons\/(\d+)\/login-failed$/);
	if (falhou && metodo === "POST") {
		const limite =
			typeof corpo.limite === "number" && corpo.limite > 0
				? Math.min(50, corpo.limite)
				: 5;
		const minutos =
			typeof corpo.minutos === "number" && corpo.minutos > 0
				? Math.min(1440, corpo.minutos)
				: 15;
		await db.query(
			`UPDATE portal.person
                SET failed_login_count = failed_login_count + 1,
                    locked_until = CASE WHEN failed_login_count + 1 >= $2
                      THEN now() + make_interval(mins => $3) ELSE locked_until END
              WHERE id = $1`,
			[falhou[1], limite, minutos],
		);
		resposta(response, 200, { recorded: true });
		return true;
	}
	const aceito = caminho.match(/^\/portal-persons\/(\d+)\/login-accepted$/);
	if (aceito && metodo === "POST") {
		await db.query(
			"UPDATE portal.person SET last_login_at = now(), failed_login_count = 0, locked_until = NULL WHERE id = $1",
			[aceito[1]],
		);
		resposta(response, 200, { recorded: true });
		return true;
	}
	const autenticador = caminho.match(
		/^\/portal-persons\/(\d+)\/authenticator$/,
	);
	if (autenticador && metodo === "GET") {
		const r = await db.query(
			"SELECT id, encode(secret_encrypted, 'base64') AS secret_base64, last_used_step FROM portal.person_authenticator WHERE person_id = $1 AND kind = 'totp' AND revoked_at IS NULL AND confirmed_at IS NOT NULL",
			[autenticador[1]],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	const passo = caminho.match(/^\/portal-persons\/(\d+)\/authenticator\/step$/);
	if (passo && metodo === "PUT") {
		await db.query(
			"UPDATE portal.person_authenticator SET last_used_step = $2 WHERE id = $1",
			[inteiro(corpo, "authenticator_id"), inteiro(corpo, "step")],
		);
		resposta(response, 200, { marked: true, person_id: Number(passo[1]) });
		return true;
	}
	return false;
}

/* --------------------------------------------------------------------------------------------- */
/* Conta de jogo, consentimento e ficha (G2)                                                     */
/* --------------------------------------------------------------------------------------------- */

async function conta({ db, metodo, response, caminho, consulta, corpo }) {
	const daPessoa = caminho.match(
		/^\/portal-persons\/(\d+)\/(account|accounts|consents)$/,
	);
	if (daPessoa && daPessoa[2] === "account" && metodo === "GET") {
		const pedida = consulta.get("requested");
		const r = await db.query(
			"SELECT id FROM portal.v_account WHERE person_id = $1 AND status = 'active' AND ($2::bigint IS NULL OR id = $2) ORDER BY slot LIMIT 1",
			[daPessoa[1], pedida ?? null],
		);
		if (!r.rows[0]) {
			falha(response, 409, "ADM_CONFLICT");
			return true;
		}
		resposta(response, 200, { id: r.rows[0].id });
		return true;
	}
	if (daPessoa && daPessoa[2] === "accounts" && metodo === "GET") {
		const r = await db.query(
			`SELECT count(*)::int AS n FROM portal.v_account WHERE person_id = $1`,
			[daPessoa[1]],
		);
		const linhas = await db.query(
			`SELECT a.id, a.slot, a.login, a.status, a.role, a.created_at,
                    coalesce(json_agg(json_build_object('id', c.id, 'name', c.name,
                      'level', c.level, 'class', c.class) ORDER BY c.slot)
                      FILTER (WHERE c.id IS NOT NULL AND c.deleted_at IS NULL), '[]'::json) AS characters
               FROM portal.v_account a
               LEFT JOIN portal.v_character c ON c.account_id = a.id
              WHERE a.person_id = $1
              GROUP BY a.id, a.slot, a.login, a.status, a.role, a.created_at
              ORDER BY a.slot`,
			[daPessoa[1]],
		);
		if (r.rows[0].n === 0 && linhas.rows.length === 0) {
			dados(response, []);
			return true;
		}
		dados(response, linhas.rows);
		return true;
	}
	if (daPessoa && daPessoa[2] === "consents") {
		if (metodo === "GET") {
			const r = await db.query(
				"SELECT kind, version, granted_at, revoked_at FROM portal.person_consent WHERE person_id = $1 ORDER BY granted_at DESC, kind",
				[daPessoa[1]],
			);
			dados(response, r.rows);
			return true;
		}
		const criado = await emTransacao(db, async (cliente) => {
			const viva = await cliente.query(
				"SELECT 1 FROM portal.person_consent WHERE person_id = $1 AND kind = $2 AND version = $3 AND revoked_at IS NULL",
				[daPessoa[1], corpo.kind, corpo.version],
			);
			if (viva.rows[0]) return false;
			await cliente.query(
				"UPDATE portal.person_consent SET revoked_at = now() WHERE person_id = $1 AND kind = $2 AND revoked_at IS NULL",
				[daPessoa[1], corpo.kind],
			);
			await cliente.query(
				"INSERT INTO portal.person_consent (person_id, kind, version) VALUES ($1, $2, $3)",
				[daPessoa[1], corpo.kind, corpo.version],
			);
			return true;
		});
		resposta(response, 200, { created: criado });
		return true;
	}
	return false;
}

/* --------------------------------------------------------------------------------------------- */
/* CMS (G2)                                                                                      */
/* --------------------------------------------------------------------------------------------- */

async function cms({ db, metodo, response, caminho, corpo }) {
	if (caminho === "/portal-news" && metodo === "GET") {
		const r = await db.query(
			"SELECT id, slug, title, status, pinned, published_at, updated_at FROM portal.news ORDER BY updated_at DESC LIMIT 100",
		);
		dados(response, r.rows);
		return true;
	}
	const noticia = caminho.match(/^\/portal-news\/(\d+)$/);
	if (noticia) {
		const publicar = corpo.publish === true;
		const r = await db.query(
			`UPDATE portal.news
                SET status = CASE WHEN $2 THEN 'published' ELSE 'draft' END,
                    published_at = CASE WHEN $2 THEN coalesce(published_at, now()) ELSE NULL END,
                    pinned = CASE WHEN $2 THEN pinned ELSE false END,
                    updated_at = now()
              WHERE id = $1 AND status <> 'archived'
             RETURNING id, slug, status, published_at`,
			[noticia[1], publicar],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	if (caminho === "/portal-guides" && metodo === "GET") {
		const r = await db.query(
			"SELECT id, slug, category, title, status, published_at, updated_at FROM portal.guide ORDER BY updated_at DESC LIMIT 100",
		);
		dados(response, r.rows);
		return true;
	}
	const guia = caminho.match(/^\/portal-guides\/(\d+)$/);
	if (guia) {
		const publicar = corpo.publish === true;
		const r = await db.query(
			`UPDATE portal.guide
                SET status = CASE WHEN $2 THEN 'published' ELSE 'draft' END,
                    published_at = CASE WHEN $2 THEN coalesce(published_at, now()) ELSE NULL END,
                    updated_at = now()
              WHERE id = $1 AND status <> 'archived'
             RETURNING id, slug, status, published_at`,
			[guia[1], publicar],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	if (caminho === "/portal-releases" && metodo === "GET") {
		const r = await db.query(
			"SELECT id, channel, version, manifest_url, manifest_sha256, status, released_at, revoked_at FROM portal.launcher_release ORDER BY created_at DESC LIMIT 50",
		);
		dados(response, r.rows);
		return true;
	}
	if (caminho === "/portal-releases" && metodo === "POST") {
		const lancada = await emTransacao(db, async (cliente) => {
			await cliente.query(
				"UPDATE portal.launcher_release SET status = 'revoked', revoked_at = now() WHERE channel = $1 AND status = 'published' AND version <> $2",
				[corpo.channel, corpo.version],
			);
			const existente = await cliente.query(
				"SELECT id FROM portal.launcher_release WHERE channel = $1 AND version = $2",
				[corpo.channel, corpo.version],
			);
			if (existente.rows[0]) {
				return (
					await cliente.query(
						`UPDATE portal.launcher_release
                            SET manifest_url = $3, manifest_sha256 = $4, notes_md = $5,
                                status = 'published', released_at = now(), revoked_at = NULL,
                                published_by_person_id = $6, updated_at = now()
                          WHERE id = $1 AND channel = $2
                         RETURNING id, version, channel, status`,
						[
							existente.rows[0].id,
							corpo.channel,
							corpo.manifest_url,
							corpo.manifest_sha256,
							corpo.notes_md ?? "",
							corpo.person_id,
						],
					)
				).rows[0];
			}
			return (
				await cliente.query(
					`INSERT INTO portal.launcher_release
                       (channel, version, manifest_url, manifest_sha256, notes_md, status, released_at, published_by_person_id)
                     VALUES ($1, $2, $3, $4, $5, 'published', now(), $6)
                     RETURNING id, version, channel, status`,
					[
						corpo.channel,
						corpo.version,
						corpo.manifest_url,
						corpo.manifest_sha256,
						corpo.notes_md ?? "",
						corpo.person_id,
					],
				)
			).rows[0];
		});
		dados(response, lancada, 201);
		return true;
	}
	return false;
}

/* --------------------------------------------------------------------------------------------- */
/* Painel (G2)                                                                                   */
/* --------------------------------------------------------------------------------------------- */

async function painel({ db, response, caminho, consulta }) {
	if (caminho === "/portal-channels") {
		const r = await db.query(
			"SELECT group_id, channel, host, status_url, enabled, max_players, maintenance, role, note, updated_at FROM portal.v_server_channel ORDER BY group_id, channel",
		);
		dados(response, r.rows);
		return true;
	}
	const canal = caminho.match(/^\/portal-channels\/(\d+)\/(\d+)$/);
	if (canal) {
		const r = await db.query(
			"SELECT group_id, channel, enabled, maintenance, max_players, role FROM portal.v_server_channel WHERE group_id = $1 AND channel = $2",
			[canal[1], canal[2]],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	if (caminho === "/portal-audit") {
		const limite = Math.min(500, Number(consulta.get("limit") ?? 100) || 100);
		const r = await db.query(
			"SELECT id, occurred_at, actor_kind, actor_id, action, target, detail FROM ops.audit_log ORDER BY id DESC LIMIT $1",
			[limite],
		);
		dados(response, r.rows);
		return true;
	}
	if (caminho === "/portal-config-revisions") {
		const limite = Math.min(200, Number(consulta.get("limit") ?? 50) || 50);
		const r = await db.query(
			`SELECT r.id, r.author_kind, r.author_id, r.note, r.created_at, r.applied_at,
                    coalesce(json_agg(json_build_object('schema', c.target_schema,
                      'table', c.target_table, 'key', c.target_key,
                      'old', c.old_value, 'new', c.new_value))
                      FILTER (WHERE c.id IS NOT NULL), '[]'::json) AS changes
               FROM ops.config_revision r
               LEFT JOIN ops.config_change c ON c.revision_id = r.id
              GROUP BY r.id ORDER BY r.id DESC LIMIT $1`,
			[limite],
		);
		dados(response, r.rows);
		return true;
	}
	if (caminho === "/portal-accounts") {
		const r = await db.query(
			`SELECT a.id, a.slot, a.login, a.status, a.role, a.created_at, p.email, p.id AS person_id
               FROM portal.v_account a
               JOIN portal.person p ON p.id = a.person_id
              ORDER BY a.id DESC LIMIT 100`,
		);
		dados(response, r.rows);
		return true;
	}
	const contaJogo = caminho.match(/^\/portal-accounts\/(\d+)$/);
	if (contaJogo) {
		const r = await db.query(
			"SELECT id, slot, login, status, role, created_at, last_login_at FROM portal.v_account WHERE id = $1",
			[contaJogo[1]],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	if (caminho === "/portal-characters") {
		const r = await db.query(
			`SELECT c.id, c.name, c.class, c.level, c.tier, c.deleted_at, a.login
               FROM portal.v_character c
               JOIN portal.v_account a ON a.id = c.account_id
              ORDER BY c.id DESC LIMIT 100`,
		);
		dados(response, r.rows);
		return true;
	}
	if (caminho === "/portal-economy") {
		const r = await db.query(
			`SELECT a.id, a.login, coalesce(w.coin, 0) AS coin,
                    (SELECT count(*)::int FROM portal.v_account_ledger l WHERE l.account_id = a.id) AS ledger_rows
               FROM portal.v_account a
               LEFT JOIN portal.v_account_wallet w ON w.account_id = a.id
              ORDER BY coalesce(w.coin, 0) DESC LIMIT 100`,
		);
		dados(response, r.rows);
		return true;
	}
	if (caminho === "/portal-dashboard") {
		const r = await db.query(
			`SELECT (SELECT count(*)::int FROM portal.person) AS persons,
                    s.accounts, s.characters, s.online,
                    (SELECT count(*)::int FROM portal.market_listing WHERE status = 'ativo') AS listings,
                    (SELECT count(*)::int FROM portal.market_dispute WHERE state IN ('aberta','em_analise')) AS open_disputes
               FROM portal.v_admin_stats s`,
		);
		dados(response, r.rows[0]);
		return true;
	}
	return false;
}

/* --------------------------------------------------------------------------------------------- */
/* Mercado (G4)                                                                                  */
/* --------------------------------------------------------------------------------------------- */

async function mercado({ db, metodo, response, caminho, consulta, corpo }) {
	if (caminho === "/portal-market/listings") {
		if (metodo === "GET") {
			const kind = consulta.get("kind");
			const q = consulta.get("q");
			const sort = consulta.get("sort") ?? "recentes";
			const r = await db.query(
				`SELECT l.id, l.kind, l.item_index, l.qty, l.refine, l.ancient, l.price,
                        l.buyout_price, l.fee_bps, l.ends_at, l.status, l.bid_count, l.created_at,
                        s.name AS item_name, s.grade, s.effect_names, s.stat_source
                   FROM portal.market_listing l
                   LEFT JOIN content.v_item_sheet s ON s.item_index = l.item_index
                  WHERE l.status = 'ativo'
                    AND ($1::text IS NULL OR l.kind = $1)
                    AND ($2::text IS NULL OR s.name ILIKE $2)
                  ORDER BY CASE WHEN $3 = 'preco' THEN l.price END ASC NULLS LAST,
                           CASE WHEN $3 = 'preco_desc' THEN l.price END DESC NULLS LAST,
                           CASE WHEN $3 = 'termina' THEN l.ends_at END ASC NULLS LAST,
                           l.created_at DESC
                  LIMIT 100`,
				[kind, q ? `%${q}%` : null, sort],
			);
			dados(response, r.rows);
			return true;
		}
		await anunciar({ db, response, corpo });
		return true;
	}
	const anuncio = caminho.match(/^\/portal-market\/listings\/(\d+)$/);
	if (anuncio && metodo === "GET") {
		const r = await db.query(
			`SELECT l.*, s.name AS item_name, s.grade, s.effect_names, s.stat_source
               FROM portal.market_listing l
               LEFT JOIN content.v_item_sheet s ON s.item_index = l.item_index
              WHERE l.id = $1`,
			[anuncio[1]],
		);
		if (!r.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		dados(response, r.rows[0]);
		return true;
	}
	const lance = caminho.match(/^\/portal-market\/listings\/(\d+)\/bids$/);
	if (lance) {
		await darLance({ db, response, listingId: lance[1], corpo });
		return true;
	}
	const fechar = caminho.match(/^\/portal-market\/listings\/(\d+)\/close$/);
	if (fechar) {
		await fecharLeilao({ db, response, listingId: fechar[1] });
		return true;
	}
	const comprar = caminho.match(/^\/portal-market\/listings\/(\d+)\/purchase$/);
	if (comprar) {
		await comprarAnuncio({ db, response, listingId: comprar[1], corpo });
		return true;
	}
	if (caminho === "/portal-market/close-expired") {
		const limite = Math.min(200, Number(consulta.get("limit") ?? 50) || 50);
		const fila = await db.query(
			"SELECT id FROM portal.market_listing WHERE kind = 'leilao' AND status = 'ativo' AND ends_at <= now() ORDER BY ends_at LIMIT $1",
			[limite],
		);
		const resultados = [];
		for (const linha of fila.rows) {
			try {
				resultados.push(await fecharLeilaoInterno(db, linha.id));
			} catch {
				resultados.push({ id: String(linha.id), error: "falha ao fechar" });
			}
		}
		dados(response, resultados);
		return true;
	}
	const meus = caminho.match(/^\/portal-market\/accounts\/(\d+)\/listings$/);
	if (meus) {
		const r = await db.query(
			"SELECT id, kind, item_index, price, status, escrow_ref, ends_at, created_at FROM portal.market_listing WHERE seller_account_id = $1 ORDER BY created_at DESC",
			[meus[1]],
		);
		dados(response, r.rows);
		return true;
	}
	const carteira = caminho.match(/^\/portal-market\/accounts\/(\d+)\/wallet$/);
	if (carteira) {
		const r = await db.query(
			`SELECT coalesce(w.balance, 0)::text AS balance,
                    coalesce(w.currency, 'portal_credit') AS currency,
                    coalesce((SELECT sum(l.amount) FROM portal.market_ledger l WHERE l.account_id = $1), 0)::text AS ledger_sum
               FROM (SELECT $1::bigint AS account_id) a
               LEFT JOIN portal.market_wallet w ON w.account_id = a.account_id`,
			[carteira[1]],
		);
		dados(response, {
			account_id: String(carteira[1]),
			balance: r.rows[0].balance,
			currency: r.rows[0].currency,
			ledger_sum: r.rows[0].ledger_sum,
		});
		return true;
	}
	const extrato = caminho.match(/^\/portal-market\/accounts\/(\d+)\/ledger$/);
	if (extrato) {
		const limite = Math.min(200, Number(consulta.get("limit") ?? 50) || 50);
		const r = await db.query(
			"SELECT id, kind, amount, balance_after, ref_kind, ref_id, created_at FROM portal.market_ledger WHERE account_id = $1 ORDER BY id DESC LIMIT $2",
			[extrato[1], limite],
		);
		dados(response, r.rows);
		return true;
	}
	const reputacao = caminho.match(
		/^\/portal-market\/accounts\/(\d+)\/reputation$/,
	);
	if (reputacao) {
		const r = await db.query(
			`SELECT sales_completed, sales_disputed, disputes_lost, rating_sum, rating_count,
                    CASE WHEN rating_count > 0 THEN round(rating_sum::numeric / rating_count, 2) ELSE NULL END AS average
               FROM portal.market_reputation WHERE account_id = $1`,
			[reputacao[1]],
		);
		dados(
			response,
			r.rows[0] ?? {
				sales_completed: 0,
				sales_disputed: 0,
				disputes_lost: 0,
				rating_sum: 0,
				rating_count: 0,
				average: null,
			},
		);
		return true;
	}
	const notificacoes = caminho.match(
		/^\/portal-market\/accounts\/(\d+)\/notifications$/,
	);
	if (notificacoes) {
		const itens = await db.query(
			"SELECT id, kind, ref_kind, ref_id, read_at, created_at FROM portal.market_notification WHERE account_id = $1 ORDER BY created_at DESC LIMIT 100",
			[notificacoes[1]],
		);
		const naoLidas = await db.query(
			"SELECT count(*)::int AS n FROM portal.market_notification WHERE account_id = $1 AND read_at IS NULL",
			[notificacoes[1]],
		);
		resposta(response, 200, {
			items: itens.rows,
			unread: naoLidas.rows[0].n,
		});
		return true;
	}
	const lidas = caminho.match(
		/^\/portal-market\/accounts\/(\d+)\/notifications\/read$/,
	);
	if (lidas) {
		const r = await db.query(
			"UPDATE portal.market_notification SET read_at = now() WHERE account_id = $1 AND read_at IS NULL",
			[lidas[1]],
		);
		resposta(response, 200, { read: r.rowCount ?? 0 });
		return true;
	}
	const disputasDaConta = caminho.match(
		/^\/portal-market\/accounts\/(\d+)\/disputes$/,
	);
	if (disputasDaConta) {
		dados(response, await listarDisputas(db, disputasDaConta[1]));
		return true;
	}
	if (caminho === "/portal-market/disputes") {
		dados(response, await listarDisputas(db, null));
		return true;
	}
	const abrir = caminho.match(
		/^\/portal-market\/transactions\/(\d+)\/disputes$/,
	);
	if (abrir) {
		await abrirDisputa({ db, response, transacao: abrir[1], corpo });
		return true;
	}
	const decidir = caminho.match(/^\/portal-market\/disputes\/(\d+)\/decision$/);
	if (decidir) {
		await decidirDisputa({ db, response, disputa: decidir[1], corpo });
		return true;
	}
	const avaliar = caminho.match(
		/^\/portal-market\/transactions\/(\d+)\/reviews$/,
	);
	if (avaliar) {
		await avaliarTransacao({ db, response, transacao: avaliar[1], corpo });
		return true;
	}
	const ocultar = caminho.match(/^\/portal-market\/reviews\/(\d+)$/);
	if (ocultar) {
		await ocultarAvaliacao({ db, response, avaliacao: ocultar[1], corpo });
		return true;
	}
	return false;
}

async function taxa(db) {
	const r = await db.query(
		"SELECT fee_bps FROM portal.market_fee_rule WHERE effective_from <= now() ORDER BY effective_from DESC LIMIT 1",
	);
	return r.rows[0]?.fee_bps ?? 500;
}

async function mover(db, accountId, amount, kind, chave, refKind, refId) {
	const atual = await db.query(
		"SELECT balance FROM portal.market_wallet WHERE account_id = $1",
		[accountId],
	);
	const saldo = atual.rows[0] ? Number(atual.rows[0].balance) : 0;
	if (saldo === 0) {
		await db.query(
			"INSERT INTO portal.market_wallet (account_id) VALUES ($1) ON CONFLICT DO NOTHING",
			[accountId],
		);
	}
	const proximo = saldo + amount;
	if (proximo < 0) throw new ApiError(409);
	await db.query(
		"UPDATE portal.market_wallet SET balance = $2, updated_at = now() WHERE account_id = $1",
		[accountId, proximo],
	);
	await db.query(
		"INSERT INTO portal.market_ledger (account_id, kind, amount, balance_after, ref_kind, ref_id, idempotency_key) VALUES ($1, $2, $3, $4, $5, $6, $7)",
		[accountId, kind, amount, proximo, refKind, refId, chave],
	);
	return proximo;
}

async function taxaSumidouro(db, amount, chave, refId) {
	if (amount === 0) return;
	await db.query(
		"INSERT INTO portal.market_ledger (account_id, kind, amount, balance_after, ref_kind, ref_id, idempotency_key) VALUES (0, 'taxa', $1, 0, 'transacao', $2, $3)",
		[amount, refId, chave],
	);
}

async function notificar(db, accountId, kind, refKind, refId) {
	await db.query(
		`INSERT INTO portal.market_notification (account_id, kind, ref_kind, ref_id)
         SELECT $1, $2, $3, $4
          WHERE NOT EXISTS (SELECT 1 FROM portal.market_notification
                             WHERE account_id = $1 AND kind = $2 AND ref_kind = $3 AND ref_id = $4)`,
		[accountId, kind, refKind, refId],
	);
}

async function reputacao(db, accountId, disputada) {
	const concluidas = disputada ? 0 : 1;
	const disputadas = disputada ? 1 : 0;
	await db.query(
		`INSERT INTO portal.market_reputation (account_id, sales_completed, sales_disputed)
         VALUES ($1, $2, $3)
         ON CONFLICT (account_id) DO UPDATE
           SET sales_completed = portal.market_reputation.sales_completed + $2,
               sales_disputed = portal.market_reputation.sales_disputed + $3,
               updated_at = now()`,
		[accountId, concluidas, disputadas],
	);
}

/** Prefixo derivado com o mesmo formato que `ops.idempotency_record` aceita. */
function derivada(chave, sufixo) {
	const limite = 64 - (sufixo.length + 1);
	return `${chave.slice(0, limite)}-${sufixo}`;
}

async function anunciar({ db, response, corpo }) {
	const chave = corpo.idempotency_key;
	if (!chaveValida(chave)) {
		falha(response, 422, "ADM_CORPO");
		return;
	}
	const repetido = await db.query(
		"SELECT l.id FROM portal.market_listing l JOIN game.market_escrow e ON e.id = l.escrow_ref WHERE e.idempotency_key = $1",
		[chave],
	);
	if (repetido.rows[0]) {
		dados(response, { id: String(repetido.rows[0].id), reused: true }, 201);
		return;
	}
	const personagem = await db.query(
		"SELECT 1 FROM portal.v_character WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
		[corpo.character_id, corpo.account_id],
	);
	if (!personagem.rows[0]) {
		falha(response, 409);
		return;
	}
	const ativos = await db.query(
		"SELECT count(*)::int AS n FROM portal.market_listing WHERE seller_account_id = $1 AND status = 'ativo'",
		[corpo.account_id],
	);
	if (ativos.rows[0].n >= 50) {
		falha(response, 429, "ADM_ACCOUNT_LIMIT");
		return;
	}
	const item = await db.query(
		"SELECT item_index, refine, ancient, gem_effect, gem_value, flags FROM portal.v_character_item WHERE character_id = $1 AND slot = $2",
		[corpo.character_id, corpo.slot],
	);
	if (!item.rows[0]) {
		falha(response, 404, "ADM_NOT_FOUND");
		return;
	}
	const fee = await taxa(db);
	const criado = await db.query(
		`INSERT INTO portal.market_listing
           (seller_account_id, character_id, item_index, item_kind_slug, qty, refine, ancient,
            gem_effect, gem_value, flags, kind, price, buyout_price, fee_bps, ends_at,
            status, escrow_ref)
         VALUES ($1, $2, $3, (SELECT kind_slug FROM content.item_catalog WHERE item_index = $3),
                 $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14::timestamptz, 'rascunho', NULL)
         RETURNING id`,
		[
			corpo.account_id,
			corpo.character_id,
			item.rows[0].item_index,
			corpo.qty,
			item.rows[0].refine,
			item.rows[0].ancient,
			item.rows[0].gem_effect,
			item.rows[0].gem_value,
			item.rows[0].flags,
			corpo.kind,
			corpo.price,
			corpo.buyout_price ?? null,
			fee,
			corpo.ends_at ?? null,
		],
	);
	const id = criado.rows[0].id;
	try {
		const escrow = await custodiar(db, {
			characterId: corpo.character_id,
			accountId: corpo.account_id,
			slot: corpo.slot,
			itemIndex: item.rows[0].item_index,
			chave,
			listingRef: id,
		});
		await db.query(
			"UPDATE portal.market_listing SET status = 'ativo', escrow_ref = $2, updated_at = now() WHERE id = $1",
			[id, escrow],
		);
		dados(response, { id: String(id), reused: false }, 201);
	} catch (error) {
		await db.query(
			"DELETE FROM portal.market_listing WHERE id = $1 AND status = 'rascunho'",
			[id],
		);
		if (error instanceof ApiError) falha(response, error.status, error.code);
		else throw error;
	}
}

async function custodiar(
	db,
	{ characterId, accountId, slot, itemIndex, chave, listingRef },
) {
	const dono = await db.query(
		"SELECT account_id FROM game.character WHERE id = $1",
		[characterId],
	);
	if (!dono.rows[0]) throw new ApiError(404, "ADM_NOT_FOUND");
	if (Number(dono.rows[0].account_id) !== Number(accountId))
		throw new ApiError(409);
	const retirado = await db.query(
		"DELETE FROM game.character_item WHERE character_id = $1 AND slot = $2 AND item_index = $3 RETURNING item_index, qty, refine, ancient, gem_effect, gem_value, flags",
		[characterId, slot, itemIndex],
	);
	if (!retirado.rows[0]) throw new ApiError(404, "ADM_NOT_FOUND");
	const r = retirado.rows[0];
	const escrow = await db.query(
		`INSERT INTO game.market_escrow
           (character_id, item_index, qty, refine, ancient, gem_effect, gem_value, flags, state, listing_ref, idempotency_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'retido', $9, $10) RETURNING id`,
		[
			characterId,
			r.item_index,
			r.qty,
			r.refine,
			r.ancient,
			r.gem_effect,
			r.gem_value,
			r.flags,
			listingRef,
			chave,
		],
	);
	return escrow.rows[0].id;
}

/** Entrega a custódia ao personagem; tolera anúncio semeado sem custódia real. */
async function entregar(db, escrowId, characterId) {
	const escrow = await db.query(
		"SELECT id FROM game.market_escrow WHERE id = $1 AND state = 'retido'",
		[escrowId],
	);
	if (!escrow.rows[0]) return;
	await db.query(
		"UPDATE game.market_escrow SET state = 'entregue', closed_at = now() WHERE id = $1",
		[escrowId],
	);
	await devolverItem(db, escrowId, characterId);
}

async function devolverCustodia(db, escrowId, characterId) {
	const escrow = await db.query(
		"SELECT id FROM game.market_escrow WHERE id = $1 AND state = 'retido'",
		[escrowId],
	);
	if (!escrow.rows[0]) return;
	await db.query(
		"UPDATE game.market_escrow SET state = 'devolvido', closed_at = now() WHERE id = $1",
		[escrowId],
	);
	await devolverItem(db, escrowId, characterId);
}

async function devolverItem(db, escrowId, characterId) {
	const escrow = await db.query(
		"SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags FROM game.market_escrow WHERE id = $1",
		[escrowId],
	);
	const r = escrow.rows[0];
	if (!r) return;
	for (let slot = 20; slot <= 100; slot += 1) {
		const ocupados = await db.query(
			"SELECT 1 FROM game.character_item WHERE character_id = $1 AND slot = $2",
			[characterId, slot],
		);
		if (ocupados.rows[0]) continue;
		await db.query(
			`INSERT INTO game.character_item (character_id, slot, item_index, qty, flags, refine, ancient, gem_effect, gem_value)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)`,
			[
				characterId,
				slot,
				r.item_index,
				r.qty,
				r.flags,
				r.refine,
				r.ancient,
				r.gem_effect,
				r.gem_value,
			],
		);
		return;
	}
}

async function darLance({ db, response, listingId, corpo }) {
	if (!chaveValida(corpo.idempotency_key)) {
		falha(response, 422, "ADM_CORPO");
		return;
	}
	const repetido = await db.query(
		"SELECT b.id, b.amount FROM portal.market_bid b JOIN portal.market_ledger l ON l.id = b.hold_ledger_id WHERE l.idempotency_key = $1",
		[derivada(corpo.idempotency_key, "hold")],
	);
	if (repetido.rows[0]) {
		dados(
			response,
			{
				bid_id: String(repetido.rows[0].id),
				amount: Number(repetido.rows[0].amount),
				reused: true,
			},
			201,
		);
		return;
	}
	const anuncio = await db.query(
		"SELECT seller_account_id, price, kind, status, ends_at, current_bid_id FROM portal.market_listing WHERE id = $1",
		[listingId],
	);
	if (!anuncio.rows[0]) {
		falha(response, 404, "ADM_NOT_FOUND");
		return;
	}
	const {
		seller_account_id: vendedor,
		price,
		kind,
		status,
		ends_at,
		current_bid_id,
	} = anuncio.rows[0];
	if (status !== "ativo" || kind !== "leilao") {
		falha(response, 409);
		return;
	}
	if (Number(vendedor) === Number(corpo.account_id)) {
		falha(response, 409);
		return;
	}
	if (corpo.amount <= Number(price)) {
		falha(response, 409);
		return;
	}
	const agora = await db.query(
		"SELECT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS agora",
	);
	if (!ends_at || new Date(ends_at) <= new Date(agora.rows[0].agora)) {
		falha(response, 409);
		return;
	}
	const maior = await db.query(
		"SELECT amount FROM portal.market_bid WHERE listing_id = $1 AND status = 'ativo' ORDER BY amount DESC LIMIT 1",
		[listingId],
	);
	if (maior.rows[0] && corpo.amount <= Number(maior.rows[0].amount)) {
		falha(response, 409);
		return;
	}
	const noMinuto = await db.query(
		"SELECT count(*)::int AS n FROM portal.market_bid WHERE bidder_account_id = $1 AND created_at > now() - interval '1 minute'",
		[corpo.account_id],
	);
	if (noMinuto.rows[0].n >= 20) {
		falha(response, 429, "ADM_ACCOUNT_LIMIT");
		return;
	}
	await mover(
		db,
		corpo.account_id,
		-corpo.amount,
		"retencao_lance",
		derivada(corpo.idempotency_key, "hold"),
		"anuncio",
		Number(listingId),
	);
	const lance = await db.query(
		"INSERT INTO portal.market_bid (listing_id, bidder_account_id, amount, status, hold_ledger_id) VALUES ($1, $2, $3, 'ativo', (SELECT id FROM portal.market_ledger WHERE idempotency_key = $4)) RETURNING id",
		[
			listingId,
			corpo.account_id,
			corpo.amount,
			derivada(corpo.idempotency_key, "hold"),
		],
	);
	const id = lance.rows[0].id;
	if (current_bid_id) {
		const anterior = await db.query(
			"SELECT id, bidder_account_id, amount FROM portal.market_bid WHERE id = $1",
			[current_bid_id],
		);
		if (anterior.rows[0]) {
			const a = anterior.rows[0];
			await db.query(
				"UPDATE portal.market_bid SET status = 'superado' WHERE id = $1",
				[a.id],
			);
			await mover(
				db,
				a.bidder_account_id,
				Number(a.amount),
				"devolucao_lance",
				derivada(corpo.idempotency_key, `refund-${a.id}`),
				"anuncio",
				Number(listingId),
			);
			await notificar(
				db,
				a.bidder_account_id,
				"lance_superado",
				"anuncio",
				Number(listingId),
			);
		}
	}
	await db.query(
		"UPDATE portal.market_listing SET current_bid_id = $2, bid_count = bid_count + 1, updated_at = now() WHERE id = $1",
		[listingId, id],
	);
	await notificar(db, vendedor, "lance_recebido", "anuncio", Number(listingId));
	dados(
		response,
		{ bid_id: String(id), amount: corpo.amount, reused: false },
		201,
	);
}

async function comprarAnuncio({ db, response, listingId, corpo }) {
	if (!chaveValida(corpo.idempotency_key)) {
		falha(response, 422, "ADM_CORPO");
		return;
	}
	const anterior = await db.query(
		"SELECT id FROM portal.market_transaction WHERE idempotency_key = $1",
		[corpo.idempotency_key],
	);
	if (anterior.rows[0]) {
		dados(
			response,
			{ transaction_id: String(anterior.rows[0].id), reused: true },
			201,
		);
		return;
	}
	const anuncio = await db.query(
		"SELECT seller_account_id, price, fee_bps, status, escrow_ref FROM portal.market_listing WHERE id = $1",
		[listingId],
	);
	if (!anuncio.rows[0]) {
		falha(response, 404, "ADM_NOT_FOUND");
		return;
	}
	const {
		seller_account_id: vendedor,
		price,
		fee_bps,
		status,
		escrow_ref: escrow,
	} = anuncio.rows[0];
	if (status !== "ativo") {
		falha(response, 409);
		return;
	}
	if (Number(vendedor) === Number(corpo.account_id)) {
		falha(response, 409);
		return;
	}
	const personagem = await db.query(
		"SELECT 1 FROM portal.v_character WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
		[corpo.character_id, corpo.account_id],
	);
	if (!personagem.rows[0]) {
		falha(response, 409);
		return;
	}
	const ciclo = await db.query(
		"SELECT 1 FROM portal.market_transaction WHERE buyer_account_id = $1 AND seller_account_id = $2 AND settled_at > now() - interval '7 days'",
		[vendedor, corpo.account_id],
	);
	if (ciclo.rows[0]) {
		falha(response, 409);
		return;
	}
	const bruto = Number(price);
	const fee = Math.trunc((bruto * Number(fee_bps)) / 10_000);
	const liquido = bruto - fee;
	await mover(
		db,
		corpo.account_id,
		-bruto,
		"compra",
		derivada(corpo.idempotency_key, "buyer"),
		"anuncio",
		Number(listingId),
	);
	await mover(
		db,
		vendedor,
		liquido,
		"venda",
		derivada(corpo.idempotency_key, "seller"),
		"anuncio",
		Number(listingId),
	);
	await entregar(db, escrow, corpo.character_id);
	await taxaSumidouro(
		db,
		fee,
		derivada(corpo.idempotency_key, "fee"),
		Number(listingId),
	);
	const transacao = await db.query(
		`INSERT INTO portal.market_transaction
           (listing_id, buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount,
            fee_bps, escrow_ref, idempotency_key, settled_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now()) RETURNING id`,
		[
			Number(listingId),
			corpo.account_id,
			vendedor,
			bruto,
			fee,
			liquido,
			fee_bps,
			escrow,
			corpo.idempotency_key,
		],
	);
	const id = transacao.rows[0].id;
	await db.query(
		"UPDATE portal.market_listing SET status = 'vendido', updated_at = now() WHERE id = $1",
		[listingId],
	);
	await reputacao(db, vendedor, false);
	await notificar(db, vendedor, "vendido", "transacao", id);
	await notificar(db, corpo.account_id, "arrematado", "transacao", id);
	dados(
		response,
		{
			transaction_id: String(id),
			gross: bruto,
			fee,
			net: liquido,
			reused: false,
		},
		201,
	);
}

async function fecharLeilaoInterno(db, listingId) {
	const anuncio = await db.query(
		"SELECT seller_account_id, kind, status, ends_at, escrow_ref FROM portal.market_listing WHERE id = $1",
		[listingId],
	);
	if (!anuncio.rows[0]) throw new ApiError(404, "ADM_NOT_FOUND");
	const {
		seller_account_id: vendedor,
		kind,
		status,
		ends_at,
		escrow_ref: escrow,
	} = anuncio.rows[0];
	if (kind !== "leilao" || status !== "ativo") {
		return { closed: false, reason: "ja_fechado" };
	}
	const agora = await db.query(
		"SELECT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS agora",
	);
	if (!ends_at || new Date(ends_at) > new Date(agora.rows[0].agora)) {
		return { closed: false, reason: "ainda_aberto" };
	}
	const vencedor = await db.query(
		"SELECT id, bidder_account_id, amount FROM portal.market_bid WHERE listing_id = $1 AND status = 'ativo' ORDER BY amount DESC LIMIT 1",
		[listingId],
	);
	if (!vencedor.rows[0]) {
		await db.query(
			"UPDATE portal.market_listing SET status = 'expirado', updated_at = now() WHERE id = $1",
			[listingId],
		);
		await notificar(db, vendedor, "expirado", "anuncio", Number(listingId));
		await devolverCustodia(db, escrow, vendedor);
		return { closed: true, winner: null };
	}
	const {
		id: lanceId,
		bidder_account_id: comprador,
		amount,
	} = vencedor.rows[0];
	const personagem = await db.query(
		"SELECT id FROM portal.v_character WHERE account_id = $1 AND deleted_at IS NULL ORDER BY slot LIMIT 1",
		[comprador],
	);
	if (!personagem.rows[0]) throw new ApiError(409);
	const feeBps = await taxa(db);
	const bruto = Number(amount);
	const fee = Math.trunc((bruto * feeBps) / 10_000);
	const liquido = bruto - fee;
	await mover(
		db,
		vendedor,
		liquido,
		"venda",
		`close-${listingId}-seller`,
		"anuncio",
		Number(listingId),
	);
	await entregar(db, escrow, personagem.rows[0].id);
	await taxaSumidouro(db, fee, `close-${listingId}-fee`, Number(listingId));
	const transacao = await db.query(
		`INSERT INTO portal.market_transaction
           (listing_id, buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount,
            fee_bps, escrow_ref, idempotency_key, settled_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now()) RETURNING id`,
		[
			Number(listingId),
			comprador,
			vendedor,
			bruto,
			fee,
			liquido,
			feeBps,
			escrow,
			`close-${listingId}`,
		],
	);
	const id = transacao.rows[0].id;
	await db.query(
		"UPDATE portal.market_bid SET status = 'vencedor' WHERE id = $1",
		[lanceId],
	);
	await db.query(
		"UPDATE portal.market_listing SET status = 'vendido', updated_at = now() WHERE id = $1",
		[listingId],
	);
	await reputacao(db, vendedor, false);
	await notificar(db, comprador, "arrematado", "transacao", id);
	await notificar(db, vendedor, "vendido", "transacao", id);
	return {
		closed: true,
		transaction_id: String(id),
		winner: String(comprador),
	};
}

async function fecharLeilao({ db, response, listingId }) {
	const valor = await fecharLeilaoInterno(db, listingId);
	dados(response, valor);
}

async function listarDisputas(db, accountId) {
	const r = await db.query(
		`SELECT d.id, d.transaction_id, d.reason_code, d.state, d.resolution, d.created_at,
                d.opened_by_account_id, t.price_gross
           FROM portal.market_dispute d
           JOIN portal.market_transaction t ON t.id = d.transaction_id
          WHERE $1::bigint IS NULL OR $1 IN (t.buyer_account_id, t.seller_account_id)
          ORDER BY d.created_at DESC`,
		[accountId],
	);
	return r.rows;
}

async function abrirDisputa({ db, response, transacao, corpo }) {
	const t = await db.query(
		"SELECT buyer_account_id, seller_account_id, listing_id FROM portal.market_transaction WHERE id = $1",
		[transacao],
	);
	if (!t.rows[0]) {
		falha(response, 404, "ADM_NOT_FOUND");
		return;
	}
	const {
		buyer_account_id: comprador,
		seller_account_id: vendedor,
		listing_id: anuncio,
	} = t.rows[0];
	if (
		Number(corpo.account_id) !== Number(comprador) &&
		Number(corpo.account_id) !== Number(vendedor)
	) {
		falha(response, 403, "ADM_FORBIDDEN");
		return;
	}
	const aberta = await db.query(
		"SELECT 1 FROM portal.market_dispute WHERE transaction_id = $1 AND state IN ('aberta', 'em_analise')",
		[transacao],
	);
	if (aberta.rows[0]) {
		falha(response, 409);
		return;
	}
	const criada = await db.query(
		"INSERT INTO portal.market_dispute (transaction_id, opened_by_account_id, reason_code, description) VALUES ($1, $2, $3, $4) RETURNING id",
		[transacao, corpo.account_id, corpo.reason_code, corpo.description],
	);
	const id = criada.rows[0].id;
	await db.query(
		"UPDATE portal.market_listing SET status = 'disputa' WHERE id = $1",
		[anuncio],
	);
	await reputacao(db, vendedor, true);
	await notificar(db, comprador, "disputa_aberta", "disputa", id);
	await notificar(db, vendedor, "disputa_aberta", "disputa", id);
	dados(response, { id: String(id) }, 201);
}

async function decidirDisputa({ db, response, disputa, corpo }) {
	const d = await db.query(
		"SELECT transaction_id, state FROM portal.market_dispute WHERE id = $1",
		[disputa],
	);
	if (!d.rows[0]) {
		falha(response, 404, "ADM_NOT_FOUND");
		return;
	}
	if (d.rows[0].state !== "aberta" && d.rows[0].state !== "em_analise") {
		falha(response, 409);
		return;
	}
	const partes = await db.query(
		"SELECT buyer_account_id, seller_account_id, price_gross, fee_amount, net_amount FROM portal.market_transaction WHERE id = $1",
		[d.rows[0].transaction_id],
	);
	const {
		buyer_account_id: comprador,
		seller_account_id: vendedor,
		price_gross,
		net_amount,
	} = partes.rows[0];
	if (corpo.resolution === "resolvida_comprador") {
		const saldo = await db.query(
			"SELECT balance FROM portal.market_wallet WHERE account_id = $1",
			[vendedor],
		);
		if (!saldo.rows[0] || Number(saldo.rows[0].balance) < Number(net_amount)) {
			falha(response, 409);
			return;
		}
		await mover(
			db,
			vendedor,
			-Number(net_amount),
			"estorno",
			`dispute-${disputa}-seller`,
			"disputa",
			Number(disputa),
		);
		await mover(
			db,
			comprador,
			Number(price_gross),
			"estorno",
			`dispute-${disputa}-buyer`,
			"disputa",
			Number(disputa),
		);
	}
	await db.query(
		"UPDATE portal.market_dispute SET state = $2, resolution = $2, decided_by_person_id = $3, updated_at = now() WHERE id = $1",
		[disputa, corpo.resolution, corpo.person_id],
	);
	await db.query(
		"INSERT INTO ops.audit_log (actor_kind, actor_id, actor_ref, action, target, detail) VALUES ('person', $1, NULL, 'market.dispute.decide', $2, $3)",
		[corpo.person_id, `dispute:${disputa}`, corpo.resolution],
	);
	await notificar(
		db,
		comprador,
		"disputa_decidida",
		"disputa",
		Number(disputa),
	);
	await notificar(db, vendedor, "disputa_decidida", "disputa", Number(disputa));
	dados(response, { state: corpo.resolution });
}

async function avaliarTransacao({ db, response, transacao, corpo }) {
	const t = await db.query(
		"SELECT buyer_account_id, seller_account_id FROM portal.market_transaction WHERE id = $1",
		[transacao],
	);
	if (!t.rows[0]) {
		falha(response, 404, "ADM_NOT_FOUND");
		return;
	}
	const { buyer_account_id: comprador, seller_account_id: vendedor } =
		t.rows[0];
	if (Number(comprador) !== Number(corpo.account_id)) {
		falha(response, 403, "ADM_FORBIDDEN");
		return;
	}
	const duplicada = await db.query(
		"SELECT 1 FROM portal.market_review WHERE transaction_id = $1 AND reviewer_account_id = $2",
		[transacao, corpo.account_id],
	);
	if (duplicada.rows[0]) {
		falha(response, 409);
		return;
	}
	const criada = await db.query(
		"INSERT INTO portal.market_review (transaction_id, reviewer_account_id, seller_account_id, rating, comment) VALUES ($1, $2, $3, $4, $5) RETURNING id",
		[
			transacao,
			corpo.account_id,
			vendedor,
			corpo.rating,
			corpo.comment ?? null,
		],
	);
	await db.query(
		"UPDATE portal.market_reputation SET rating_sum = rating_sum + $2, rating_count = rating_count + 1, updated_at = now() WHERE account_id = $1",
		[vendedor, corpo.rating],
	);
	await notificar(
		db,
		vendedor,
		"avaliacao_recebida",
		"transacao",
		Number(transacao),
	);
	dados(response, { id: String(criada.rows[0].id) }, 201);
}

async function ocultarAvaliacao({ db, response, avaliacao, corpo }) {
	const a = await db.query(
		"SELECT seller_account_id, rating, state FROM portal.market_review WHERE id = $1",
		[avaliacao],
	);
	if (!a.rows[0]) {
		falha(response, 404, "ADM_NOT_FOUND");
		return;
	}
	const { seller_account_id: vendedor, rating, state } = a.rows[0];
	const proximo = corpo.hidden === true ? "oculto" : "visivel";
	if (state === proximo) {
		dados(response, { changed: false });
		return;
	}
	await db.query("UPDATE portal.market_review SET state = $2 WHERE id = $1", [
		avaliacao,
		proximo,
	]);
	const soma = corpo.hidden === true ? -Number(rating) : Number(rating);
	const contagem = corpo.hidden === true ? -1 : 1;
	await db.query(
		"UPDATE portal.market_reputation SET rating_sum = rating_sum + $2, rating_count = rating_count + $3, updated_at = now() WHERE account_id = $1",
		[vendedor, soma, contagem],
	);
	dados(response, { changed: true });
}

/* --------------------------------------------------------------------------------------------- */
/* Escrita que o portal ainda pede ao `wyd-admin`                                                */
/* --------------------------------------------------------------------------------------------- */

async function adminDireto({ db, metodo, response, caminho, corpo, request }) {
	if (caminho === "/accounts" && metodo === "POST") {
		const pessoa = Number(request.headers["x-person-id"] ?? 0);
		if (!pessoa) {
			falha(response, 400, "ADM_INVALID_HEADER");
			return true;
		}
		const jaCriada = await db.query(
			"SELECT id, slot FROM game.account WHERE person_id = $1 AND login_fold = lower(btrim($2)) LIMIT 1",
			[pessoa, corpo.login],
		);
		if (jaCriada.rows[0]) {
			resposta(response, 200, jaCriada.rows[0]);
			return true;
		}
		const usadas = await db.query(
			"SELECT slot FROM game.account WHERE person_id = $1 AND status <> 'closed'",
			[pessoa],
		);
		if (usadas.rowCount >= 5) {
			resposta(response, 409, {
				code: "ADM_ACCOUNT_LIMIT",
				error: "as cinco vagas de conta de jogo já estão ocupadas",
			});
			return true;
		}
		const ocupadas = new Set(usadas.rows.map((row) => row.slot));
		let slot = 1;
		while (ocupadas.has(slot)) slot += 1;
		try {
			const criada = await db.query(
				"INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash) VALUES ($1, $2, $3, $4, $5) RETURNING id, slot",
				[pessoa, slot, corpo.login, corpo.password_hash, corpo.pin_hash],
			);
			await db.query(
				"INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)",
				[criada.rows[0].id],
			);
			resposta(response, 201, criada.rows[0]);
		} catch (error) {
			const status = codigoDoErro(error);
			if (status === 409) {
				resposta(response, 409, {
					code: "ADM_LOGIN_TAKEN",
					error: "este login de jogo já está em uso",
				});
			} else {
				throw error;
			}
		}
		return true;
	}
	const canal = caminho.match(/^\/channels\/(\d+)\/(\d+)$/);
	if (canal && metodo === "PUT") {
		const atualizado = await db.query(
			"UPDATE game.server_channel SET enabled = $3, maintenance = $4, max_players = $5, role = $6, updated_at = now() WHERE group_id = $1 AND channel = $2 RETURNING group_id, channel, enabled, max_players, maintenance, role",
			[
				Number(canal[1]),
				Number(canal[2]),
				corpo.enabled,
				corpo.maintenance,
				corpo.max_players,
				corpo.role,
			],
		);
		if (!atualizado.rows[0]) {
			falha(response, 404, "ADM_NOT_FOUND");
			return true;
		}
		const auditoria = await db.query(
			"INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail) VALUES ('person', $1, 'admin.channel.update', $2, $3) RETURNING id",
			[
				Number(request.headers["x-staff-person-id"] ?? 0),
				`channel:${canal[1]}:${canal[2]}`,
				JSON.stringify({ note: corpo.note ?? null }),
			],
		);
		resposta(response, 200, {
			...atualizado.rows[0],
			audit_id: auditoria.rows[0].id,
		});
		return true;
	}
	return false;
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
