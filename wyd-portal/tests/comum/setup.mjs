import { spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import { existsSync } from "node:fs";
import { createServer, request as httpRequest } from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { Pool } from "pg";

/**
 * Sobe o `wyd-admin` de verdade e põe um gravador na frente dele.
 *
 * O portal fala com o gravador; o gravador repassa tudo ao gateway real e anota
 * `{path, method, key, body, at}` em `adminCalls`, que as séries usam para provar
 * a chamada (nota de canal, ajuste de carteira). Nenhum SQL do `wyd-db` é copiado
 * aqui: o E2E exercita o mesmo gateway da produção.
 */
function caminhoDoAdmin() {
	const raiz = path.resolve(
		path.dirname(fileURLToPath(import.meta.url)),
		"../../..",
	);
	const bin = process.platform === "win32" ? "wyd-admin.exe" : "wyd-admin";
	return process.env.WYD_ADMIN_BIN ?? path.join(raiz, "target", "debug", bin);
}

const administradores = [];
process.once("exit", () => {
	for (const filho of administradores)
		if (filho.exitCode === null) filho.kill("SIGKILL");
});

async function esperar(url, tentativas = 120) {
	for (let i = 0; i < tentativas; i += 1) {
		try {
			const resposta = await fetch(url);
			if (resposta.ok) return;
		} catch {
			// ainda subindo
		}
		await new Promise((resolve) => setTimeout(resolve, 250));
	}
	throw new Error(`serviço não respondeu: ${url}`);
}

function criarGravador(adminPort, alvo, adminCalls) {
	const conexoes = new Set();
	const admin = createServer((entrada, saida) => {
		const pedacos = [];
		entrada.on("data", (pedaco) => pedacos.push(pedaco));
		entrada.on("end", () => {
			const corpo = Buffer.concat(pedacos);
			let corpoJson = {};
			try {
				corpoJson = corpo.length ? JSON.parse(corpo.toString("utf8")) : {};
			} catch {
				corpoJson = {};
			}
			adminCalls.push({
				path: entrada.url,
				method: entrada.method,
				key: entrada.headers["idempotency-key"] ?? "",
				body: corpoJson,
				at: Date.now(),
			});
			const repasse = httpRequest(
				`http://127.0.0.1:${alvo}${entrada.url}`,
				{
					method: entrada.method,
					headers: {
						...entrada.headers,
						host: `127.0.0.1:${alvo}`,
						"content-length": String(corpo.length),
					},
				},
				(resposta) => {
					const partes = [];
					resposta.on("data", (parte) => partes.push(parte));
					resposta.on("end", () => {
						const corpoResposta = Buffer.concat(partes);
						saida.writeHead(resposta.statusCode ?? 502, resposta.headers);
						saida.end(corpoResposta);
					});
				},
			);
			repasse.on("error", () => {
				saida.writeHead(502, { "content-type": "application/json" });
				saida.end(
					JSON.stringify({
						error: { code: "ADM_INDISPONIVEL", trace_id: "e2e" },
					}),
				);
			});
			repasse.end(corpo);
		});
	});
	admin.on("connection", (conexao) => {
		conexoes.add(conexao);
		conexao.on("close", () => conexoes.delete(conexao));
	});
	// `close` sozinho espera as conexões keep-alive do portal; o E2E tem de terminar na hora.
	const fechar = admin.close.bind(admin);
	admin.close = (callback) => {
		fechar(callback);
		for (const conexao of conexoes) conexao.destroy();
		return admin;
	};
	return admin;
}

/**
 * Sobe o gateway real numa porta interna e devolve o gravador na porta pública.
 *
 * `pronto` resolve quando o gravador escuta e o gateway responde `/health`.
 * `adminToken` é o token de serviço que o portal deve mandar.
 */
export function criarAdminGravador(adminPort) {
	const adminCalls = [];
	const alvo = adminPort + 1000;
	const bin = caminhoDoAdmin();
	if (!existsSync(bin))
		throw new Error(
			`binário do wyd-admin não encontrado em ${bin}; rode \`cargo build -p wyd-admin\` ou defina WYD_ADMIN_BIN`,
		);

	process.env.SESSION_SECRET ??= randomBytes(32).toString("hex");
	const adminToken =
		process.env.WYD_ADMIN_SERVICE_TOKEN ?? randomBytes(24).toString("hex");
	const dsn =
		process.env.WYD_ADMIN_DB_URL ??
		process.env.WYD_TEST_ADMIN_URL ??
		process.env.DATABASE_URL;
	if (!dsn) throw new Error("defina WYD_ADMIN_DB_URL (ou WYD_TEST_ADMIN_URL)");

	const filho = spawn(bin, [], {
		env: {
			...process.env,
			WYD_DB_URL_ADMIN: dsn,
			WYD_ADMIN_SERVICE_TOKEN: adminToken,
			WYD_GATEWAY_BIND: `127.0.0.1:${alvo}`,
		},
		stdio: ["ignore", "pipe", "pipe"],
	});
	administradores.push(filho);
	let saida = "";
	filho.stdout.on("data", (pedaco) => (saida += pedaco));
	filho.stderr.on("data", (pedaco) => (saida += pedaco));
	// O gateway é filho do teste e vive até o fim do processo: sem `unref` ele segura o event loop.
	filho.unref();
	filho.stdout.unref();
	filho.stderr.unref();

	const admin = criarGravador(adminPort, alvo, adminCalls);
	const pronto = new Promise((resolve, reject) => {
		admin.once("error", reject);
		admin.listen(adminPort, "127.0.0.1", async () => {
			try {
				await esperar(`http://127.0.0.1:${alvo}/health`);
				resolve();
			} catch (erro) {
				reject(new Error(`${erro.message}\n${saida}`));
			}
		});
		filho.once("exit", (codigo) => {
			if (codigo !== 0)
				reject(new Error(`wyd-admin saiu com ${codigo}\n${saida}`));
		});
	});

	return { admin, adminCalls, adminToken, pronto };
}

export async function subirServidores(adminPort, port) {
	const mfaKey = process.env.MFA_KEY ?? randomBytes(32).toString("hex");
	const db = new Pool({
		connectionString:
			process.env.WYD_TEST_ADMIN_URL ?? process.env.DATABASE_URL,
	});
	const { admin, adminCalls, adminToken, pronto } =
		criarAdminGravador(adminPort);
	await pronto;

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
				WYD_ADMIN_TOKEN: adminToken,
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
	child.stdout.on("data", (pedaco) => (serverLog += pedaco));
	child.stderr.on("data", (pedaco) => (serverLog += pedaco));

	try {
		await esperar(`http://127.0.0.1:${port}/api/health`);
	} catch (erro) {
		throw new Error(`${erro.message}\n${serverLog}`);
	}
	return { db, admin, adminCalls, child, mfaKey };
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
