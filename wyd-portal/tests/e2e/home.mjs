import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";

import { Pool } from "pg";

import { cookieOf, post, request } from "../comum/setup.mjs";
import { criarPessoa } from "../comum/fabrica.mjs";

const base = (process.env.BASE_URL ?? "http://127.0.0.1:3000").replace(
	/\/$/,
	"",
);
const databaseUrl = process.env.DATABASE_URL;
if (!databaseUrl) {
	console.error("DATABASE_URL é obrigatória");
	process.exit(1);
}

const db = new Pool({ connectionString: databaseUrl });
const stamp = `${Date.now()}-${randomBytes(2).toString("hex")}`;

async function main() {
	const adminPort = 38000 + Math.floor(Math.random() * 1000);
	const port = 3200 + Math.floor(Math.random() * 100);
	const { subirServidores } = await import("../comum/setup.mjs");
	const {
		db: sdb,
		admin,
		adminCalls,
		child,
	} = await subirServidores(adminPort, port);
	const baseUrl = `http://127.0.0.1:${port}`;

	try {
		// Insere notícia publicada e rascunho
		const personA = (await sdb.query("SELECT id FROM portal.person LIMIT 1"))
			.rows[0]?.id;
		if (personA) {
			await sdb.query(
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
		}

		const home = await request(baseUrl, "/");
		assert.equal(home.response.status, 200, `home: ${home.text.slice(0, 200)}`);
		assert.match(home.text, /Medido agora/);
		if (personA) {
			assert.ok(
				home.text.includes(`Publicada ${stamp}`),
				"publicada aparece na home",
			);
			assert.ok(
				!home.text.includes(`Rascunho ${stamp}`),
				"rascunho não aparece na home",
			);
		}
		console.log("e2e home: OK");
	} finally {
		await sdb
			.query("DELETE FROM portal.news WHERE slug IN ($1, $2)", [
				`publicada-${stamp}`,
				`rascunho-${stamp}`,
			])
			.catch(() => {});
		child.kill();
		admin.close();
		await sdb.end();
	}
}

main().catch((e) => {
	console.error(e);
	process.exit(1);
});
