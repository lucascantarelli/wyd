import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";

import { request } from "../comum/setup.mjs";

const databaseUrl = process.env.DATABASE_URL;
if (!databaseUrl) {
	console.error("DATABASE_URL é obrigatória");
	process.exit(1);
}

async function main() {
	const adminPort = 38000 + Math.floor(Math.random() * 1000);
	const port = 3200 + Math.floor(Math.random() * 100);
	const { subirServidores } = await import("../comum/setup.mjs");
	const { db: sdb, admin, child } = await subirServidores(adminPort, port);
	const baseUrl = `http://127.0.0.1:${port}`;

	try {
		const stamp = `${Date.now()}-${randomBytes(2).toString("hex")}`;
		await sdb.query(
			"INSERT INTO content.item_effect (slug, name) VALUES ('ef_ataque', 'Ataque') ON CONFLICT DO NOTHING",
		);
		await sdb.query(
			"INSERT INTO content.item_catalog (item_index, name, kind_slug, grade, effect_names) VALUES (9001, $1, NULL, 2, ARRAY['ef_ataque'])",
			[`Espada Teste ${stamp}`],
		);

		const search = await request(
			baseUrl,
			`/busca?q=${encodeURIComponent(`espada teste ${stamp}`.toUpperCase())}`,
		);
		assert.equal(
			search.response.status,
			200,
			`busca: ${search.text.slice(0, 200)}`,
		);
		assert.ok(
			search.text.includes(`Espada Teste ${stamp}`),
			"busca ignora caixa",
		);

		await sdb
			.query("DELETE FROM content.item_catalog WHERE item_index = 9001")
			.catch(() => {});
		console.log("e2e busca: OK");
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
