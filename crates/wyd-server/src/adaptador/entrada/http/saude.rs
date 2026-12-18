//! `/health`, `/ready` e `/serv00.htm` do processo.
//!
//! A sonda de saúde é do `wyd-net` (`probe`), o mesmo dono que o `wyd-admin` usa (`ORG-03`);
//! o `pub use` mantém `sondar` e `status_ok` junto do adaptador HTTP.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use crate::aplicacao::publicar_status::PublicarStatus;
use crate::porta::metricas::Metricas;
use crate::porta::prontidao::SondaDeProntidao;

pub use wyd_net::probe::{sondar, sondar_caminho, status_ok};

/// Sonda `/ready` por TCP, usada pelo `HEALTHCHECK` do container.
///
/// Devolve `Ok(true)` somente quando a linha de status é 200; conexão recusada ou
/// resposta 503 voltam como `Ok(false)`/erro para o chamador reprovar o container.
pub(crate) fn sondar_prontidao(endereco: &str) -> std::io::Result<bool> {
    sondar_caminho(endereco, "/ready")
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
/// listeners habilitados de login, jogo e métricas) chamarem [`Prontidao::marcar`] e,
/// quando houver sonda dinâmica, o banco estiver alcançável e o tick do core estiver rodando
/// (`LSRV-03`).
pub struct Prontidao {
    esperados: usize,
    prontos: AtomicUsize,
    sonda: Option<Arc<dyn SondaDeProntidao>>,
}

impl Prontidao {
    /// Cria o estado esperando `esperados` marcos; zero já está pronto.
    #[must_use]
    pub fn nova(esperados: usize) -> Self {
        Self {
            esperados,
            prontos: AtomicUsize::new(0),
            sonda: None,
        }
    }

    /// Cria o estado com a verificação dinâmica de banco e tick do processo.
    #[must_use]
    pub fn com_sonda(esperados: usize, sonda: Arc<dyn SondaDeProntidao>) -> Self {
        Self {
            esperados,
            prontos: AtomicUsize::new(0),
            sonda: Some(sonda),
        }
    }

    /// Marca uma parte obrigatória como pronta.
    pub fn marcar(&self) {
        self.prontos.fetch_add(1, Ordering::AcqRel);
    }

    /// Verdadeiro quando todas as partes esperadas marcaram e a sonda dinâmica, se houver,
    /// confirma banco alcançável e tick rodando.
    #[must_use]
    pub fn esta_pronta(&self) -> bool {
        self.prontos.load(Ordering::Acquire) >= self.esperados
            && self
                .sonda
                .as_ref()
                .is_none_or(|sonda| sonda.tick_rodando() && sonda.banco_alcancavel())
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
mod testes;
