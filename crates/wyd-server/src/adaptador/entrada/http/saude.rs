//! `/health`, `/ready` e `/serv00.htm` do processo.
//!
//! A sonda de saúde é do `wyd-net` (`probe`), o mesmo dono que o `wyd-admin` usa (`ORG-03`);
//! o `pub use` mantém `sondar` e `status_ok` junto do adaptador HTTP.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::aplicacao::publicar_status::PublicarStatus;
use crate::porta::metricas::Metricas;

pub use wyd_net::probe::{sondar, status_ok};

/// Sonda `/ready` por TCP, usada pelo `HEALTHCHECK` do container.
///
/// Devolve `Ok(true)` somente quando a linha de status é 200; conexão recusada ou
/// resposta 503 voltam como `Ok(false)`/erro para o chamador reprovar o container.
pub(crate) fn sondar_prontidao(endereco: &str) -> std::io::Result<bool> {
    let mut conexao = TcpStream::connect(endereco)?;
    conexao.write_all(b"GET /ready HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    let mut leitor = BufReader::new(conexao);
    let mut linha = String::new();
    leitor.read_line(&mut linha)?;
    Ok(status_ok(&linha))
}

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

/// Prontidão compartilhada entre o bootstrap e o listener das sondas.
///
/// O `/ready` só responde 200 depois que todas as partes esperadas (por exemplo, os
/// listeners habilitados de login, jogo e métricas) chamarem [`Prontidao::marcar`].
#[derive(Debug)]
pub struct Prontidao {
    esperados: usize,
    prontos: AtomicUsize,
}

impl Prontidao {
    /// Cria o estado esperando `esperados` marcos; zero já está pronto.
    #[must_use]
    pub fn nova(esperados: usize) -> Self {
        Self {
            esperados,
            prontos: AtomicUsize::new(0),
        }
    }

    /// Marca uma parte obrigatória como pronta.
    pub fn marcar(&self) {
        self.prontos.fetch_add(1, Ordering::AcqRel);
    }

    /// Verdadeiro quando todas as partes esperadas marcaram.
    #[must_use]
    pub fn esta_pronta(&self) -> bool {
        self.prontos.load(Ordering::Acquire) >= self.esperados
    }
}

/// Interpreta a linha de requisição e devolve a resposta da sonda.
///
/// `/health` responde sempre 200 (processo vivo); `/ready` responde 200 só quando
/// `pronto`; `/serv00.htm` devolve o corpo de status do canal (contagens por canal);
/// qualquer outro caminho é 404 e qualquer método diferente de `GET` é 405.
pub fn avaliar(requisicao: &str, pronto: bool, contagens: &[usize]) -> Resposta {
    avaliar_interna(requisicao, pronto, contagens, &MetricasNulas)
}

/// Mesmo contrato de [`avaliar`], publicando `/serv00.htm` pelo caso de uso com métricas.
pub fn avaliar_com_metricas(
    requisicao: &str,
    pronto: bool,
    contagens: &[usize],
    metricas: &dyn Metricas,
) -> Resposta {
    avaliar_interna(requisicao, pronto, contagens, metricas)
}

#[derive(Debug, Default)]
pub(super) struct MetricasNulas;

impl Metricas for MetricasNulas {
    fn registrar_status_servido(&self) {}

    fn registrar_health_verificado(&self, _saudavel: bool) {}
}

pub(super) fn avaliar_interna(
    requisicao: &str,
    pronto: bool,
    contagens: &[usize],
    metricas: &dyn Metricas,
) -> Resposta {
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
        "/health" => {
            metricas.registrar_health_verificado(true);
            Resposta {
                status: 200,
                corpo: String::from("{\"ok\":true}"),
            }
        }
        "/serv00.htm" => Resposta {
            status: 200,
            corpo: PublicarStatus::nova(metricas).executar(contagens),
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

/// Endereço que a própria sonda deve procurar quando o bind é de qualquer interface.
///
/// O container escuta em `0.0.0.0:7101`, mas o `HEALTHCHECK --health` precisa conectar
/// em um endereço de destino válido; `0.0.0.0` não é destino.
pub fn alvo_sonda(endereco: &str) -> String {
    match endereco.rsplit_once(':') {
        Some(("0.0.0.0", porta)) | Some(("[::]", porta)) => format!("127.0.0.1:{porta}"),
        _ => endereco.to_string(),
    }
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
    fn prontidao_exige_todas_as_partes() {
        let prontidao = Prontidao::nova(2);
        assert!(!prontidao.esta_pronta());
        prontidao.marcar();
        assert!(!prontidao.esta_pronta());
        prontidao.marcar();
        assert!(prontidao.esta_pronta());
    }

    #[test]
    fn prontidao_sem_partes_esperadas_ja_esta_pronta() {
        assert!(Prontidao::nova(0).esta_pronta());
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

    #[test]
    fn sonda_ready_consulta_ready_e_reprova_503() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("porta livre");
        let endereco = listener.local_addr().expect("endereço").to_string();
        let servidor = std::thread::spawn(move || {
            let (mut conexao, _) = listener.accept().expect("conexão");
            let mut pedido = String::new();
            {
                let mut leitor = BufReader::new(&conexao);
                leitor.read_line(&mut pedido).expect("pedido");
            }
            assert!(pedido.starts_with("GET /ready"), "pedido: {pedido}");
            conexao
                .write_all(b"HTTP/1.1 503 Service Unavailable\r\n\r\n")
                .expect("resposta");
        });
        assert!(!sondar_prontidao(&endereco).expect("conexão aceita"));
        servidor.join().expect("thread da sonda");
    }
}
