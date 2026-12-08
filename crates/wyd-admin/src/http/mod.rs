//! HTTP do processo — sondas, autenticação de serviço, moderação, carteira,
//! configuração de canal, imposto, preço, custódia do mercado e banco.
//!
//! O caminho de produção ([`servir_com_banco`]) lê `WYD_DB_URL_ADMIN` pelo
//! composition root e atende `/health`, `/ready`, `GET /actions/{key}`,
//! `POST /accounts`, `POST /accounts/{id}/moderation`, `POST /accounts/{id}/wallet-adjustments`,
//! `PUT /channels/{group_id}/{channel}`, `PUT /cities/{code}/tax`,
//! `PUT /items/{item_index}/prices/{npc_id}`, `POST /characters/{id}/escrow` e
//! `POST /escrows/{id}/{deliver|return|cancel}` usando [`crate::banco::Banco`].
//! Os avaliadores em memória continuam existindo para os testes de contrato.

use crate::acoes::carteira::{CorpoAjuste, ErroCarteira};
use crate::acoes::moderacao::{CorpoModeracao, ErroModeracao, RepositorioModeracao};
use crate::auth::{ConfigAuth, ErroAuth, Papel};
use crate::banco::{
    Banco, EstadoAcao, PedidoAjuste, PedidoModeracao, ResultadoAjuste, ResultadoModeracao,
};
use crate::idempotencia::{chave_valida, ContextoIdempotencia, Inicio, RegistroIdempotencia};
use crate::observabilidade::Evento;
use crate::server::{CanalControle, ClienteControle};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener as TokioTcpListener, TcpStream as TokioTcpStream};

mod canal;
mod conta;
mod controle;
mod economia;
mod mercado;

/// Resposta HTTP mínima: estado, corpo JSON e cabeçalhos extras.
#[derive(Debug, PartialEq, Eq)]
pub struct Resposta {
    /// Status HTTP numérico.
    pub status: u16,
    /// Corpo JSON da resposta.
    pub corpo: String,
    /// Cabeçalhos adicionais (`Retry-After`, `Idempotency-Replayed`, …).
    pub cabecalhos: Vec<(String, String)>,
}

/// Corpo único de `/health`, na forma do contrato C4.
const CORPO_HEALTH: &str = r#"{"status":"ok"}"#;

fn resposta_health() -> Resposta {
    Resposta::nova(200, CORPO_HEALTH)
}

impl Resposta {
    /// Cria uma resposta sem cabeçalhos extras.
    pub fn nova(status: u16, corpo: impl Into<String>) -> Self {
        Self {
            status,
            corpo: corpo.into(),
            cabecalhos: Vec::new(),
        }
    }

    /// Acrescenta um cabeçalho à resposta.
    pub fn com_cabecalho(mut self, nome: impl Into<String>, valor: impl Into<String>) -> Self {
        self.cabecalhos.push((nome.into(), valor.into()));
        self
    }

    /// Indica se a resposta veio do corpo gravado de uma chave idempotente.
    pub fn repetida(&self) -> bool {
        self.cabecalhos.iter().any(|(nome, valor)| {
            nome.eq_ignore_ascii_case("Idempotency-Replayed") && valor == "true"
        })
    }

    fn razao(&self) -> &'static str {
        match self.status {
            200 => "OK",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            409 => "Conflict",
            422 => "Unprocessable Entity",
            428 => "Precondition Required",
            500 => "Internal Server Error",
            503 => "Service Unavailable",
            _ => "Internal Server Error",
        }
    }

    /// Serializa a resposta HTTP/1.1 com `Connection: close`.
    pub fn para_wire(&self) -> String {
        let mut saida = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\n",
            self.status,
            self.razao(),
            self.corpo.len()
        );
        for (nome, valor) in &self.cabecalhos {
            saida.push_str(&format!("{nome}: {valor}\r\n"));
        }
        saida.push_str("Connection: close\r\n\r\n");
        saida.push_str(&self.corpo);
        saida
    }
}

/// Interpreta a requisição e devolve a resposta da sonda.
///
/// `/health` responde sempre 200; `/ready` responde 200 só quando `pronto`; as
/// demais rotas exigem autenticação de serviço e `X-Trace-Id`.
pub fn avaliar(requisicao: &str, pronto: bool) -> Resposta {
    avaliar_autenticado(requisicao, pronto, &config_padrao())
}

/// Alias: avalia usando uma configuração explícita.
pub fn avaliar_autenticado(requisicao: &str, pronto: bool, config: &ConfigAuth) -> Resposta {
    avaliar_com_auth(requisicao, pronto, config)
}

/// Alias: avalia usando uma configuração explícita.
pub fn avaliar_com_auth(requisicao: &str, pronto: bool, config: &ConfigAuth) -> Resposta {
    avaliar_com_config(requisicao, pronto, config)
}

/// Alias: avalia usando uma configuração explícita.
pub fn avaliar_com_config(requisicao: &str, pronto: bool, config: &ConfigAuth) -> Resposta {
    avaliar_interno(requisicao, pronto, config, None)
}

/// Alias: avalia usando uma configuração explícita.
pub fn avaliar_auth(requisicao: &str, pronto: bool, config: &ConfigAuth) -> Resposta {
    avaliar_interno(requisicao, pronto, config, None)
}

fn avaliar_interno(
    requisicao: &str,
    pronto: bool,
    config: &ConfigAuth,
    store: Option<&RegistroIdempotencia>,
) -> Resposta {
    let primeira_linha = requisicao.lines().next().unwrap_or("").trim();
    let mut partes = primeira_linha.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("");

    if metodo != "GET" {
        return Resposta::nova(405, "{\"erro\":\"metodo\"}");
    }

    match caminho {
        "/health" => resposta_health(),
        "/ready" if pronto => Resposta::nova(200, "{\"pronto\":true}"),
        "/ready" => Resposta::nova(503, "{\"erro\":\"ADM_DB_UNAVAILABLE\"}"),
        _ => {
            let authorization = obter_header(requisicao, "authorization");
            let trace = obter_header(requisicao, "x-trace-id");

            match config.verificar(authorization.as_deref()) {
                Err(ErroAuth::SemToken | ErroAuth::TokenInvalido) => {
                    Resposta::nova(401, "{\"erro\":\"ADM_UNAUTHORIZED\"}")
                }
                Err(ErroAuth::PapelInsuficiente) => {
                    Resposta::nova(403, "{\"erro\":\"ADM_FORBIDDEN\"}")
                }
                Ok(_papel) => {
                    let trace_ok = trace
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .is_some();
                    if !trace_ok {
                        return Resposta::nova(400, "{\"erro\":\"ADM_INVALID_HEADER\"}");
                    }
                    if let Some(resposta) = consultar_acao(caminho, store) {
                        return resposta;
                    }
                    Resposta::nova(404, "{\"erro\":\"rota\"}")
                }
            }
        }
    }
}

/// Avalia a requisição consultando o registro de idempotência em memória.
///
/// `GET /actions/{key}` devolve status e corpo gravados quando a chave foi
/// concluída; sem o registro (produção sem banco) a rota é `404`.
pub fn avaliar_com_idempotencia(
    requisicao: &str,
    pronto: bool,
    config: &ConfigAuth,
    store: &RegistroIdempotencia,
) -> Resposta {
    avaliar_interno(requisicao, pronto, config, Some(store))
}

/// Estado que a rota de moderação precisa para executar sem banco.
pub struct EstadoModeracao<'a> {
    /// Registro de idempotência da requisição.
    pub idempotencia: &'a mut RegistroIdempotencia,
    /// Estado de moderação das contas.
    pub moderacao: &'a mut RepositorioModeracao,
}

/// Avalia a requisição com a rota `POST /accounts/{id}/moderation` em memória.
pub fn avaliar_com_moderacao(
    requisicao: &str,
    pronto: bool,
    config: &ConfigAuth,
    estado: &mut EstadoModeracao<'_>,
) -> Resposta {
    let (metodo, caminho) = primeira_linha(requisicao);
    if let Some(resposta) = resposta_saude(metodo, caminho, pronto) {
        return resposta;
    }

    let rota_moderacao = metodo == "POST" && caminho_moderacao(caminho).is_some();
    let rota_consulta = metodo == "GET" && caminho.starts_with("/actions/");
    let minimo = if rota_moderacao {
        Papel::Moderator
    } else {
        Papel::Admin
    };

    let trace = match autenticar(config, requisicao, minimo) {
        Ok(trace) => trace,
        Err(resposta) => return resposta,
    };

    if rota_consulta {
        return consultar_acao(caminho, Some(&*estado.idempotencia))
            .unwrap_or_else(|| Resposta::nova(404, "{\"erro\":\"rota\"}"));
    }
    if rota_moderacao {
        return tratar_moderacao(requisicao, caminho, &trace, estado);
    }
    if metodo != "GET" {
        return Resposta::nova(405, "{\"erro\":\"metodo\"}");
    }
    Resposta::nova(404, "{\"erro\":\"rota\"}")
}

/// Atende a requisição usando o pool e as transações de [`Banco`].
///
/// `GET /health` não toca no banco; `GET /ready` faz um `SELECT` real. As rotas
/// de ação usam autenticação de serviço (Admin para consulta, Moderator para
/// moderação) e exigem `X-Trace-Id`.
pub async fn avaliar_com_banco(requisicao: &str, banco: &Banco, config: &ConfigAuth) -> Resposta {
    let controle = ClienteControle::indisponivel();
    avaliar_com_banco_e_controle(requisicao, banco, config, &controle).await
}

/// Atende a requisição usando o pool e um cliente de controle explícito.
///
/// É a forma de produção e a usada pelos testes de kick/broadcast; o dublê
/// implementa [`CanalControle`] e nenhum teste precisa de um processo real do
/// `wyd-server`.
pub async fn avaliar_com_banco_e_controle(
    requisicao: &str,
    banco: &Banco,
    config: &ConfigAuth,
    canal: &dyn CanalControle,
) -> Resposta {
    let (metodo, caminho) = primeira_linha(requisicao);
    if metodo == "GET" && caminho == "/health" {
        return resposta_health();
    }
    if metodo == "GET" && caminho == "/ready" {
        return if banco.pronto().await {
            Resposta::nova(200, "{\"pronto\":true}")
        } else {
            Resposta::nova(503, "{\"erro\":\"ADM_DB_UNAVAILABLE\"}")
        };
    }

    let rota = Rota::reconhecer(metodo, caminho);
    let trace = obter_header(requisicao, "x-trace-id")
        .map(|trace| trace.trim().to_string())
        .unwrap_or_default();
    let resposta = despachar_rota(requisicao, metodo, caminho, banco, config, canal, rota).await;
    if let Some(rota) = rota {
        Evento::da_resposta(&trace, rota.acao, rota.modelo, &resposta).emitir();
    }
    resposta
}

/// Rota de ação reconhecida antes da autenticação.
///
/// A ação e a rota-modelo são fechadas para o log; o `tipo` decide o papel
/// mínimo e o handler. Caminho fora da tabela cai em `None` e preserva o
/// `401/403/404/405` anterior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rota {
    tipo: TipoRota,
    acao: &'static str,
    modelo: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TipoRota {
    Conta,
    Moderacao,
    Carteira,
    Kick,
    Broadcast,
    Canal,
    Imposto,
    Preco,
    Custodia,
    Escrow,
    Consulta,
}

impl Rota {
    fn reconhecer(metodo: &str, caminho: &str) -> Option<Self> {
        match metodo {
            "POST" if conta::eh_conta(caminho) => Some(Self {
                tipo: TipoRota::Conta,
                acao: "admin.account.create",
                modelo: "/accounts",
            }),
            "POST" if caminho_moderacao(caminho).is_some() => Some(Self {
                tipo: TipoRota::Moderacao,
                acao: "admin.account.moderate",
                modelo: "/accounts/{id}/moderation",
            }),
            "POST" if caminho_carteira(caminho).is_some() => Some(Self {
                tipo: TipoRota::Carteira,
                acao: "admin.wallet.adjust",
                modelo: "/accounts/{id}/wallet-adjustments",
            }),
            "POST" if controle::caminho_kick(caminho).is_some() => Some(Self {
                tipo: TipoRota::Kick,
                acao: "admin.session.kick",
                modelo: "/sessions/{id}/kick",
            }),
            "POST" if controle::eh_broadcast(caminho) => Some(Self {
                tipo: TipoRota::Broadcast,
                acao: "admin.broadcast",
                modelo: "/broadcasts",
            }),
            "PUT" if canal::caminho_canal(caminho).is_some() => Some(Self {
                tipo: TipoRota::Canal,
                acao: "admin.channel.update",
                modelo: "/channels/{group_id}/{channel}",
            }),
            "PUT" if economia::caminho_imposto(caminho).is_some() => Some(Self {
                tipo: TipoRota::Imposto,
                acao: "admin.city.tax",
                modelo: "/cities/{code}/tax",
            }),
            "PUT" if economia::caminho_preco(caminho).is_some() => Some(Self {
                tipo: TipoRota::Preco,
                acao: "admin.item.price",
                modelo: "/items/{item_index}/prices/{npc_id}",
            }),
            "POST" if mercado::caminho_custodia(caminho).is_some() => Some(Self {
                tipo: TipoRota::Custodia,
                acao: "admin.escrow.hold",
                modelo: "/characters/{id}/escrow",
            }),
            "POST" if mercado::caminho_escrow(caminho).is_some() => {
                let (_, operacao) = mercado::caminho_escrow(caminho)?;
                let (acao, modelo) = match operacao {
                    mercado::RotaEscrow::Entregar => {
                        ("admin.escrow.deliver", "/escrows/{id}/deliver")
                    }
                    mercado::RotaEscrow::Devolver => {
                        ("admin.escrow.return", "/escrows/{id}/return")
                    }
                    mercado::RotaEscrow::Cancelar => {
                        ("admin.escrow.cancel", "/escrows/{id}/cancel")
                    }
                };
                Some(Self {
                    tipo: TipoRota::Escrow,
                    acao,
                    modelo,
                })
            }
            "GET" if caminho.starts_with("/actions/") => Some(Self {
                tipo: TipoRota::Consulta,
                acao: "admin.action.read",
                modelo: "/actions/{key}",
            }),
            _ => None,
        }
    }

    fn papel(self) -> Papel {
        match self.tipo {
            TipoRota::Moderacao | TipoRota::Kick | TipoRota::Broadcast => Papel::Moderator,
            _ => Papel::Admin,
        }
    }
}

async fn despachar_rota(
    requisicao: &str,
    metodo: &str,
    caminho: &str,
    banco: &Banco,
    config: &ConfigAuth,
    canal: &dyn CanalControle,
    rota: Option<Rota>,
) -> Resposta {
    let minimo = rota.map(Rota::papel).unwrap_or(Papel::Admin);
    let trace = match autenticar(config, requisicao, minimo) {
        Ok(trace) => trace,
        Err(resposta) => return resposta,
    };
    let Some(rota) = rota else {
        return if metodo == "GET" {
            Resposta::nova(404, "{\"erro\":\"rota\"}")
        } else {
            Resposta::nova(405, "{\"erro\":\"metodo\"}")
        };
    };
    match rota.tipo {
        TipoRota::Conta => conta::tratar_conta(requisicao, &trace, banco).await,
        TipoRota::Consulta => consultar_acao_banco(caminho, banco).await,
        TipoRota::Kick => controle::tratar_kick(requisicao, caminho, &trace, banco, canal).await,
        TipoRota::Broadcast => {
            controle::tratar_broadcast(requisicao, caminho, &trace, banco, canal).await
        }
        TipoRota::Canal => canal::tratar_canal(requisicao, caminho, &trace, banco).await,
        TipoRota::Imposto => economia::tratar_imposto(requisicao, caminho, &trace, banco).await,
        TipoRota::Preco => economia::tratar_preco(requisicao, caminho, &trace, banco).await,
        TipoRota::Custodia => mercado::tratar_custodia(requisicao, caminho, &trace, banco).await,
        TipoRota::Escrow => mercado::tratar_escrow(requisicao, caminho, &trace, banco).await,
        TipoRota::Moderacao => tratar_moderacao_banco(requisicao, caminho, &trace, banco).await,
        TipoRota::Carteira => tratar_carteira_banco(requisicao, caminho, &trace, banco).await,
    }
}

async fn consultar_acao_banco(caminho: &str, banco: &Banco) -> Resposta {
    let chave = match caminho.strip_prefix("/actions/") {
        Some(chave) if !chave.is_empty() && !chave.contains('/') => chave,
        _ => return Resposta::nova(404, "{\"erro\":\"rota\"}"),
    };
    if !chave_valida(chave) {
        return Resposta::nova(400, "{\"erro\":\"ADM_INVALID_HEADER\"}");
    }
    match banco.consultar_acao(chave).await {
        Ok(Some(EstadoAcao::Concluida { status, corpo })) => Resposta::nova(status, corpo),
        Ok(Some(EstadoAcao::Falha)) => Resposta::nova(200, "{\"state\":\"failed\"}"),
        Ok(None) => Resposta::nova(404, "{\"erro\":\"rota\"}"),
        Err(_) => Resposta::nova(503, "{\"erro\":\"ADM_DB_UNAVAILABLE\"}"),
    }
}

async fn tratar_moderacao_banco(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Resposta {
    let conta_id = match caminho_moderacao(caminho) {
        Some(id) => id,
        None => return erro_json(404, "ADM_NOT_FOUND", trace),
    };
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();
    let corpo = match CorpoModeracao::de_json(&corpo_json) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_json(erro.status(), erro.codigo(), trace),
    };
    let pedido = PedidoModeracao {
        conta_id,
        staff_person_id: staff,
        trace_id: trace.to_string(),
        chave,
        corpo_json,
        corpo,
    };

    match banco.moderar(&pedido).await {
        Ok(ResultadoModeracao::Executada(resposta)) => Resposta::nova(200, resposta.para_json()),
        Ok(ResultadoModeracao::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(ErroModeracao::IdempotenciaEmExecucao) => {
            erro_json(409, "ADM_IDEMPOTENCY_IN_PROGRESS", trace).com_cabecalho("Retry-After", "1")
        }
        Err(erro) => erro_json(erro.status(), erro.codigo(), trace),
    }
}

fn primeira_linha(requisicao: &str) -> (&str, &str) {
    let linha = requisicao.lines().next().unwrap_or("").trim();
    let mut partes = linha.split_whitespace();
    (partes.next().unwrap_or(""), partes.next().unwrap_or(""))
}

fn resposta_saude(metodo: &str, caminho: &str, pronto: bool) -> Option<Resposta> {
    if metodo != "GET" {
        return None;
    }
    match caminho {
        "/health" => Some(resposta_health()),
        "/ready" if pronto => Some(Resposta::nova(200, "{\"pronto\":true}")),
        "/ready" => Some(Resposta::nova(503, "{\"erro\":\"ADM_DB_UNAVAILABLE\"}")),
        _ => None,
    }
}

fn autenticar(config: &ConfigAuth, requisicao: &str, minimo: Papel) -> Result<String, Resposta> {
    let authorization = obter_header(requisicao, "authorization");
    match config.verificar_papel(authorization.as_deref(), minimo) {
        Err(ErroAuth::SemToken | ErroAuth::TokenInvalido) => {
            Err(Resposta::nova(401, "{\"erro\":\"ADM_UNAUTHORIZED\"}"))
        }
        Err(ErroAuth::PapelInsuficiente) => {
            Err(Resposta::nova(403, "{\"erro\":\"ADM_FORBIDDEN\"}"))
        }
        Ok(_) => match obter_header(requisicao, "x-trace-id")
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
        {
            Some(trace) => Ok(trace),
            None => Err(Resposta::nova(400, "{\"erro\":\"ADM_INVALID_HEADER\"}")),
        },
    }
}

fn caminho_moderacao(caminho: &str) -> Option<i64> {
    let resto = caminho.strip_prefix("/accounts/")?;
    let id = resto.strip_suffix("/moderation")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    id.parse::<i64>().ok()
}

fn caminho_carteira(caminho: &str) -> Option<i64> {
    let resto = caminho.strip_prefix("/accounts/")?;
    let id = resto.strip_suffix("/wallet-adjustments")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    id.parse::<i64>().ok()
}

/// Lê `X-Staff-Person-Id` e `Idempotency-Key`, no envelope do C4.
pub(super) fn staff_e_chave(requisicao: &str, trace: &str) -> Result<(i64, String), Resposta> {
    let staff = obter_header(requisicao, "x-staff-person-id")
        .and_then(|v| v.trim().parse::<i64>().ok())
        .filter(|staff| *staff > 0)
        .ok_or_else(|| erro_json(400, "ADM_INVALID_HEADER", trace))?;
    let chave = match obter_header(requisicao, "idempotency-key") {
        None => return Err(erro_json(428, "ADM_IDEMPOTENCY_REQUIRED", trace)),
        Some(chave) if !chave_valida(chave.trim()) => {
            return Err(erro_json(400, "ADM_INVALID_HEADER", trace))
        }
        Some(chave) => chave.trim().to_string(),
    };
    Ok((staff, chave))
}

async fn tratar_carteira_banco(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Resposta {
    let conta_id = match caminho_carteira(caminho) {
        Some(id) => id,
        None => return erro_json(404, "ADM_NOT_FOUND", trace),
    };
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_json = obter_corpo(requisicao).to_string();
    let corpo = match CorpoAjuste::de_json(&corpo_json) {
        Ok(corpo) => corpo,
        Err(erro) => return erro_json(erro.status(), erro.codigo(), trace),
    };
    if let Err(erro) = corpo.validar() {
        return erro_json(erro.status(), erro.codigo(), trace);
    }
    let pedido = PedidoAjuste {
        conta_id,
        staff_person_id: staff,
        trace_id: trace.to_string(),
        chave,
        corpo_json,
        corpo,
    };

    match banco.ajustar_carteira(&pedido).await {
        Ok(ResultadoAjuste::Executada(resposta)) => Resposta::nova(200, resposta.para_json()),
        Ok(ResultadoAjuste::Replay { status, corpo }) => {
            Resposta::nova(status, corpo).com_cabecalho("Idempotency-Replayed", "true")
        }
        Err(ErroCarteira::IdempotenciaEmExecucao) => {
            erro_json(409, "ADM_IDEMPOTENCY_IN_PROGRESS", trace).com_cabecalho("Retry-After", "1")
        }
        Err(erro) => erro_json(erro.status(), erro.codigo(), trace),
    }
}

fn tratar_moderacao(
    requisicao: &str,
    caminho: &str,
    trace: &str,
    estado: &mut EstadoModeracao<'_>,
) -> Resposta {
    let conta_id = match caminho_moderacao(caminho) {
        Some(id) => id,
        None => return erro_json(404, "ADM_NOT_FOUND", trace),
    };
    let (staff, chave) = match staff_e_chave(requisicao, trace) {
        Ok(par) => par,
        Err(resposta) => return resposta,
    };

    let corpo_texto = obter_corpo(requisicao);
    let contexto = ContextoIdempotencia::novo(
        "portal",
        "POST",
        "/accounts/{id}/moderation",
        chave,
        corpo_texto,
    );
    match estado.idempotencia.begin(&contexto) {
        Ok(Inicio::Replay { status, corpo }) => {
            return Resposta::nova(status, corpo);
        }
        Ok(Inicio::Executar) => {}
        Err(erro) => return erro_json(erro.status(), erro.codigo(), trace),
    }

    let corpo = match CorpoModeracao::de_json(corpo_texto) {
        Ok(corpo) => corpo,
        Err(erro) => {
            let _ = estado.idempotencia.fail(&contexto);
            return erro_json(erro.status(), erro.codigo(), trace);
        }
    };

    match estado
        .moderacao
        .moderar(conta_id, staff, &corpo, trace, &instante_utc())
    {
        Ok(resposta) => {
            let corpo = resposta.para_json();
            let _ = estado.idempotencia.complete(&contexto, 200, corpo.clone());
            Resposta::nova(200, corpo)
        }
        Err(erro) => {
            let _ = estado.idempotencia.fail(&contexto);
            erro_json(erro.status(), erro.codigo(), trace)
        }
    }
}

/// Erro no envelope do contrato C4 (`error.code` + `error.trace_id`).
pub(super) fn erro_json(status: u16, codigo: &str, trace: &str) -> Resposta {
    let corpo = serde_json::json!({
        "error": { "code": codigo, "trace_id": trace }
    })
    .to_string();
    Resposta::nova(status, corpo)
}

pub(super) fn obter_corpo(requisicao: &str) -> &str {
    if let Some(pos) = requisicao.find("\r\n\r\n") {
        &requisicao[pos + 4..]
    } else if let Some(pos) = requisicao.find("\n\n") {
        &requisicao[pos + 2..]
    } else {
        ""
    }
}

/// Instante UTC em RFC 3339, para o repositório de referência.
///
/// Em produção o instante vem do `now()` do banco.
fn instante_utc() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let dias = segundos.div_euclid(86_400);
    let resto = segundos.rem_euclid(86_400);
    let (hora, minuto, segundo) = (resto / 3_600, (resto % 3_600) / 60, resto % 60);
    let (ano, mes, dia) = civil_from_days(dias);
    format!("{ano:04}-{mes:02}-{dia:02}T{hora:02}:{minuto:02}:{segundo:02}Z")
}

fn civil_from_days(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let ano = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if mes <= 2 { ano + 1 } else { ano }, mes, dia)
}

fn consultar_acao(caminho: &str, store: Option<&RegistroIdempotencia>) -> Option<Resposta> {
    let chave = caminho.strip_prefix("/actions/")?;
    if chave.is_empty() || chave.contains('/') {
        return None;
    }
    if !crate::idempotencia::chave_valida(chave) {
        return Some(Resposta::nova(400, "{\"erro\":\"ADM_INVALID_HEADER\"}"));
    }
    let gravada = store?.consultar_por_chave(chave)?;
    Some(Resposta::nova(gravada.status, gravada.corpo))
}

pub(super) fn obter_header(requisicao: &str, nome: &str) -> Option<String> {
    for linha in requisicao.lines().skip(1) {
        if linha.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = linha.split_once(':') {
            if k.trim().eq_ignore_ascii_case(nome) {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

/// Tokens de desenvolvimento e de ambiente (até dois durante a rotação).
pub fn config_padrao() -> ConfigAuth {
    let mut tokens: Vec<(String, Papel)> = vec![
        ("admin-token".into(), Papel::Admin),
        ("admin-token-next".into(), Papel::Admin),
        ("moderator-token".into(), Papel::Moderator),
        ("member-token".into(), Papel::Member),
    ];
    if let Ok(t) = std::env::var("WYD_ADMIN_SERVICE_TOKEN") {
        if !t.trim().is_empty() {
            tokens.push((t.trim().to_string(), Papel::Admin));
        }
    }
    if let Ok(t) = std::env::var("WYD_ADMIN_SERVICE_TOKEN_NEXT") {
        if !t.trim().is_empty() {
            tokens.push((t.trim().to_string(), Papel::Admin));
        }
    }
    if let Ok(t) = std::env::var("WYD_ADMIN_SERVICE_TOKEN_MODERATOR") {
        if !t.trim().is_empty() {
            tokens.push((t.trim().to_string(), Papel::Moderator));
        }
    }
    if let Ok(t) = std::env::var("WYD_ADMIN_SERVICE_TOKEN_MEMBER") {
        if !t.trim().is_empty() {
            tokens.push((t.trim().to_string(), Papel::Member));
        }
    }
    ConfigAuth { tokens }
}

fn atender(mut conexao: TcpStream, pronto: bool) -> std::io::Result<()> {
    let mut leitor = BufReader::new(&conexao);
    let mut requisicao = String::new();
    loop {
        let mut linha = String::new();
        let n = leitor.read_line(&mut linha)?;
        if n == 0 {
            break;
        }
        requisicao.push_str(&linha);
        if linha == "\r\n" || linha == "\n" {
            break;
        }
    }
    let resposta = avaliar(requisicao.trim_end(), pronto);
    conexao.write_all(resposta.para_wire().as_bytes())?;
    conexao.flush()
}

async fn atender_com_banco(
    mut conexao: TokioTcpStream,
    banco: Banco,
    config: ConfigAuth,
    controle: ClienteControle,
) -> std::io::Result<()> {
    let requisicao = ler_requisicao(&mut conexao).await?;
    let resposta = avaliar_com_banco_e_controle(&requisicao, &banco, &config, &controle).await;
    conexao.write_all(resposta.para_wire().as_bytes()).await?;
    conexao.flush().await
}

async fn ler_requisicao(conexao: &mut TokioTcpStream) -> std::io::Result<String> {
    let mut dados = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        let n = conexao.read(&mut buffer).await?;
        if n == 0 {
            break;
        }
        dados.extend_from_slice(&buffer[..n]);
        if let Some(fim) = encontrar(&dados, b"\r\n\r\n") {
            let headers = String::from_utf8_lossy(&dados[..fim + 4]).to_string();
            let tamanho = content_length(&headers).unwrap_or(0);
            while dados.len() < fim + 4 + tamanho {
                let n = conexao.read(&mut buffer).await?;
                if n == 0 {
                    break;
                }
                dados.extend_from_slice(&buffer[..n]);
            }
            break;
        }
    }
    Ok(String::from_utf8_lossy(&dados).to_string())
}

fn content_length(headers: &str) -> Option<usize> {
    headers.lines().find_map(|linha| {
        let (nome, valor) = linha.split_once(':')?;
        if nome.trim().eq_ignore_ascii_case("content-length") {
            valor.trim().parse().ok()
        } else {
            None
        }
    })
}

fn encontrar(dados: &[u8], agulha: &[u8]) -> Option<usize> {
    dados
        .windows(agulha.len())
        .position(|janela| janela == agulha)
}

/// Verdadeiro quando a linha de status HTTP é 200.
pub fn status_ok(linha: &str) -> bool {
    linha.starts_with("HTTP/1.1 200") || linha.starts_with("HTTP/1.0 200")
}

/// Sonda o próprio processo por TCP — usada pelo `HEALTHCHECK` do container.
pub fn sondar(endereco: &str) -> std::io::Result<bool> {
    let mut conexao = TcpStream::connect(endereco)?;
    conexao.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    let mut leitor = BufReader::new(conexao);
    let mut linha = String::new();
    leitor.read_line(&mut linha)?;
    Ok(status_ok(&linha))
}

/// Escuta `endereco` e atende as sondas em memória até o processo encerrar.
///
/// Produção usa [`servir_com_banco`]; esta função existe para os testes de fumaça.
pub fn servir(endereco: &str, pronto: bool) -> std::io::Result<()> {
    let listener = TcpListener::bind(endereco)?;
    for conexao in listener.incoming() {
        match conexao {
            Ok(conexao) => {
                std::thread::spawn(move || {
                    let _ = atender(conexao, pronto);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

/// Escuta `endereco` e atende as rotas do contrato com o pool de [`Banco`].
pub async fn servir_com_banco(
    endereco: &str,
    banco: Banco,
    config: ConfigAuth,
) -> std::io::Result<()> {
    servir_com_banco_e_controle(endereco, banco, config, ClienteControle::indisponivel()).await
}

/// Escuta `endereco` e atende as rotas com pool e cliente de controle.
pub async fn servir_com_banco_e_controle(
    endereco: &str,
    banco: Banco,
    config: ConfigAuth,
    controle: ClienteControle,
) -> std::io::Result<()> {
    let listener = TokioTcpListener::bind(endereco).await?;
    loop {
        let (conexao, _) = listener.accept().await?;
        let banco = banco.clone();
        let config = config.clone();
        let controle = controle.clone();
        tokio::spawn(async move {
            let _ = atender_com_banco(conexao, banco, config, controle).await;
        });
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn health_responde_200() {
        assert_eq!(avaliar("GET /health HTTP/1.1", false).status, 200);
    }

    #[test]
    fn ready_depende_do_estado() {
        assert_eq!(avaliar("GET /ready HTTP/1.1", true).status, 200);
        assert_eq!(avaliar("GET /ready HTTP/1.1", false).status, 503);
    }

    #[test]
    fn status_ok_reconhece_somente_200() {
        assert!(status_ok("HTTP/1.1 200 OK\r\n"));
        assert!(!status_ok("HTTP/1.1 503 Service Unavailable\r\n"));
        assert!(!status_ok(""));
    }

    #[test]
    fn rota_desconhecida_e_metodo_invalido() {
        let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: t1";
        assert_eq!(avaliar(req, true).status, 404);
        assert_eq!(avaliar("DELETE /health HTTP/1.1", true).status, 405);
    }

    #[test]
    fn auth_401_sem_token() {
        let req = "GET /acoes HTTP/1.1";
        assert_eq!(avaliar(req, true).status, 401);
    }

    #[test]
    fn auth_403_member() {
        let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer member-token\r\nX-Trace-Id: t1";
        assert_eq!(avaliar(req, true).status, 403);
    }

    #[test]
    fn auth_400_sem_trace() {
        let req = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token";
        assert_eq!(avaliar(req, true).status, 400);
    }

    #[test]
    fn auth_rotacao_dois_tokens() {
        let req1 = "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: t1";
        let req2 =
            "GET /acoes HTTP/1.1\r\nAuthorization: Bearer admin-token-next\r\nX-Trace-Id: t1";
        assert_eq!(avaliar(req1, true).status, 404);
        assert_eq!(avaliar(req2, true).status, 404);
    }

    #[test]
    fn rota_reconhecida_leva_acao_modelo_e_papel() {
        for (metodo, caminho, acao, modelo, papel) in casos_de_rota() {
            let rota = Rota::reconhecer(metodo, caminho).expect(caminho);
            assert_eq!(rota.acao, acao, "{caminho}");
            assert_eq!(rota.modelo, modelo, "{caminho}");
            assert_eq!(rota.papel(), papel, "{caminho}");
        }
    }

    /// Contrato de roteamento na íntegra: conta/canal e depois comércio/escrow.
    fn casos_de_rota() -> Vec<(
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        Papel,
    )> {
        let mut casos = rotas_de_conta_e_canal();
        casos.extend(rotas_de_comercio_e_escrow());
        casos
    }

    /// Moderação, carteira, kick, broadcast, canal e imposto.
    fn rotas_de_conta_e_canal() -> Vec<(
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        Papel,
    )> {
        vec![
            (
                "POST",
                "/accounts/7/moderation",
                "admin.account.moderate",
                "/accounts/{id}/moderation",
                Papel::Moderator,
            ),
            (
                "POST",
                "/accounts/7/wallet-adjustments",
                "admin.wallet.adjust",
                "/accounts/{id}/wallet-adjustments",
                Papel::Admin,
            ),
            (
                "POST",
                "/sessions/7/kick",
                "admin.session.kick",
                "/sessions/{id}/kick",
                Papel::Moderator,
            ),
            (
                "POST",
                "/broadcasts",
                "admin.broadcast",
                "/broadcasts",
                Papel::Moderator,
            ),
            (
                "PUT",
                "/channels/1/2",
                "admin.channel.update",
                "/channels/{group_id}/{channel}",
                Papel::Admin,
            ),
            (
                "PUT",
                "/cities/armia/tax",
                "admin.city.tax",
                "/cities/{code}/tax",
                Papel::Admin,
            ),
        ]
    }

    /// Preço de item, escrow (segurar, entregar, devolver, cancelar) e leitura de ação.
    fn rotas_de_comercio_e_escrow() -> Vec<(
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        Papel,
    )> {
        vec![
            (
                "PUT",
                "/items/100/prices/7",
                "admin.item.price",
                "/items/{item_index}/prices/{npc_id}",
                Papel::Admin,
            ),
            (
                "POST",
                "/characters/7/escrow",
                "admin.escrow.hold",
                "/characters/{id}/escrow",
                Papel::Admin,
            ),
            (
                "POST",
                "/escrows/7/deliver",
                "admin.escrow.deliver",
                "/escrows/{id}/deliver",
                Papel::Admin,
            ),
            (
                "POST",
                "/escrows/7/return",
                "admin.escrow.return",
                "/escrows/{id}/return",
                Papel::Admin,
            ),
            (
                "POST",
                "/escrows/7/cancel",
                "admin.escrow.cancel",
                "/escrows/{id}/cancel",
                Papel::Admin,
            ),
            (
                "GET",
                "/actions/chave-00000001",
                "admin.action.read",
                "/actions/{key}",
                Papel::Admin,
            ),
        ]
    }

    #[test]
    fn rota_fora_da_tabela_nao_reconhece() {
        assert!(Rota::reconhecer("GET", "/accounts/7/moderation").is_none());
        assert!(Rota::reconhecer("POST", "/acoes").is_none());
        assert!(Rota::reconhecer("POST", "/escrows/7/outra").is_none());
    }

    #[test]
    fn repetida_depende_do_cabecalho() {
        assert!(!Resposta::nova(200, "{}").repetida());
        assert!(Resposta::nova(200, "{}")
            .com_cabecalho("Idempotency-Replayed", "true")
            .repetida());
        assert!(!Resposta::nova(200, "{}")
            .com_cabecalho("Idempotency-Replayed", "false")
            .repetida());
    }

    #[test]
    fn para_wire_inclui_cabecalhos_extras() {
        let resposta = Resposta::nova(409, "{\"erro\":\"x\"}").com_cabecalho("Retry-After", "1");
        let wire = resposta.para_wire();
        assert!(wire.contains("HTTP/1.1 409 Conflict\r\n"));
        assert!(wire.contains("Retry-After: 1\r\n"));
        assert!(wire.contains("Content-Length: 12\r\n"));
    }
}
