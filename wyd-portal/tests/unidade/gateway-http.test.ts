import {
	createServer,
	type IncomingMessage,
	type Server,
	type ServerResponse,
} from "node:http";
import { createServer as createTcpServer, type Socket } from "node:net";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { adminPost } from "@/adaptadores/saida/admin/cliente";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";
import { chamar } from "@/adaptadores/saida/gateway/portal";
import {
	configuracaoHttpPadrao,
	ErroHttp,
	LIMITE_CORPO_PADRAO_BYTES,
	PRAZO_TOTAL_PADRAO_MS,
	requisitarHttp,
} from "@/adaptadores/saida/http/cliente";
import { externalMetrics } from "@/aplicacao/caso_de_uso/admin";
import { DomainError } from "@/dominio/erro";

let servidores: Server[] = [];
const VARIAVEIS = [
	"WYD_ADMIN_URL",
	"WYD_ADMIN_TOKEN",
	"WYD_OPS_METRICS_URL",
	"WYD_HTTP_PRAZO_CONEXAO_MS",
	"WYD_HTTP_PRAZO_RECEBIMENTO_MS",
	"WYD_HTTP_PRAZO_TOTAL_MS",
	"WYD_HTTP_LIMITE_CORPO_BYTES",
	"WYD_HTTP_LIMITE_CABECALHO_BYTES",
];
let ambiente: Record<string, string | undefined> = {};

async function fechar(servidor: Server): Promise<void> {
	servidor.closeAllConnections?.();
	await new Promise<void>((resolve) => servidor.close(() => resolve()));
}

async function subir(
	handler: (req: IncomingMessage, res: ServerResponse) => void,
): Promise<string> {
	const servidor = createServer(handler);
	servidores.push(servidor);
	await new Promise<void>((resolve, reject) => {
		servidor.once("error", reject);
		servidor.listen(0, "127.0.0.1", () => resolve());
	});
	const endereco = servidor.address();
	if (!endereco || typeof endereco === "string") {
		throw new Error("servidor sem porta");
	}
	return `http://127.0.0.1:${endereco.port}`;
}

async function erroHttpDe(promessa: Promise<unknown>): Promise<ErroHttp> {
	try {
		await promessa;
	} catch (erro) {
		expect(erro).toBeInstanceOf(ErroHttp);
		return erro as ErroHttp;
	}
	throw new Error("esperava ErroHttp");
}

async function domainErrorDe(promessa: Promise<unknown>): Promise<DomainError> {
	try {
		await promessa;
	} catch (erro) {
		expect(erro).toBeInstanceOf(DomainError);
		return erro as DomainError;
	}
	throw new Error("esperava DomainError");
}

beforeEach(() => {
	ambiente = Object.fromEntries(
		VARIAVEIS.map((nome) => [nome, process.env[nome]]),
	);
});

afterEach(async () => {
	await Promise.all(servidores.map(fechar));
	servidores = [];
	for (const nome of VARIAVEIS) {
		const valor = ambiente[nome];
		if (valor === undefined) delete process.env[nome];
		else process.env[nome] = valor;
	}
});

describe("cliente HTTP de saída do portal", () => {
	it("devolve status e corpo em resposta normal", async () => {
		const url = await subir((_req, res) => {
			res.writeHead(200, { "content-type": "text/plain" });
			res.end("ok");
		});
		const resposta = await requisitarHttp(
			{ url },
			{ prazoConexaoMs: 200, prazoRecebimentoMs: 200, prazoTotalMs: 500 },
		);
		expect(resposta.status).toBe(200);
		expect(resposta.corpo).toBe("ok");
	});

	it("envia content-length em bytes UTF-8 com o corpo", async () => {
		let cabecalho: string | undefined;
		const url = await subir((req, res) => {
			cabecalho = req.headers["content-length"];
			const partes: Buffer[] = [];
			req.on("data", (parte: Buffer) => partes.push(parte));
			req.on("end", () => {
				res.writeHead(200);
				res.end(Buffer.concat(partes));
			});
		});
		const corpo = "olá";
		const resposta = await requisitarHttp({
			url,
			method: "POST",
			body: corpo,
		});
		expect(cabecalho).toBe(String(Buffer.byteLength(corpo, "utf8")));
		expect(resposta.status).toBe(200);
		expect(resposta.corpo).toBe(corpo);
	});

	it("aceita corpo exatamente no limite e recusa um byte acima", async () => {
		const url = await subir((req, res) => {
			res.writeHead(200);
			if (req.url === "/limite") res.end("a".repeat(16));
			else {
				res.write("a".repeat(10));
				res.end("a".repeat(7));
			}
		});
		const noLimite = await requisitarHttp(
			{ url: `${url}/limite` },
			{ limiteCorpoBytes: 16, prazoTotalMs: 500 },
		);
		expect(noLimite.corpo).toBe("a".repeat(16));
		const erro = await erroHttpDe(
			requisitarHttp({ url: `${url}/acima` }, { limiteCorpoBytes: 16 }),
		);
		expect(erro.tipo).toBe("resposta_grande");
		expect(erro.limite).toBe(16);
	});

	it("dispara o prazo de recebimento quando o servidor atrasa a resposta", async () => {
		const url = await subir((_req, _res) => {});
		const inicio = Date.now();
		const erro = await erroHttpDe(
			requisitarHttp(
				{ url },
				{
					prazoConexaoMs: 200,
					prazoRecebimentoMs: 40,
					prazoTotalMs: 1_000,
				},
			),
		);
		expect(erro.tipo).toBe("prazo_recebimento");
		expect(Date.now() - inicio).toBeLessThan(500);
	});

	it("dispara o prazo total quando o servidor envia devagar", async () => {
		const url = await subir((_req, res) => {
			res.writeHead(200, { "content-type": "text/plain" });
			res.flushHeaders();
			const timer = setInterval(() => {
				if (!res.destroyed) res.write("a");
			}, 15);
			res.on("close", () => clearInterval(timer));
		});
		const erro = await erroHttpDe(
			requisitarHttp(
				{ url },
				{
					prazoConexaoMs: 200,
					prazoRecebimentoMs: 2_000,
					prazoTotalMs: 300,
				},
			),
		);
		expect(erro.tipo).toBe("prazo_total");
	});

	it("devolve erro tipificado de conexão quando a porta está fechada", async () => {
		const url = await subir((_req, _res) => {});
		await fechar(servidores.pop() as Server);
		const erro = await erroHttpDe(
			requisitarHttp({ url }, { prazoConexaoMs: 200, prazoTotalMs: 500 }),
		);
		expect(erro.tipo).toBe("conexao");
	});

	it("conta o handshake TLS no prazo de conexão", async () => {
		const conexoes: Socket[] = [];
		const servidor = createTcpServer((socket) => {
			socket.on("error", () => {});
			conexoes.push(socket);
		});
		await new Promise<void>((resolve, reject) => {
			servidor.once("error", reject);
			servidor.listen(0, "127.0.0.1", () => resolve());
		});
		const endereco = servidor.address();
		if (!endereco || typeof endereco === "string") {
			throw new Error("servidor sem porta");
		}
		try {
			const erro = await erroHttpDe(
				requisitarHttp(
					{ url: `https://127.0.0.1:${endereco.port}` },
					{
						prazoConexaoMs: 40,
						prazoRecebimentoMs: 500,
						prazoTotalMs: 1_000,
					},
				),
			);
			expect(erro.tipo).toBe("prazo_conexao");
		} finally {
			for (const conexao of conexoes) conexao.destroy();
			await new Promise<void>((resolve) => servidor.close(() => resolve()));
		}
	});

	it("devolve erro de leitura quando a resposta fecha antes do fim", async () => {
		const url = await subir((_req, res) => {
			res.writeHead(200, { "content-length": "10" });
			res.write("abc", () => res.socket?.destroy());
		});
		const erro = await erroHttpDe(
			requisitarHttp({ url }, { prazoRecebimentoMs: 500, prazoTotalMs: 1_000 }),
		);
		expect(erro.tipo).toBe("leitura");
	});

	it("ignora valores fracionários abaixo de um no ambiente e na configuração", async () => {
		process.env.WYD_HTTP_PRAZO_TOTAL_MS = "0.5";
		process.env.WYD_HTTP_LIMITE_CORPO_BYTES = "0.5";
		const padrao = configuracaoHttpPadrao();
		expect(padrao.prazoTotalMs).toBe(PRAZO_TOTAL_PADRAO_MS);
		expect(padrao.limiteCorpoBytes).toBe(LIMITE_CORPO_PADRAO_BYTES);
		const url = await subir((_req, res) => res.end("ok"));
		const resposta = await requisitarHttp(
			{ url },
			{ prazoTotalMs: 0.5, limiteCorpoBytes: 0.5 },
		);
		expect(resposta.corpo).toBe("ok");
	});

	it("fecha o socket de saída ao concluir, mesmo com keep-alive, e ao estourar prazo", async () => {
		const fechamentos: Promise<void>[] = [];
		const url = await subir((req, res) => {
			fechamentos.push(
				new Promise<void>((resolve) =>
					req.socket.once("close", () => resolve()),
				),
			);
			if (req.url === "/ok") res.end("ok");
		});
		const resposta = await requisitarHttp(
			{
				url: `${url}/ok`,
				headers: { connection: "keep-alive" },
			},
			{ prazoTotalMs: 500 },
		);
		expect(resposta).toEqual({ status: 200, corpo: "ok" });
		await fechamentos[0];
		const erro = await erroHttpDe(
			requisitarHttp(
				{ url: `${url}/lento` },
				{ prazoRecebimentoMs: 30, prazoTotalMs: 500 },
			),
		);
		expect(erro.tipo).toBe("prazo_recebimento");
		await fechamentos[1];
	});

	it("não conta o envio lento do corpo no prazo de recebimento", async () => {
		const url = await subir((req, res) => {
			req.pause();
			req.on("error", () => {});
			req.on("end", () => res.end("ok"));
			const timer = setTimeout(() => req.resume(), 200);
			res.on("close", () => clearTimeout(timer));
		});
		const resposta = await requisitarHttp(
			{ url, method: "POST", body: "x".repeat(16 * 1024 * 1024) },
			{
				prazoConexaoMs: 200,
				prazoRecebimentoMs: 120,
				prazoTotalMs: 2_000,
			},
		);
		expect(resposta).toEqual({ status: 200, corpo: "ok" });
	});

	it("mapeia prazo em DomainError no gateway e no cliente do admin", async () => {
		const caminhos: string[] = [];
		const url = await subir((req, _res) => {
			caminhos.push(req.url ?? "");
		});
		process.env.WYD_ADMIN_URL = `${url}/`;
		process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
		process.env.WYD_HTTP_PRAZO_RECEBIMENTO_MS = "30";
		process.env.WYD_HTTP_PRAZO_TOTAL_MS = "500";
		const erroGateway = await domainErrorDe(chamar("GET", "/ready"));
		expect(caminhos).toEqual(["/ready"]);
		expect(erroGateway.code).toBe("gateway_indisponivel");
		expect(erroGateway.status).toBe(503);
		expect(erroGateway.causa).toBeInstanceOf(ErroHttp);
		expect((erroGateway.causa as ErroHttp).tipo).toBe("prazo_recebimento");
		const erroAdmin = await domainErrorDe(
			adminPost("/characters/1/escrow", "1", "chave", {}),
		);
		expect(erroAdmin.code).toBe("admin_indisponivel");
		expect(erroAdmin.status).toBe(503);
		expect((erroAdmin.causa as ErroHttp).tipo).toBe("prazo_recebimento");
	});

	it("mapeia teto de corpo no gateway e nas métricas", async () => {
		const url = await subir((req, res) => {
			if (req.url === "/cabecalho") {
				res.writeHead(200, { "x-grande": "a".repeat(200) });
				res.end("ok");
				return;
			}
			res.writeHead(200, { "content-type": "text/plain" });
			res.end(req.url === "/metrics" ? "a".repeat(9) : '{"ok":true}');
		});
		process.env.WYD_ADMIN_URL = url;
		process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
		process.env.WYD_OPS_METRICS_URL = `${url}/metrics`;
		process.env.WYD_HTTP_LIMITE_CORPO_BYTES = "8";
		const erroGateway = await domainErrorDe(chamar("GET", "/ready"));
		expect((erroGateway.causa as ErroHttp).tipo).toBe("resposta_grande");
		const metricas = await externalMetrics();
		expect(metricas.data).toBeNull();
		expect(metricas.error).toBe("fonte excedeu o limite");
		const erroCabecalho = await erroHttpDe(
			requisitarHttp(
				{ url: `${url}/cabecalho` },
				{ limiteCabecalhoBytes: 64, prazoTotalMs: 500 },
			),
		);
		expect(erroCabecalho.tipo).toBe("cabecalho_grande");
		expect(erroCabecalho.limite).toBe(64);
	});

	it("externalMetrics e GatewayLeitura degradam sem esperar o servidor lento", async () => {
		const url = await subir((_req, _res) => {});
		process.env.WYD_ADMIN_URL = url;
		process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
		process.env.WYD_OPS_METRICS_URL = url;
		process.env.WYD_HTTP_PRAZO_RECEBIMENTO_MS = "30";
		process.env.WYD_HTTP_PRAZO_TOTAL_MS = "500";
		const inicio = Date.now();
		const metricas = await externalMetrics();
		expect(metricas.data).toBeNull();
		expect(metricas.error).toBe("fonte indisponível");
		const leitura = new GatewayLeitura();
		const stats = await leitura.homeStats();
		expect(stats.characters).toBe(0);
		expect(stats.accounts).toBe(0);
		expect(stats.online).toBe(0);
		expect(Date.now() - inicio).toBeLessThan(500);
	});
});
