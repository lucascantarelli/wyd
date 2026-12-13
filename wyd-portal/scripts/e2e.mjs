/**
 * Publica banco, gateway e portal efêmeros e roda o Playwright contra eles.
 *
 * O `tests/comum/setup.mjs` sobe o `wyd-admin` real (com gravador de chamadas)
 * e o `next start`; este script só fixa as portas do UI E2E, espera o portal e
 * repassa o resultado do Playwright. Nada é compartilhado com as séries Node.
 */
import { spawnSync } from "node:child_process";
import { subirServidores } from "../tests/comum/setup.mjs";

const adminPort = Number(process.env.WYD_UI_ADMIN_PORT ?? 3810);
const port = Number(process.env.WYD_UI_PORT ?? 3110);

const { db, admin, child } = await subirServidores(adminPort, port);
let status = 1;
try {
	const run = spawnSync(
		process.platform === "win32" ? "npx.cmd" : "npx",
		["playwright", "test", ...process.argv.slice(2)],
		{ stdio: "inherit", env: { ...process.env, UI_PORT: String(port) } },
	);
	status = run.status ?? 1;
} finally {
	child.kill();
	admin.close();
	await db.end().catch(() => {});
}
process.exit(status);
