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
		await sdb
			.query("DELETE FROM content.map_definition WHERE map_id = 900")
			.catch(() => {});
		await sdb.query(
			"INSERT INTO content.map_definition (map_id, name) VALUES (900, $1)",
			[`Mapa ${stamp}`],
		);

		const atlasPage = await request(baseUrl, "/atlas");
		assert.equal(
			atlasPage.response.status,
			200,
			`atlas: ${atlasPage.text.slice(0, 200)}`,
		);
		assert.ok(atlasPage.text.includes(`Mapa ${stamp}`));
		assert.ok(
			!atlasPage.text.includes("Nenhum mapa cadastrado"),
			"atlas com mapa não mostra o estado vazio",
		);

		await sdb
			.query("DELETE FROM content.map_definition WHERE map_id = 900")
			.catch(() => {});
		console.log("e2e atlas: OK");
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
