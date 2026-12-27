import { createServer, type IncomingMessage, type Server } from "node:http";

export interface Chamada {
	method: string;
	url: string;
	headers: IncomingMessage["headers"];
	body: unknown;
}

export interface Resposta {
	status?: number;
	body?: unknown;
	raw?: string;
	headers?: Record<string, string>;
}

export type Responder = (chamada: Chamada) => Resposta | Promise<Resposta>;

interface Estado {
	chamadas: Chamada[];
	responder: Responder;
}

export interface Upstream {
	url: string;
	chamadas: Chamada[];
	definir(responder: Responder): void;
	limpar(): void;
	fechar(): Promise<void>;
}

/** Sobe um `wyd-admin` falso em porta livre e guarda o corpo/URL de cada chamada. */
export async function subirUpstream(responder: Responder): Promise<Upstream> {
	const estado: Estado = { chamadas: [], responder };
	const servidor: Server = createServer((req, res) => {
		req.setEncoding("utf8");
		let corpo = "";
		req.on("data", (parte: string) => {
			corpo += parte;
		});
		req.on("end", async () => {
			let body: unknown = null;
			if (corpo.length > 0) {
				try {
					body = JSON.parse(corpo);
				} catch {
					body = corpo;
				}
			}
			const chamada: Chamada = {
				method: req.method ?? "GET",
				url: req.url ?? "",
				headers: req.headers,
				body,
			};
			estado.chamadas.push(chamada);
			try {
				const resposta = await estado.responder(chamada);
				res.writeHead(resposta.status ?? 200, {
					"content-type": "application/json",
					...(resposta.headers ?? {}),
				});
				res.end(
					resposta.raw !== undefined
						? resposta.raw
						: JSON.stringify(resposta.body ?? {}),
				);
			} catch (erro) {
				res.writeHead(500, { "content-type": "application/json" });
				res.end(
					JSON.stringify({
						error: erro instanceof Error ? erro.message : "falha",
					}),
				);
			}
		});
	});
	await new Promise<void>((resolve, reject) => {
		servidor.once("error", reject);
		servidor.listen(0, "127.0.0.1", () => resolve());
	});
	const endereco = servidor.address();
	if (!endereco || typeof endereco === "string") {
		throw new Error("upstream sem porta");
	}
	return {
		url: `http://127.0.0.1:${endereco.port}`,
		chamadas: estado.chamadas,
		definir: (novo) => {
			estado.responder = novo;
		},
		limpar: () => {
			estado.chamadas.length = 0;
		},
		fechar: () => {
			servidor.closeAllConnections?.();
			return new Promise<void>((resolve) => servidor.close(() => resolve()));
		},
	};
}

/** Roteador simples por `MÉTODO caminho` (sem query string). */
export function rotas(
	mapa: Record<string, Resposta>,
	padrao: Resposta = {
		status: 404,
		body: { error: { code: "ADM_NOT_FOUND" } },
	},
): Responder {
	return (chamada) => {
		const caminho = chamada.url.split("?")[0] ?? chamada.url;
		return mapa[`${chamada.method} ${caminho}`] ?? padrao;
	};
}
