import http, { type ClientRequest } from "node:http";
import https from "node:https";
import { TLSSocket } from "node:tls";

/** Prazo padrão para estabelecer a conexão TCP, em milissegundos. */
export const PRAZO_CONEXAO_PADRAO_MS = 500;
/** Prazo padrão para receber cabeçalho ou o próximo bloco do corpo, em milissegundos. */
export const PRAZO_RECEBIMENTO_PADRAO_MS = 500;
/** Prazo total padrão da requisição HTTP, em milissegundos. */
export const PRAZO_TOTAL_PADRAO_MS = 2_000;
/** Teto padrão do corpo de resposta, em bytes. */
export const LIMITE_CORPO_PADRAO_BYTES = 1024 * 1024;
/** Teto padrão do cabeçalho de resposta, em bytes. */
export const LIMITE_CABECALHO_PADRAO_BYTES = 16 * 1024;

export type TipoErroHttp =
	| "conexao"
	| "prazo_conexao"
	| "leitura"
	| "prazo_recebimento"
	| "prazo_total"
	| "cabecalho_grande"
	| "resposta_grande";

/** Erro tipificado do cliente HTTP de saída do portal. */
export class ErroHttp extends Error {
	readonly tipo: TipoErroHttp;
	readonly limite?: number;

	constructor(tipo: TipoErroHttp, mensagem: string, limite?: number) {
		super(mensagem);
		this.name = "ErroHttp";
		this.tipo = tipo;
		this.limite = limite;
	}
}

export interface ConfiguracaoHttp {
	prazoConexaoMs: number;
	prazoRecebimentoMs: number;
	prazoTotalMs: number;
	limiteCorpoBytes: number;
	limiteCabecalhoBytes: number;
}

export interface RequisicaoHttp {
	url: string;
	method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE";
	headers?: Record<string, string>;
	body?: string;
}

export interface RespostaHttp {
	status: number;
	corpo: string;
}

function inteiroPositivo(valor: number): number | undefined {
	if (!Number.isFinite(valor)) return undefined;
	const inteiro = Math.trunc(valor);
	return inteiro > 0 ? inteiro : undefined;
}

function inteiroDoAmbiente(nome: string, padrao: number): number {
	const bruto = process.env[nome]?.trim();
	if (!bruto) return padrao;
	return inteiroPositivo(Number(bruto)) ?? padrao;
}

/** Configuração padrão, com sobreposição opcional por variáveis `WYD_HTTP_*`. */
export function configuracaoHttpPadrao(): ConfiguracaoHttp {
	return {
		prazoConexaoMs: inteiroDoAmbiente(
			"WYD_HTTP_PRAZO_CONEXAO_MS",
			PRAZO_CONEXAO_PADRAO_MS,
		),
		prazoRecebimentoMs: inteiroDoAmbiente(
			"WYD_HTTP_PRAZO_RECEBIMENTO_MS",
			PRAZO_RECEBIMENTO_PADRAO_MS,
		),
		prazoTotalMs: inteiroDoAmbiente(
			"WYD_HTTP_PRAZO_TOTAL_MS",
			PRAZO_TOTAL_PADRAO_MS,
		),
		limiteCorpoBytes: inteiroDoAmbiente(
			"WYD_HTTP_LIMITE_CORPO_BYTES",
			LIMITE_CORPO_PADRAO_BYTES,
		),
		limiteCabecalhoBytes: inteiroDoAmbiente(
			"WYD_HTTP_LIMITE_CABECALHO_BYTES",
			LIMITE_CABECALHO_PADRAO_BYTES,
		),
	};
}

function normalizarConfiguracao(
	configuracao?: Partial<ConfiguracaoHttp>,
): ConfiguracaoHttp {
	const padrao = configuracaoHttpPadrao();
	const resultado = { ...padrao };
	for (const chave of Object.keys(resultado) as Array<keyof ConfiguracaoHttp>) {
		const valor = configuracao?.[chave];
		if (typeof valor !== "number") continue;
		const inteiro = inteiroPositivo(valor);
		if (inteiro !== undefined) resultado[chave] = inteiro;
	}
	return resultado;
}

function codigoDeErro(erro: unknown): string | undefined {
	return erro && typeof erro === "object" && "code" in erro
		? String((erro as { code?: unknown }).code)
		: undefined;
}

/** Cliente HTTP/1.1 de saída com prazos de conexão, recebimento e total e teto de corpo. */
export function requisitarHttp(
	requisicao: RequisicaoHttp,
	configuracao?: Partial<ConfiguracaoHttp>,
): Promise<RespostaHttp> {
	const config = normalizarConfiguracao(configuracao);
	return new Promise<RespostaHttp>((resolve, reject) => {
		let encerrado = false;
		let conectado = false;
		let pedidoEnviado = false;
		let recebeuResposta = false;
		let pedido: ClientRequest | null = null;
		let timerConexao: ReturnType<typeof setTimeout> | null = null;
		let timerRecebimento: ReturnType<typeof setTimeout> | null = null;
		let timerTotal: ReturnType<typeof setTimeout> | null = null;

		const limpar = () => {
			if (timerConexao) clearTimeout(timerConexao);
			if (timerRecebimento) clearTimeout(timerRecebimento);
			if (timerTotal) clearTimeout(timerTotal);
			timerConexao = null;
			timerRecebimento = null;
			timerTotal = null;
		};
		const falhar = (erro: ErroHttp) => {
			if (encerrado) return;
			encerrado = true;
			limpar();
			pedido?.destroy();
			reject(erro);
		};
		const reiniciarRecebimento = () => {
			if (encerrado) return;
			if (timerRecebimento) clearTimeout(timerRecebimento);
			timerRecebimento = setTimeout(
				() =>
					falhar(
						new ErroHttp("prazo_recebimento", "prazo de recebimento esgotado"),
					),
				config.prazoRecebimentoMs,
			);
		};
		const iniciarRecebimento = () => {
			if (!recebeuResposta && conectado && pedidoEnviado) {
				reiniciarRecebimento();
			}
		};

		try {
			const alvo = new URL(requisicao.url);
			if (alvo.protocol !== "http:" && alvo.protocol !== "https:") {
				throw new Error(`protocolo HTTP não suportado: ${alvo.protocol}`);
			}
			timerTotal = setTimeout(
				() => falhar(new ErroHttp("prazo_total", "prazo total esgotado")),
				config.prazoTotalMs,
			);
			timerConexao = setTimeout(
				() =>
					falhar(new ErroHttp("prazo_conexao", "prazo de conexão esgotado")),
				config.prazoConexaoMs,
			);
			const transporte = alvo.protocol === "https:" ? https : http;
			const cabecalhos: Record<string, string> = {
				...(requisicao.headers ?? {}),
			};
			if (
				requisicao.body !== undefined &&
				!Object.keys(cabecalhos).some(
					(nome) => nome.toLowerCase() === "content-length",
				)
			) {
				cabecalhos["content-length"] = String(
					Buffer.byteLength(requisicao.body, "utf8"),
				);
			}
			pedido = transporte.request(
				alvo,
				{
					method: requisicao.method ?? "GET",
					headers: cabecalhos,
					agent: false,
					maxHeaderSize: config.limiteCabecalhoBytes,
				},
				(resposta) => {
					recebeuResposta = true;
					if (encerrado) {
						resposta.destroy();
						return;
					}
					reiniciarRecebimento();
					const status = resposta.statusCode ?? 0;
					const partes: Buffer[] = [];
					let tamanho = 0;
					resposta.on("data", (parte: Buffer) => {
						if (encerrado) return;
						reiniciarRecebimento();
						tamanho += parte.length;
						if (tamanho > config.limiteCorpoBytes) {
							falhar(
								new ErroHttp(
									"resposta_grande",
									`resposta excede o limite de ${config.limiteCorpoBytes} bytes`,
									config.limiteCorpoBytes,
								),
							);
							return;
						}
						partes.push(parte);
					});
					resposta.on("end", () => {
						if (encerrado) return;
						encerrado = true;
						limpar();
						pedido?.destroy();
						resolve({
							status,
							corpo: Buffer.concat(partes).toString("utf8"),
						});
					});
					resposta.on("error", (erro) => {
						falhar(new ErroHttp("leitura", erro.message));
					});
					resposta.on("close", () => {
						falhar(new ErroHttp("leitura", "resposta encerrada antes do fim"));
					});
				},
			);
			pedido.on("socket", (socket) => {
				const conectar = () => {
					if (conectado || encerrado) return;
					conectado = true;
					if (timerConexao) clearTimeout(timerConexao);
					timerConexao = null;
					iniciarRecebimento();
				};
				if (socket instanceof TLSSocket) socket.once("secureConnect", conectar);
				else if (socket.connecting) socket.once("connect", conectar);
				else conectar();
			});
			pedido.on("finish", () => {
				pedidoEnviado = true;
				iniciarRecebimento();
			});
			pedido.on("error", (erro) => {
				if (encerrado) return;
				if (codigoDeErro(erro) === "HPE_HEADER_OVERFLOW") {
					falhar(
						new ErroHttp(
							"cabecalho_grande",
							`cabeçalho da resposta excede o limite de ${config.limiteCabecalhoBytes} bytes`,
							config.limiteCabecalhoBytes,
						),
					);
					return;
				}
				falhar(
					new ErroHttp(
						recebeuResposta ? "leitura" : "conexao",
						erro instanceof Error ? erro.message : "falha na requisição HTTP",
					),
				);
			});
			if (requisicao.body !== undefined) pedido.write(requisicao.body);
			pedido.end();
		} catch (erro) {
			falhar(
				new ErroHttp(
					"conexao",
					erro instanceof Error ? erro.message : "falha ao iniciar requisição",
				),
			);
		}
	});
}
