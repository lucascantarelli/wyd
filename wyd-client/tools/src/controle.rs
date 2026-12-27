//! Cliente TCP do canal de controle do ECAP (`mark`, `status`, `stop`, `abort`).
//!
//! O protocolo é uma linha de comando e uma linha de resposta. Cada comando tem
//! prazo de conexão, de escrita, de leitura por bloco e total; a resposta é lida
//! em blocos com teto de bytes, sem `read_line` sem limite. Falhas viram
//! [`ErroControle`] tipificado para a CLI formatar com o endereço do canal.

use std::fmt;
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

/// Prazo de conexão padrão com o canal de controle local.
pub const PRAZO_CONEXAO_PADRAO: Duration = Duration::from_millis(500);
/// Prazo de escrita padrão do comando.
pub const PRAZO_ESCRITA_PADRAO: Duration = Duration::from_millis(500);
/// Prazo padrão de cada bloco da resposta; cobre o ack de `stop`/`abort` (10 s no ECAP).
pub const PRAZO_LEITURA_PADRAO: Duration = Duration::from_secs(15);
/// Prazo total padrão do comando, de ponta a ponta.
pub const PRAZO_TOTAL_PADRAO: Duration = Duration::from_secs(16);
/// Teto padrão da resposta do canal de controle, em bytes.
pub const LIMITE_RESPOSTA_PADRAO: usize = 64 * 1024;

/// Erro tipificado do cliente TCP do canal de controle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroControle {
    /// Endereço do canal inválido ou sem endereço resolvido.
    Endereco(String),
    /// Falha de conexão que não é prazo.
    Conexao(String),
    /// Prazo de conexão esgotado.
    PrazoConexao,
    /// Falha de escrita do comando.
    Escrita(String),
    /// Prazo de escrita esgotado.
    PrazoEscrita,
    /// Falha de leitura que não é prazo.
    Leitura(String),
    /// Nenhum bloco da resposta chegou dentro do prazo de leitura.
    PrazoLeitura,
    /// O prazo total do comando esgotou.
    PrazoTotal,
    /// Resposta acima do teto configurado.
    RespostaGrande {
        /// Teto em bytes.
        limite: usize,
    },
    /// Resposta com bytes que não formam UTF-8 válido.
    RespostaInvalida,
}

impl fmt::Display for ErroControle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Endereco(erro) => write!(f, "endereço do canal de controle: {erro}"),
            Self::Conexao(erro) => write!(f, "conexão: {erro}"),
            Self::PrazoConexao => f.write_str("prazo de conexão esgotado"),
            Self::Escrita(erro) => write!(f, "escrita: {erro}"),
            Self::PrazoEscrita => f.write_str("prazo de escrita esgotado"),
            Self::Leitura(erro) => write!(f, "leitura: {erro}"),
            Self::PrazoLeitura => f.write_str("prazo de leitura esgotado"),
            Self::PrazoTotal => f.write_str("prazo total esgotado"),
            Self::RespostaGrande { limite } => {
                write!(f, "resposta excede o limite de {limite} bytes")
            }
            Self::RespostaInvalida => f.write_str("resposta não é UTF-8 válido"),
        }
    }
}

impl std::error::Error for ErroControle {}

/// Prazos e teto de resposta do cliente TCP do canal de controle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfiguracaoControle {
    /// Prazo máximo para estabelecer a conexão TCP.
    pub prazo_conexao: Duration,
    /// Prazo máximo para escrever o comando.
    pub prazo_escrita: Duration,
    /// Prazo máximo para receber cada bloco da resposta.
    pub prazo_leitura: Duration,
    /// Teto do prazo total do comando.
    pub prazo_total: Duration,
    /// Teto da resposta em bytes.
    pub limite_resposta: usize,
}

impl Default for ConfiguracaoControle {
    fn default() -> Self {
        Self {
            prazo_conexao: PRAZO_CONEXAO_PADRAO,
            prazo_escrita: PRAZO_ESCRITA_PADRAO,
            prazo_leitura: PRAZO_LEITURA_PADRAO,
            prazo_total: PRAZO_TOTAL_PADRAO,
            limite_resposta: LIMITE_RESPOSTA_PADRAO,
        }
    }
}

impl ConfiguracaoControle {
    /// Configuração padrão do cliente de controle.
    #[must_use]
    pub fn padrao() -> Self {
        Self::default()
    }
}

/// Envia `comando` como uma linha e devolve a primeira linha da resposta.
///
/// Resposta vazia quando o servidor fecha a conexão sem ack é válida aqui: quem
/// precisa de dado (`status`) reprova por conta própria.
pub fn responder(
    endereco: &str,
    comando: &str,
    config: ConfiguracaoControle,
) -> Result<String, ErroControle> {
    let inicio = Instant::now();
    if config.prazo_total.is_zero() {
        return Err(ErroControle::PrazoTotal);
    }
    let mut stream = conectar(endereco, &config, inicio)?;
    escrever(&mut stream, comando, &config, inicio)?;
    ler_resposta(&mut stream, &config, inicio)
}

fn conectar(
    endereco: &str,
    config: &ConfiguracaoControle,
    inicio: Instant,
) -> Result<TcpStream, ErroControle> {
    let restante = tempo_restante(inicio, config.prazo_total)?;
    if config.prazo_conexao.min(restante).is_zero() {
        return Err(ErroControle::PrazoConexao);
    }
    let enderecos: Vec<SocketAddr> = endereco
        .to_socket_addrs()
        .map_err(|erro| ErroControle::Endereco(erro.to_string()))?
        .collect();
    if enderecos.is_empty() {
        return Err(ErroControle::Endereco(
            "nenhum endereço resolvido".to_string(),
        ));
    }
    let mut estourou = false;
    let mut ultimo = None;
    for addr in enderecos {
        let restante = tempo_restante(inicio, config.prazo_total)?;
        let passo = config.prazo_conexao.min(restante);
        if passo.is_zero() {
            return Err(ErroControle::PrazoConexao);
        }
        match TcpStream::connect_timeout(&addr, passo) {
            Ok(stream) => return Ok(stream),
            Err(erro) if estourou_prazo(&erro) => estourou = true,
            Err(erro) => ultimo = Some(erro),
        }
    }
    if estourou {
        Err(ErroControle::PrazoConexao)
    } else {
        Err(ErroControle::Conexao(ultimo.map_or_else(
            || "sem endereço".to_string(),
            |erro| erro.to_string(),
        )))
    }
}

fn escrever(
    stream: &mut TcpStream,
    comando: &str,
    config: &ConfiguracaoControle,
    inicio: Instant,
) -> Result<(), ErroControle> {
    let restante = tempo_restante(inicio, config.prazo_total)?;
    let passo = config.prazo_escrita.min(restante);
    if passo.is_zero() {
        return Err(ErroControle::PrazoEscrita);
    }
    let usou_total = passo == restante;
    stream
        .set_write_timeout(Some(passo))
        .map_err(|erro| ErroControle::Escrita(erro.to_string()))?;
    let mut dados = Vec::with_capacity(comando.len() + 1);
    dados.extend_from_slice(comando.as_bytes());
    dados.push(b'\n');
    if let Err(erro) = stream.write_all(&dados).and_then(|()| stream.flush()) {
        return Err(mapear_io(
            erro,
            config.prazo_total,
            inicio,
            usou_total,
            ErroControle::PrazoEscrita,
            ErroControle::Escrita,
        ));
    }
    Ok(())
}

fn ler_resposta(
    stream: &mut TcpStream,
    config: &ConfiguracaoControle,
    inicio: Instant,
) -> Result<String, ErroControle> {
    let mut resposta = Vec::new();
    let mut bloco = [0u8; 1024];
    loop {
        let restante = tempo_restante(inicio, config.prazo_total)?;
        let passo = config.prazo_leitura.min(restante);
        if passo.is_zero() {
            return Err(ErroControle::PrazoLeitura);
        }
        let usou_total = passo == restante;
        stream
            .set_read_timeout(Some(passo))
            .map_err(|erro| ErroControle::Leitura(erro.to_string()))?;
        match stream.read(&mut bloco) {
            Ok(0) => break,
            Ok(lidos) => {
                let fim = bloco[..lidos].iter().position(|byte| *byte == b'\n');
                let bytes = &bloco[..fim.unwrap_or(lidos)];
                resposta.extend_from_slice(bytes);
                if resposta.len() > config.limite_resposta {
                    return Err(ErroControle::RespostaGrande {
                        limite: config.limite_resposta,
                    });
                }
                if fim.is_some() {
                    break;
                }
            }
            Err(erro) if erro.kind() == ErrorKind::Interrupted => continue,
            Err(erro) => {
                return Err(mapear_io(
                    erro,
                    config.prazo_total,
                    inicio,
                    usou_total,
                    ErroControle::PrazoLeitura,
                    ErroControle::Leitura,
                ));
            }
        }
    }
    let texto = String::from_utf8(resposta).map_err(|_| ErroControle::RespostaInvalida)?;
    let linha = texto.split('\n').next().unwrap_or("").trim_end();
    Ok(linha.to_string())
}

fn tempo_restante(inicio: Instant, total: Duration) -> Result<Duration, ErroControle> {
    match total.checked_sub(inicio.elapsed()) {
        Some(restante) if !restante.is_zero() => Ok(restante),
        _ => Err(ErroControle::PrazoTotal),
    }
}

fn mapear_io(
    erro: std::io::Error,
    total: Duration,
    inicio: Instant,
    usou_total: bool,
    prazo: ErroControle,
    falha: impl FnOnce(String) -> ErroControle,
) -> ErroControle {
    if estourou_prazo(&erro) {
        if usou_total || inicio.elapsed() >= total {
            ErroControle::PrazoTotal
        } else {
            prazo
        }
    } else {
        falha(erro.to_string())
    }
}

fn estourou_prazo(erro: &std::io::Error) -> bool {
    matches!(erro.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock)
}

#[cfg(test)]
mod testes;
