//! Cliente HTTP da lista de canais do portal (`GET /api/canais`).
//!
//! Regras:
//! - `https://` sempre; `http://` só em loopback para a URL configurada;
//! - quando o loopback não responde (Windows sem encaminhamento do WSL), o adaptador pergunta
//!   o IPv4 do `eth0` ao `wsl.exe` e tenta a mesma URL nesse IP; a URL final volta para o caso
//!   de uso reescrever os hosts de loopback do banco para o endereço alcançável;
//! - tempo limite curto (5 s por tentativa), porque o sync acontece na abertura e no Jogar;
//! - teto de corpo de 256 KiB: a lista tem dezenas de linhas, não um arquivo arbitrário;
//! - qualquer falha vira `io::Error` e o caso de uso mantém os arquivos atuais intactos.

use std::io::{self, Read};
use std::net::Ipv4Addr;
use std::process::Command;
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::Url;

use super::fonte::url_permitida;
use crate::porta::canais::{FonteCanais, RespostaCanais};

/// Tempo limite de uma consulta à lista de canais.
pub const TEMPO_LIMITE_CANAIS: Duration = Duration::from_secs(5);

/// Teto do corpo JSON aceito.
pub const TETO_CORPO: u64 = 256 * 1024;

/// Fonte HTTP da lista de canais.
pub struct CanalHttp {
    cliente: Client,
}

impl CanalHttp {
    /// Cliente com o tempo limite padrão da consulta de canais.
    pub fn novo() -> io::Result<Self> {
        let cliente = Client::builder()
            .timeout(TEMPO_LIMITE_CANAIS)
            .build()
            .map_err(|erro| io::Error::other(format!("cliente HTTP de canais: {erro}")))?;
        Ok(Self { cliente })
    }

    fn baixar(&self, url: &Url) -> io::Result<String> {
        let resposta = self
            .cliente
            .get(url.as_str())
            .send()
            .map_err(|erro| io::Error::other(format!("{url}: {erro}")))?;
        let codigo = resposta.status();
        if !codigo.is_success() {
            return Err(io::Error::other(format!("{url}: HTTP {codigo}")));
        }
        let mut corpo = String::new();
        resposta
            .take(TETO_CORPO + 1)
            .read_to_string(&mut corpo)
            .map_err(|erro| io::Error::other(format!("{url}: {erro}")))?;
        if corpo.len() as u64 > TETO_CORPO {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{url}: corpo acima de {TETO_CORPO} bytes"),
            ));
        }
        Ok(corpo)
    }
}

/// IPv4 do `eth0` do WSL, quando o `wsl.exe` existe e responde.
fn ipv4_do_wsl() -> Option<Ipv4Addr> {
    let mut comando = Command::new("wsl.exe");
    comando.args([
        "-e",
        "bash",
        "-lc",
        "ip -4 -o addr show eth0 | awk '{print $4}' | cut -d/ -f1",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        comando.creation_flags(0x0800_0000);
    }
    let saida = comando.output().ok()?;
    if !saida.status.success() {
        return None;
    }
    let texto = String::from_utf8(saida.stdout).ok()?;
    texto.lines().find_map(|linha| linha.trim().parse().ok())
}

fn url_com_host(url: &Url, host: &str) -> Option<Url> {
    let mut alternativa = url.clone();
    alternativa.set_host(Some(host)).ok()?;
    Some(alternativa)
}

fn host_loopback(url: &Url) -> bool {
    matches!(
        url.host_str(),
        Some("127.0.0.1") | Some("localhost") | Some("[::1]") | Some("::1")
    )
}

impl FonteCanais for CanalHttp {
    fn obter(&self, url: &str) -> io::Result<RespostaCanais> {
        if !url_permitida(url) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("url de canais recusada (esperado https ou loopback): {url}"),
            ));
        }
        let principal = Url::parse(url).map_err(|erro| {
            io::Error::new(io::ErrorKind::InvalidInput, format!("{url}: {erro}"))
        })?;
        match self.baixar(&principal) {
            Ok(corpo) => Ok(RespostaCanais {
                corpo,
                url_final: principal.to_string(),
            }),
            Err(erro) => {
                if principal.scheme() != "http" || !host_loopback(&principal) {
                    return Err(erro);
                }
                let Some(ip) = ipv4_do_wsl() else {
                    return Err(erro);
                };
                let Some(alternativa) = url_com_host(&principal, &ip.to_string()) else {
                    return Err(erro);
                };
                let corpo = self.baixar(&alternativa)?;
                Ok(RespostaCanais {
                    corpo,
                    url_final: alternativa.to_string(),
                })
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn troca_apenas_o_host_preservando_porta_e_caminho() {
        let base = Url::parse("http://127.0.0.1:3000/api/canais").expect("url");
        let alternativa = url_com_host(&base, "172.25.163.142").expect("alternativa");
        assert_eq!(
            alternativa.as_str(),
            "http://172.25.163.142:3000/api/canais"
        );
        assert!(host_loopback(&base));
        assert!(!host_loopback(&alternativa));
    }
}
