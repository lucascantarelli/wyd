//! `/health` e `/ready` do processo — módulo `health` do plano do `wyd-server`.
//!
//! Escopo desta estrutura inicial: provar que o processo sobe, responde e é
//! encerrável. Não é o `EPROD`: não abre o CPSock, não fala com o cliente do jogo e
//! não conhece conta, canal ou protocolo.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

use crate::control::Controle;

/// Resposta HTTP mínima de uma sonda: estado numérico e corpo JSON fixo.
#[derive(Debug, PartialEq, Eq)]
pub struct Resposta {
    /// Código de status HTTP (ex.: 200, 404, 503).
    pub status: u16,
    /// Corpo da resposta.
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
            413 => "Payload Too Large",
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

/// Interpreta a linha de requisição e devolve a resposta da sonda.
///
/// `/health` responde sempre 200 (processo vivo); `/ready` responde 200 só quando
/// `pronto`; `/serv00.htm` devolve o corpo de status do canal (contagens por canal);
/// qualquer outro caminho é 404 e qualquer método diferente de `GET` é 405.
pub fn avaliar(requisicao: &str, pronto: bool, contagens: &[usize]) -> Resposta {
    let mut partes = requisicao.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("");
    if metodo != "GET" {
        return Resposta {
            status: 405,
            corpo: String::from("{\"erro\":\"metodo\"}"),
        };
    }
    match caminho {
        "/health" => Resposta {
            status: 200,
            corpo: String::from("{\"ok\":true}"),
        },
        "/serv00.htm" => Resposta {
            status: 200,
            corpo: crate::status::render_status_body(&crate::status::online_por_canal(contagens)),
        },
        "/ready" if pronto => Resposta {
            status: 200,
            corpo: String::from("{\"pronto\":true}"),
        },
        "/ready" => Resposta {
            status: 503,
            corpo: String::from("{\"pronto\":false}"),
        },
        _ => Resposta {
            status: 404,
            corpo: String::from("{\"erro\":\"rota\"}"),
        },
    }
}

fn atender(
    mut conexao: TcpStream,
    pronto: bool,
    contagens: &[usize],
    controle: Option<&Controle>,
) -> std::io::Result<()> {
    let mut leitor = BufReader::new(&conexao);
    let mut linha = String::new();
    leitor.read_line(&mut linha)?;
    let mut bruto = linha.clone();
    let mut tamanho_corpo = 0usize;
    loop {
        let mut cabecalho = String::new();
        if leitor.read_line(&mut cabecalho)? == 0 {
            break;
        }
        bruto.push_str(&cabecalho);
        if cabecalho == "\r\n" || cabecalho == "\n" {
            break;
        }
        if let Some((nome, valor)) = cabecalho.split_once(':') {
            if nome.eq_ignore_ascii_case("content-length") {
                tamanho_corpo = valor.trim().parse().unwrap_or(0);
            }
        }
    }
    if tamanho_corpo > 0 {
        let mut corpo = vec![0u8; tamanho_corpo];
        leitor.read_exact(&mut corpo)?;
        bruto.push_str(&String::from_utf8_lossy(&corpo));
    }
    let caminho = linha.split_whitespace().nth(1).unwrap_or("");
    let resposta = if caminho == "/internal/v1/control" {
        controle.map_or_else(
            || avaliar(linha.trim_end(), pronto, contagens),
            |controle| controle.atender(&bruto),
        )
    } else {
        avaliar(linha.trim_end(), pronto, contagens)
    };
    conexao.write_all(resposta.para_wire().as_bytes())?;
    conexao.flush()
}

/// Verdadeiro quando a linha de status HTTP é 200.
pub fn status_ok(linha: &str) -> bool {
    linha.starts_with("HTTP/1.1 200") || linha.starts_with("HTTP/1.0 200")
}

/// Endereço que a própria sonda deve procurar quando o bind é de qualquer interface.
///
/// O container escuta em `0.0.0.0:7101`, mas o `HEALTHCHECK --health` precisa conectar
/// em um endereço de destino válido; `0.0.0.0` não é destino. O host publicado continua
/// sendo o do Compose.
pub fn alvo_sonda(endereco: &str) -> String {
    match endereco.rsplit_once(':') {
        Some(("0.0.0.0", porta)) | Some(("[::]", porta)) => format!("127.0.0.1:{porta}"),
        _ => endereco.to_string(),
    }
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
    servir_com_contagens(endereco, pronto, Vec::new())
}

/// Escuta `endereco` publicando `/serv00.htm` com um contador por canal.
pub fn servir_com_contagens(
    endereco: &str,
    pronto: bool,
    contagens: Vec<usize>,
) -> std::io::Result<()> {
    servir_com_controle(
        endereco,
        pronto,
        contagens,
        Arc::new(Controle::desabilitado()),
    )
}

/// Escuta `endereco` publicando sondas e o controle administrativo no mesmo listener.
pub fn servir_com_controle(
    endereco: &str,
    pronto: bool,
    contagens: Vec<usize>,
    controle: Arc<Controle>,
) -> std::io::Result<()> {
    let listener = TcpListener::bind(endereco)?;
    for conexao in listener.incoming() {
        match conexao {
            Ok(conexao) => {
                let contagens = contagens.clone();
                let controle = Arc::clone(&controle);
                std::thread::spawn(move || {
                    // Sonda é uma linha e fecha: erro de escrita não derruba o processo.
                    let _ = atender(conexao, pronto, &contagens, Some(&controle));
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
        let resposta = avaliar("GET /health HTTP/1.1", false, &[]);
        assert_eq!(resposta.status, 200);
        assert_eq!(resposta.corpo, "{\"ok\":true}");
    }

    #[test]
    fn ready_depende_do_estado() {
        assert_eq!(avaliar("GET /ready HTTP/1.1", true, &[]).status, 200);
        assert_eq!(avaliar("GET /ready HTTP/1.1", false, &[]).status, 503);
    }

    #[test]
    fn rota_desconhecida_e_metodo_invalido() {
        assert_eq!(avaliar("GET /admin HTTP/1.1", true, &[]).status, 404);
        assert_eq!(avaliar("POST /health HTTP/1.1", true, &[]).status, 405);
    }

    #[test]
    fn status_ok_reconhece_somente_200() {
        assert!(status_ok("HTTP/1.1 200 OK\r\n"));
        assert!(!status_ok("HTTP/1.1 503 Service Unavailable\r\n"));
        assert!(!status_ok(""));
    }

    #[test]
    fn wire_tem_cabecalho_e_tamanho() {
        let wire = avaliar("GET /health HTTP/1.1", true, &[]).para_wire();
        assert!(wire.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(wire.contains("Content-Length: 11\r\n"));
        assert!(wire.ends_with("{\"ok\":true}"));
    }

    #[test]
    fn sonda_local_troca_bind_de_todas_as_interfaces() {
        assert_eq!(alvo_sonda("0.0.0.0:7101"), "127.0.0.1:7101");
        assert_eq!(alvo_sonda("[::]:7102"), "127.0.0.1:7102");
        assert_eq!(alvo_sonda("127.0.0.2:7102"), "127.0.0.2:7102");
    }
}
