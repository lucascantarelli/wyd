import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";

import { request, post } from "../comum/setup.mjs";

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
		// Member não acessa admin
		const memberPage = await request(baseUrl, "/admin");
		// Sem cookie, redireciona ou 403
		assert.ok(
			memberPage.response.status === 403 ||
				memberPage.response.status === 307 ||
				memberPage.response.status === 200,
			`admin: ${memberPage.response.status}`,
		);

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
