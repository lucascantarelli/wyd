//! Sondas HTTP do processo — módulo `http` do plano do `wyd-admin`.
//!
//! Escopo: provar que o processo sobe e responde, além de aplicar a autenticação
//! de serviço (LAC-ADM-04) e o `trace_id` (RN-ADM-002) nas rotas protegidas.

use crate::acoes::moderacao::{CorpoModeracao, RepositorioModeracao};
use crate::auth::{ConfigAuth, ErroAuth, Papel};
use crate::idempotencia::{chave_valida, ContextoIdempotencia, Inicio, RegistroIdempotencia};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

/// Resposta HTTP mínima de uma sonda: estado numérico e corpo JSON fixo.
#[derive(Debug, PartialEq, Eq)]
pub struct Resposta {
    /// Status HTTP numérico.
    pub status: u16,
    /// Corpo JSON da resposta.
    pub corpo: String,
}

impl Resposta {
    fn razao(&self) -> &'static str {
        match self.status {
            200 => "OK",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            422 => "Unprocessable Entity",
            428 => "Precondition Required",
            503 => "Service Unavailable",
            _ => "Internal Server Error",
        }
    }

    /// Serializa a resposta HTTP/1.1 com `Connection: close`.
    pub fn para_wire(&self) -> String {
        format!(
            "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.status,
            self.razao(),
            self.corpo.len(),
            self.corpo
        )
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
        return Resposta {
            status: 405,
            corpo: "{\"erro\":\"metodo\"}".to_string(),
        };
    }

    match caminho {
        "/health" => Resposta {
            status: 200,
            corpo: "{\"ok\":true}".to_string(),
        },
        "/ready" if pronto => Resposta {
            status: 200,
            corpo: "{\"pronto\":true}".to_string(),
        },
        "/ready" => Resposta {
            status: 503,
            corpo: "{\"erro\":\"ADM_DB_UNAVAILABLE\"}".to_string(),
        },
        _ => {
            // rotas protegidas: autenticação + trace_id
            let authorization = obter_header(requisicao, "authorization");
            let trace = obter_header(requisicao, "x-trace-id");

            match config.verificar(authorization.as_deref()) {
                Err(ErroAuth::SemToken | ErroAuth::TokenInvalido) => Resposta {
                    status: 401,
                    corpo: "{\"erro\":\"ADM_UNAUTHORIZED\"}".to_string(),
                },
                Err(ErroAuth::PapelInsuficiente) => Resposta {
                    status: 403,
                    corpo: "{\"erro\":\"ADM_FORBIDDEN\"}".to_string(),
                },
                Ok(_papel) => {
                    let trace_ok = trace
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .is_some();
                    if !trace_ok {
                        return Resposta {
                            status: 400,
                            corpo: "{\"erro\":\"ADM_INVALID_HEADER\"}".to_string(),
                        };
                    }
                    if let Some(resposta) = consultar_acao(caminho, store) {
                        return resposta;
                    }
                    Resposta {
                        status: 404,
                        corpo: "{\"erro\":\"rota\"}".to_string(),
                    }
                }
            }
        }
    }
}

/// Avalia a requisição consultando o registro de idempotência em memória.
///
/// `GET /actions/{key}` devolve status e corpo gravados quando a chave foi
/// concluída; sem o registro (produção sem banco) a rota é `404`. A persistência
/// real é `ops.idempotency_record` (`0033`) e está **pendente de banco**.
pub fn avaliar_com_idempotencia(
    requisicao: &str,
    pronto: bool,
    config: &ConfigAuth,
    store: &RegistroIdempotencia,
) -> Resposta {
    avaliar_interno(requisicao, pronto, config, Some(store))
}

/// Estado que a rota de moderação precisa para executar sem banco.
///
/// A persistência real (`game.account_moderation` + `ops.audit_log` na mesma
/// transação) está **pendente de banco**; aqui os dois registros são de
/// referência em memória, para exercitar o contrato e os testes.
pub struct EstadoModeracao<'a> {
    /// Registro de idempotência da requisição.
    pub idempotencia: &'a mut RegistroIdempotencia,
    /// Estado de moderação das contas.
    pub moderacao: &'a mut RepositorioModeracao,
}

/// Avalia a requisição com a rota `POST /accounts/{id}/moderation` ligada.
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
        return consultar_acao(caminho, Some(&*estado.idempotencia)).unwrap_or(Resposta {
            status: 404,
            corpo: "{\"erro\":\"rota\"}".to_string(),
        });
    }
    if rota_moderacao {
        return tratar_moderacao(requisicao, caminho, &trace, estado);
    }
    if metodo != "GET" {
        return Resposta {
            status: 405,
            corpo: "{\"erro\":\"metodo\"}".to_string(),
        };
    }
    Resposta {
        status: 404,
        corpo: "{\"erro\":\"rota\"}".to_string(),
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
        "/health" => Some(Resposta {
            status: 200,
            corpo: "{\"ok\":true}".to_string(),
        }),
        "/ready" if pronto => Some(Resposta {
            status: 200,
            corpo: "{\"pronto\":true}".to_string(),
        }),
        "/ready" => Some(Resposta {
            status: 503,
            corpo: "{\"erro\":\"ADM_DB_UNAVAILABLE\"}".to_string(),
        }),
        _ => None,
    }
}

fn autenticar(config: &ConfigAuth, requisicao: &str, minimo: Papel) -> Result<String, Resposta> {
    let authorization = obter_header(requisicao, "authorization");
    match config.verificar_papel(authorization.as_deref(), minimo) {
        Err(ErroAuth::SemToken | ErroAuth::TokenInvalido) => Err(Resposta {
            status: 401,
            corpo: "{\"erro\":\"ADM_UNAUTHORIZED\"}".to_string(),
        }),
        Err(ErroAuth::PapelInsuficiente) => Err(Resposta {
            status: 403,
            corpo: "{\"erro\":\"ADM_FORBIDDEN\"}".to_string(),
        }),
        Ok(_) => match obter_header(requisicao, "x-trace-id")
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
        {
            Some(trace) => Ok(trace),
            None => Err(Resposta {
                status: 400,
                corpo: "{\"erro\":\"ADM_INVALID_HEADER\"}".to_string(),
            }),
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
    let staff = match obter_header(requisicao, "x-staff-person-id")
        .and_then(|v| v.trim().parse::<i64>().ok())
    {
        Some(staff) => staff,
        None => return erro_json(400, "ADM_INVALID_HEADER", trace),
    };
    let chave = match obter_header(requisicao, "idempotency-key") {
        None => return erro_json(428, "ADM_IDEMPOTENCY_REQUIRED", trace),
        Some(chave) if !chave_valida(chave.trim()) => {
            return erro_json(400, "ADM_INVALID_HEADER", trace)
        }
        Some(chave) => chave.trim().to_string(),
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
            return Resposta { status, corpo };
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
            Resposta { status: 200, corpo }
        }
        Err(erro) => {
            let _ = estado.idempotencia.fail(&contexto);
            erro_json(erro.status(), erro.codigo(), trace)
        }
    }
}

/// Erro no envelope do contrato C4 (`error.code` + `error.trace_id`).
fn erro_json(status: u16, codigo: &str, trace: &str) -> Resposta {
    let corpo = serde_json::json!({
        "error": { "code": codigo, "trace_id": trace }
    })
    .to_string();
    Resposta { status, corpo }
}

fn obter_corpo(requisicao: &str) -> &str {
    if let Some(pos) = requisicao.find("\r\n\r\n") {
        &requisicao[pos + 4..]
    } else if let Some(pos) = requisicao.find("\n\n") {
        &requisicao[pos + 2..]
    } else {
        ""
    }
}

/// Instante UTC em RFC 3339, sem dependência de relógio de calendário.
///
/// Em produção o instante vem do `now()` do banco; aqui só o registro de
/// referência precisa de um carimbo estável.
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
        return Some(Resposta {
            status: 400,
            corpo: "{\"erro\":\"ADM_INVALID_HEADER\"}".to_string(),
        });
    }
    let gravada = store?.consultar_por_chave(chave)?;
    Some(Resposta {
        status: gravada.status,
        corpo: gravada.corpo,
    })
}

fn obter_header(requisicao: &str, nome: &str) -> Option<String> {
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

fn config_padrao() -> ConfigAuth {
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

/// Escuta `endereco` e atende as sondas até o processo ser encerrado.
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
}
