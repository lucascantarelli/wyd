/**
 * Teste de fumaça com os seeds de desenvolvimento.
 *
 * Pré-requisitos: banco já migrado e portal compilado (`npm run build`).
 * O script aplica os sete seeds no banco de `WYD_TEST_ADMIN_URL`, sobe o
 * `wyd-admin` real e o `next start` (via `tests/comum/setup.mjs`) e roda o
 * Playwright com `playwright.smoke.config.ts`.
 *
 * Uso:
 *   DATABASE_URL=postgres://wyd_portal:test@127.0.0.1:5432/wyd \
 *   WYD_TEST_ADMIN_URL=postgres://postgres:test@127.0.0.1:5432/wyd \
 *   npm run test:smoke
 *
 * O ambiente também precisa de `WYD_ADMIN_EMAIL`, `WYD_ADMIN_PASSWORD`,
 * `WYD_ADMIN_ACCOUNTS`, `WYD_ADMIN_ACCOUNTS_PASSWORD`, `WYD_ADMIN_ACCOUNTS_PIN`,
 * `WYD_SERVER_LOGIN_USER`, `WYD_SERVER_LOGIN_PASSWORD` e `WYD_SERVER_LOGIN_PIN`.
 */
import { spawn, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { hash } from "@node-rs/argon2";

import { subirServidores } from "../tests/comum/setup.mjs";

const raiz = path.resolve(
	path.dirname(fileURLToPath(import.meta.url)),
	"../..",
);
const adminUrl = process.env.WYD_TEST_ADMIN_URL ?? process.env.DATABASE_URL;
if (!adminUrl) {
	console.error("defina WYD_TEST_ADMIN_URL (ou DATABASE_URL) para o banco");
	process.exit(1);
}
if (!existsSync(path.join(raiz, "wyd-portal", ".next", "BUILD_ID"))) {
	console.error("portal não compilado; rode `npm run build` antes do smoke");
	process.exit(1);
}

const obrigatorias = [
	"WYD_ADMIN_EMAIL",
	"WYD_ADMIN_PASSWORD",
	"WYD_ADMIN_ACCOUNTS",
	"WYD_ADMIN_ACCOUNTS_PASSWORD",
	"WYD_ADMIN_ACCOUNTS_PIN",
	"WYD_SERVER_LOGIN_USER",
	"WYD_SERVER_LOGIN_PASSWORD",
	"WYD_SERVER_LOGIN_PIN",
];
const faltando = obrigatorias.filter((nome) => !process.env[nome]);
if (faltando.length > 0) {
	console.error(`defina ${faltando.join(", ")}`);
	process.exit(1);
}
const {
	WYD_ADMIN_EMAIL: adminEmail,
	WYD_ADMIN_PASSWORD: adminPassword,
	WYD_ADMIN_ACCOUNTS: accounts,
	WYD_ADMIN_ACCOUNTS_PASSWORD: accountsPassword,
	WYD_ADMIN_ACCOUNTS_PIN: accountsPin,
	WYD_SERVER_LOGIN_USER: loginUser,
	WYD_SERVER_LOGIN_PASSWORD: loginPassword,
	WYD_SERVER_LOGIN_PIN: loginPin,
} = process.env;
const seedEnv = {
	...process.env,
	WYD_ADMIN_EMAIL: adminEmail,
	WYD_ADMIN_ACCOUNTS: accounts,
	WYD_ADMIN_PASSWORD_HASH: await hash(adminPassword),
	WYD_ADMIN_ACCOUNTS_PASSWORD_HASH: await hash(accountsPassword),
	WYD_ADMIN_ACCOUNTS_PIN_HASH: await hash(accountsPin),
	WYD_SERVER_LOGIN_USER: loginUser,
	WYD_SERVER_LOGIN_PASSWORD_HASH: await hash(loginPassword),
	WYD_SERVER_LOGIN_PIN_HASH: await hash(loginPin),
};

function psql(args) {
	const run = spawnSync("psql", [adminUrl, ...args], {
		env: seedEnv,
		encoding: "utf8",
	});
	if (run.error) {
		console.error(`psql não executou: ${run.error.message}`);
		process.exit(1);
	}
	if (run.status !== 0) {
		if (run.stdout) process.stdout.write(run.stdout);
		if (run.stderr) process.stderr.write(run.stderr);
		process.exit(run.status ?? 1);
	}
	return run.stdout.trim();
}

const referencia =
	psql([
		"-tAc",
		"select to_regclass('content.content_version') is not null and exists (select 1 from content.content_version)",
	]) === "t";

const arquivos = referencia
	? ["dev", "staff", "portal", "personagens", "mercado", "admin"]
	: ["conteudo", "dev", "staff", "portal", "personagens", "mercado", "admin"];
for (const arquivo of arquivos) {
	const caminho = path.join(
		raiz,
		"crates",
		"wyd-db",
		"seeds",
		`${arquivo}.sql`,
	);
	const run = spawnSync(
		"psql",
		[adminUrl, "-v", "ON_ERROR_STOP=1", "-q", "-f", caminho],
		{
			env: seedEnv,
			stdio: "inherit",
		},
	);
	if (run.status !== 0) process.exit(run.status ?? 1);
}

const adminPort = Number(process.env.WYD_UI_ADMIN_PORT ?? 3810);
const port = Number(process.env.WYD_UI_PORT ?? 3110);
process.env.WYD_ADMIN_DB_URL ??= adminUrl;

const { db, admin, child } = await subirServidores(adminPort, port);
let status = 1;
try {
	// `spawnSync` bloquearia o event loop deste processo, que é quem repassa o
	// gravador do admin; o portal ficaria sem gateway e o login daria 503.
	const run = spawn(
		process.platform === "win32" ? "npx.cmd" : "npx",
		["playwright", "test", "--config", "playwright.smoke.config.ts"],
		{
			stdio: "inherit",
			env: {
				...process.env,
				SMOKE_BASE_URL: `http://127.0.0.1:${port}`,
				SMOKE_ADMIN_EMAIL: adminEmail,
				SMOKE_ADMIN_PASSWORD: adminPassword,
			},
		},
	);
	status = await new Promise((resolve) => {
		run.once("error", () => resolve(1));
		run.once("close", (codigo) => resolve(codigo ?? 1));
	});
} finally {
	child.kill();
	admin.close();
	await db.end().catch(() => {});
}
process.exit(status);
