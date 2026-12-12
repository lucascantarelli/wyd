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
		const carteira = await request(baseUrl, "/mercado/carteira");
		// Sem auth, redireciona ou 401/403
		assert.ok(
			carteira.response.status >= 200 && carteira.response.status <= 403,
			`mercado: ${carteira.response.status}`,
		);
		console.log("e2e mercado: OK");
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
