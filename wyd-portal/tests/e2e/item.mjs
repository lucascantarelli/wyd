import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";

import { Pool } from "pg";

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
		await sdb
			.query("DELETE FROM content.item_catalog WHERE item_index = 9001")
			.catch(() => {});
		await sdb.query(
			"INSERT INTO content.item_catalog (item_index, name, kind_slug, grade, effect_names) VALUES (9001, $1, NULL, 2, ARRAY['ef_ataque'])",
			[`Espada Teste ${stamp}`],
		);

		const item = await request(baseUrl, "/wydpedia/item/9001");
		assert.equal(item.response.status, 200, `item: ${item.text.slice(0, 200)}`);
		assert.ok(item.text.includes("Ataque"), "ficha mostra nome do símbolo");
		assert.ok(!item.text.includes("ef_ataque"), "ficha não imprime o slug cru");
		assert.ok(
			!item.text.includes("durabilidade</dt>"),
			"ficha não mostra durabilidade",
		);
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
		assert.ok(
			/href="\/busca\?q=/.test(item.text) && /href="\/atlas"/.test(item.text),
			"ficha do item tem link cruzado para busca e atlas",
		);

		const missing = await request(baseUrl, "/wydpedia/item/999999");
		assert.equal(missing.response.status, 404);

		await sdb
			.query("DELETE FROM content.item_catalog WHERE item_index = 9001")
			.catch(() => {});
		console.log("e2e item: OK");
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
