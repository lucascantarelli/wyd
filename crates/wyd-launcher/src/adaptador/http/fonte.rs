//! Download dos arquivos do patch (`RF-LCH-003`, `ADR-LCH-0001` §4).
//!
//! A porta [`Fonte`] diz de onde vêm os bytes; este é o lado que o jogador usa:
//! baixa a `url` declarada em cada arquivo do manifesto por HTTPS, com tempo limite, lendo o
//! corpo em blocos para o progresso ser visível. A conferência de tamanho e `sha256` continua
//! sendo de [`crate::aplicacao::aplicar_atualizacao`] — aqui só se entrega bytes; patch
//! corrompido é recusado lá, antes de qualquer escrita na pasta do cliente.
//!
//! Regras declaradas:
//! - só `https://` é aceito; `http://` vale apenas para loopback (`127.0.0.1`, `localhost`,
//!   `[::1]`), que existe para teste e espelho local. O manifesto publicado passa por
//!   [`crate::manifest::Manifest::validate`], que já exige `https`;
//! - tempo limite padrão de 30 s cobre conexão, cabeçalho e corpo;
//! - a leitura para no tamanho declarado no manifesto: um byte a mais é erro da fonte, sem
//!   acumular o resto do corpo;
//! - resposta fora de `2xx` e arquivo sem `url` são erro da fonte, com o caminho no texto.

use std::io::{self, Read};
use std::time::Duration;

use reqwest::blocking::Client;

use crate::modelo::manifesto::FileEntry;
use crate::porta::fonte_http::Fonte;

/// Tempo limite padrão de uma requisição inteira.
pub const TEMPO_LIMITE: Duration = Duration::from_secs(30);

/// Bloco de leitura do corpo, para o progresso aparecer em arquivo grande.
const BLOCO: usize = 64 * 1024;

/// Teto da reserva inicial: tamanho declarado num manifesto não é confiável para alocar.
const RESERVA_MAXIMA: u64 = 8 * 1024 * 1024;

/// Progresso de download de um arquivo do patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progresso {
    /// Índice do arquivo no manifesto, começando em 1.
    pub indice: usize,
    /// Quantos arquivos o manifesto declara.
    pub total: usize,
    /// Caminho relativo declarado no manifesto.
    pub path: String,
    /// Bytes recebidos até agora.
    pub recebidos: u64,
    /// Bytes que o manifesto declara para o arquivo.
    pub bytes: u64,
}

/// Falha ao montar o cliente HTTP — não é falha de download.
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    /// A inicialização do cliente (TLS, tempo limite) falhou.
    #[error("cliente HTTP: {0}")]
    Cliente(#[source] reqwest::Error),
}

/// Fonte que baixa cada arquivo da `url` gravada no manifesto.
pub struct FonteHttp {
    cliente: Client,
    total: usize,
    indice: usize,
    progresso: Option<Box<dyn FnMut(Progresso)>>,
}

impl FonteHttp {
    /// Cliente com o tempo limite padrão, para um manifesto com `total` arquivos.
    pub fn new(total: usize) -> Result<Self, HttpError> {
        Self::com_tempo_limite(total, TEMPO_LIMITE)
    }

    /// Cliente com tempo limite próprio — o teste de timeout não espera 30 s.
    pub fn com_tempo_limite(total: usize, tempo: Duration) -> Result<Self, HttpError> {
        let cliente = Client::builder()
            .timeout(tempo)
            .build()
            .map_err(HttpError::Cliente)?;
        Ok(Self {
            cliente,
            total,
            indice: 0,
            progresso: None,
        })
    }

    /// Registra quem observa o progresso. Chamado uma vez por arquivo e a cada bloco lido.
    pub fn com_progresso(mut self, observador: impl FnMut(Progresso) + 'static) -> Self {
        self.progresso = Some(Box::new(observador));
        self
    }

    fn avisar(&mut self, arquivo: &FileEntry, recebidos: u64) {
        if let Some(observador) = self.progresso.as_mut() {
            observador(Progresso {
                indice: self.indice,
                total: self.total,
                path: arquivo.path.clone(),
                recebidos,
                bytes: arquivo.size,
            });
        }
    }
}

impl Fonte for FonteHttp {
    fn ler(&mut self, arquivo: &FileEntry) -> io::Result<Vec<u8>> {
        let url = arquivo.url.as_deref().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("manifesto sem url para {}", arquivo.path),
            )
        })?;
        if !url_permitida(url) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("url recusada (esperado https): {url}"),
            ));
        }

        self.indice += 1;
        let resposta = self.cliente.get(url).send().map_err(erro_io)?;
        let codigo = resposta.status();
        if !codigo.is_success() {
            return Err(io::Error::other(format!("{url}: HTTP {codigo}")));
        }

        self.avisar(arquivo, 0);
        let mut bytes = Vec::with_capacity(arquivo.size.min(RESERVA_MAXIMA) as usize);
        let mut bloco = [0_u8; BLOCO];
        // Lê no máximo um byte além do declarado: o bastante para detectar excesso sem
        // acumular um corpo arbitrário de um servidor fora do contrato.
        let mut corpo = resposta.take(arquivo.size.saturating_add(1));
        loop {
            // O `Read` do reqwest já devolve `TimedOut` quando o corpo estoura o tempo limite.
            let lidos = corpo.read(&mut bloco)?;
            if lidos == 0 {
                break;
            }
            let total = bytes.len() as u64 + lidos as u64;
            if total > arquivo.size {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "corpo maior que os {} bytes declarados para {}",
                        arquivo.size, arquivo.path
                    ),
                ));
            }
            bytes.extend_from_slice(&bloco[..lidos]);
            self.avisar(arquivo, bytes.len() as u64);
        }
        Ok(bytes)
    }
}

/// `https` sempre; `http` só para loopback, onde o teste e o espelho local vivem.
pub(super) fn url_permitida(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    match parsed.scheme() {
        "https" => true,
        "http" => matches!(
            parsed.host_str(),
            Some("127.0.0.1") | Some("localhost") | Some("[::1]") | Some("::1")
        ),
        _ => false,
    }
}

/// Erro de rede vira erro de I/O, preservando `TimedOut` para a mensagem da janela.
fn erro_io(erro: reqwest::Error) -> io::Error {
    if erro.is_timeout() {
        io::Error::new(io::ErrorKind::TimedOut, erro.to_string())
    } else {
        io::Error::other(erro.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aceita_https_e_loopback() {
        assert!(url_permitida("https://exemplo.invalid/a.bin"));
        assert!(url_permitida("http://127.0.0.1:8080/a.bin"));
        assert!(url_permitida("http://localhost/a.bin"));
        assert!(url_permitida("http://[::1]:8080/a.bin"));
    }

    #[test]
    fn recusa_http_fora_de_loopback_e_esquema_desconhecido() {
        assert!(!url_permitida("http://exemplo.invalid/a.bin"));
        assert!(!url_permitida("http://127.0.0.1.exemplo.invalid/a.bin"));
        assert!(!url_permitida("file:///etc/passwd"));
        assert!(!url_permitida("nao-e-url"));
    }
}
