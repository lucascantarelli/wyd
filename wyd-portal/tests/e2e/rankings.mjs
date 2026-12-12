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
		const personA = (await sdb.query("SELECT id FROM portal.person LIMIT 1"))
			.rows[0]?.id;
		if (!personA) {
			console.log("e2e rankings: sem pessoa, skip");
			return;
		}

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
		const accountRow = await sdb.query(
			"INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash) VALUES ($1, 1, $2, '$argon2id$v=19$m=65536,t=3,p=4$placeholder$placeholder', NULL) RETURNING id",
			[personA, `rank${randomBytes(4).toString("hex")}`],
		);
		const accountId = accountRow.rows[0].id;
		await sdb.query(
			"INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)",
			[accountId],
		);

		await sdb.query(
			"INSERT INTO game.character (account_id, slot, name, class, level, content_version) VALUES ($1, 1, $2, 1, 10, 1)",
			[accountId, `Vendedor${stamp.slice(-4)}`],
		);
		const delChar = await sdb.query(
			"INSERT INTO game.character (account_id, slot, name, class, level, content_version) VALUES ($1, 2, $2, 1, 10, 1) RETURNING id",
			[accountId, `Apagado${stamp.slice(-4)}`],
		);
		await sdb.query(
			"UPDATE game.character SET deleted_at = now() WHERE id = $1",
			[delChar.rows[0].id],
		);

		const ranking = await request(baseUrl, "/rankings");
		assert.equal(
			ranking.response.status,
			200,
			`rankings: ${ranking.text.slice(0, 200)}`,
		);
		assert.ok(
			ranking.text.includes(`Vendedor${stamp.slice(-4)}`),
			"ranking inclui Vendedor",
		);
		assert.ok(
			!ranking.text.includes(`Apagado${stamp.slice(-4)}`),
			"ranking exclui deleted_at",
		);

		await sdb
			.query("DELETE FROM game.character WHERE account_id = $1", [accountId])
			.catch(() => {});
		await sdb
			.query("DELETE FROM game.account_wallet WHERE account_id = $1", [
				accountId,
			])
			.catch(() => {});
		await sdb
			.query("DELETE FROM game.account WHERE id = $1", [accountId])
			.catch(() => {});

		console.log("e2e rankings: OK");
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
