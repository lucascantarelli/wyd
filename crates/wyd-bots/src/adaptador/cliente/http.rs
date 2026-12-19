//! Cliente HTTP/1.1 cru de processo (`B3`).
//!
//! Implementa [`PortaDeCliente`] para o que o `wyd-server` publica hoje
//! (`/health`, `/ready`). O cliente CPSock da `B4` entra como outro adaptador da
//! mesma porta, sem mudar os casos de uso.
//!
//! Toda requisição tem prazo de conexão, prazo de recebimento por bloco e prazo
//! total. O corpo é consumido em streaming e contado contra
//! [`ConfiguracaoHttp::limite_corpo`], sem acumular a resposta inteira em memória.

use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use crate::porta::ambiente::Alvo;
use crate::porta::cliente_jogo::{ErroHttp, PortaDeCliente};

/// Prazo de conexão padrão.
pub const PRAZO_CONEXAO_PADRAO: Duration = Duration::from_millis(500);
/// Prazo de recebimento de cada bloco, padrão.
pub const PRAZO_RECEBIMENTO_PADRAO: Duration = Duration::from_millis(500);
/// Prazo total padrão da requisição.
pub const PRAZO_TOTAL_PADRAO: Duration = Duration::from_secs(1);
/// Teto padrão do corpo da resposta.
pub const LIMITE_CORPO_PADRAO: usize = 64 * 1024;
/// Teto do cabeçalho da resposta.
pub const LIMITE_CABECALHO_RESPOSTA: usize = 16 * 1024;

/// Configuração de prazos e limite de corpo do cliente HTTP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfiguracaoHttp {
    /// Prazo máximo para estabelecer a conexão TCP.
    pub prazo_conexao: Duration,
    /// Prazo máximo para receber cada bloco da resposta.
    pub prazo_recebimento: Duration,
    /// Teto do prazo total da requisição; o prazo do cenário nunca o aumenta.
    pub prazo_total: Duration,
    /// Teto do corpo da resposta em bytes.
    pub limite_corpo: usize,
}

impl Default for ConfiguracaoHttp {
    fn default() -> Self {
        Self {
            prazo_conexao: PRAZO_CONEXAO_PADRAO,
            prazo_recebimento: PRAZO_RECEBIMENTO_PADRAO,
            prazo_total: PRAZO_TOTAL_PADRAO,
            limite_corpo: LIMITE_CORPO_PADRAO,
        }
    }
}

impl ConfiguracaoHttp {
    /// Configuração padrão: 500 ms de conexão e recebimento, 1 s total e 64 KiB
    /// de corpo.
    #[must_use]
    pub fn padrao() -> Self {
        Self::default()
    }
}

/// Cliente HTTP associado a um alvo já validado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClienteHttp {
    alvo: Alvo,
    configuracao: ConfiguracaoHttp,
}

impl ClienteHttp {
    /// Cria o cliente para o alvo informado com a configuração padrão.
    #[must_use]
    pub fn novo(alvo: Alvo) -> Self {
        Self::com_configuracao(alvo, ConfiguracaoHttp::padrao())
    }

    /// Cria o cliente para o alvo com prazos e limite explícitos.
    #[must_use]
    pub fn com_configuracao(alvo: Alvo, configuracao: ConfiguracaoHttp) -> Self {
        Self { alvo, configuracao }
    }
}

impl PortaDeCliente for ClienteHttp {
    fn status(&self, rota: &str, timeout: Duration) -> Result<u16, ErroHttp> {
        let host = self.alvo.endereco.to_string();
        requisitar_status(self.alvo, rota, &host, self.configuracao, timeout)
    }
}

fn requisitar_status(
    alvo: Alvo,
    rota: &str,
    host: &str,
    config: ConfiguracaoHttp,
    timeout: Duration,
) -> Result<u16, ErroHttp> {
    let total = timeout.min(config.prazo_total);
    if total.is_zero() {
        return Err(ErroHttp::PrazoTotal);
    }
    let inicio = Instant::now();
    let total_manda_na_conexao = config.prazo_conexao >= total;
    let prazo_conexao = config.prazo_conexao.min(total);
    if prazo_conexao.is_zero() {
        return Err(ErroHttp::PrazoConexao);
    }
    let mut stream = TcpStream::connect_timeout(&alvo.endereco, prazo_conexao).map_err(|erro| {
        if !estourou_prazo(&erro) {
            ErroHttp::Conexao(erro.to_string())
        } else if total_manda_na_conexao || inicio.elapsed() >= total {
            ErroHttp::PrazoTotal
        } else {
            ErroHttp::PrazoConexao
        }
    })?;
    let restante = total.checked_sub(inicio.elapsed()).unwrap_or_default();
    if restante.is_zero() {
        return Err(ErroHttp::PrazoTotal);
    }
    stream
        .set_write_timeout(Some(restante))
        .map_err(|erro| ErroHttp::Escrita(erro.to_string()))?;
    let requisicao = format!("GET {rota} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    if let Err(erro) = stream.write_all(requisicao.as_bytes()) {
        return Err(if estourou_prazo(&erro) {
            ErroHttp::PrazoTotal
        } else {
            ErroHttp::Escrita(erro.to_string())
        });
    }
    let mut cabecalho = Vec::new();
    let mut buffer = [0u8; 4096];
    let (texto, corpo_inicial) = loop {
        let lidos = ler_bloco(
            &mut stream,
            &mut buffer,
            inicio,
            total,
            config.prazo_recebimento,
        )?;
        if lidos == 0 {
            if cabecalho.is_empty() {
                return Err(ErroHttp::RespostaVazia);
            }
            return Err(ErroHttp::Leitura("cabeçalho incompleto".to_string()));
        }
        cabecalho.extend_from_slice(&buffer[..lidos]);
        if let Some(posicao) = encontrar(&cabecalho, b"\r\n\r\n") {
            let fim = posicao + 4;
            if fim > LIMITE_CABECALHO_RESPOSTA {
                return Err(ErroHttp::CabecalhoGrande {
                    limite: LIMITE_CABECALHO_RESPOSTA,
                });
            }
            let corpo = cabecalho.len() - fim;
            cabecalho.truncate(fim);
            break (String::from_utf8_lossy(&cabecalho).into_owned(), corpo);
        }
        if cabecalho.len() > LIMITE_CABECALHO_RESPOSTA {
            return Err(ErroHttp::CabecalhoGrande {
                limite: LIMITE_CABECALHO_RESPOSTA,
            });
        }
    };
    let status = status(&texto)?;
    let tamanho_corpo = content_length(&texto);
    if tamanho_corpo.is_some_and(|tamanho| tamanho > config.limite_corpo) {
        return Err(ErroHttp::RespostaGrande {
            limite: config.limite_corpo,
        });
    }
    let lidos = consumir_corpo(config.limite_corpo, corpo_inicial, |bloco| {
        ler_bloco(&mut stream, bloco, inicio, total, config.prazo_recebimento)
    })?;
    if let Some(esperado) = tamanho_corpo {
        if lidos != esperado {
            return Err(ErroHttp::Leitura(format!(
                "corpo incompleto: {lidos} de {esperado} bytes"
            )));
        }
    }
    Ok(status)
}

fn ler_bloco(
    stream: &mut TcpStream,
    buffer: &mut [u8],
    inicio: Instant,
    total: Duration,
    recebimento: Duration,
) -> Result<usize, ErroHttp> {
    let restante = total.checked_sub(inicio.elapsed()).unwrap_or_default();
    if restante.is_zero() {
        return Err(ErroHttp::PrazoTotal);
    }
    let passo = recebimento.min(restante);
    if passo.is_zero() {
        return Err(ErroHttp::PrazoRecebimento);
    }
    let prazo_do_total = passo == restante;
    stream
        .set_read_timeout(Some(passo))
        .map_err(|erro| ErroHttp::Leitura(erro.to_string()))?;
    match stream.read(buffer) {
        Ok(lidos) => Ok(lidos),
        Err(erro) if estourou_prazo(&erro) => {
            if prazo_do_total || inicio.elapsed() >= total {
                Err(ErroHttp::PrazoTotal)
            } else {
                Err(ErroHttp::PrazoRecebimento)
            }
        }
        Err(erro) => Err(ErroHttp::Leitura(erro.to_string())),
    }
}

fn consumir_corpo<F>(limite: usize, ja_lidos: usize, mut ler_bloco: F) -> Result<usize, ErroHttp>
where
    F: FnMut(&mut [u8]) -> Result<usize, ErroHttp>,
{
    if ja_lidos > limite {
        return Err(ErroHttp::RespostaGrande { limite });
    }
    let mut lidos = ja_lidos;
    let mut buffer = [0u8; 4096];
    loop {
        let n = ler_bloco(&mut buffer)?;
        if n == 0 {
            return Ok(lidos);
        }
        lidos += n;
        if lidos > limite {
            return Err(ErroHttp::RespostaGrande { limite });
        }
    }
}

fn estourou_prazo(erro: &std::io::Error) -> bool {
    matches!(erro.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock)
}

fn encontrar(dados: &[u8], agulha: &[u8]) -> Option<usize> {
    dados
        .windows(agulha.len())
        .position(|janela| janela == agulha)
}

fn content_length(cabecalho: &str) -> Option<usize> {
    cabecalho
        .lines()
        .skip(1)
        .take_while(|linha| !linha.trim().is_empty())
        .find_map(|linha| {
            let (nome, valor) = linha.split_once(':')?;
            if nome.trim().eq_ignore_ascii_case("content-length") {
                valor.trim().parse().ok()
            } else {
                None
            }
        })
}

fn status(resposta: &str) -> Result<u16, ErroHttp> {
    let linha = resposta.lines().next().ok_or(ErroHttp::RespostaVazia)?;
    linha
        .split_whitespace()
        .nth(1)
        .ok_or(ErroHttp::StatusAusente)?
        .parse::<u16>()
        .map_err(|_| ErroHttp::StatusInvalido(linha.to_string()))
}

#[cfg(test)]
mod testes;
