//! Login CPSock do binário real — etapa 0 do `EPROD` (issue `#368`).
//!
//! O adaptador fala o handshake medido do cliente 7662: `INITCODE` (4 B), `HEADER` (12 B),
//! corpo ofuscado, checksum estrito e `_MSG_AccountLogin` (`0x020D`). A decisão de aceitar ou
//! recusar fica em `dominio::login` + `aplicacao::autenticar_conta`; aqui ficam só leitura de
//! frame, escrita das respostas medidas e o listener TCP.
//!
//! Recusa (conta inexistente e senha errada) é o mesmo `_MSG_AlreadyPlaying` `0x011C`
//! header-only; aceite é `_MSG_CNFAccountLogin` `0x010A` de 2008 B. A conexão continua aberta
//! após a recusa por [`JANELA_DE_ERRO`] para o cliente desenhar o erro (BUG-01).

mod leitura;
mod resposta;
mod resposta_selecao;
mod selecao;
mod servidor;
#[cfg(test)]
mod testes;
#[cfg(test)]
mod testes_movimento;
#[cfg(test)]
mod testes_resposta;
#[cfg(test)]
mod testes_selecao;
#[cfg(test)]
mod testes_sessao;

use std::time::Duration;

pub use servidor::{atender, servir, servir_listener};

/// Prazo do handshake: conexão muda não segura thread.
pub const PRAZO_HANDSHAKE: Duration = Duration::from_secs(10);
/// Janela em que a conexão fica aberta depois da recusa (o cliente desenha o erro nela).
pub const JANELA_DE_ERRO: Duration = Duration::from_secs(30);
/// Ociosidade da sessão já autenticada antes de o servidor soltar a conexão.
pub const OCIOSIDADE_SESSAO: Duration = Duration::from_secs(120);

/// Falha do listener ou de uma conexão.
#[derive(Debug)]
pub enum Erro {
    /// I/O com o cliente (saída, reset, timeout).
    Io(std::io::Error),
    /// Enquadramento, ofuscação ou checksum inválidos.
    Frame(String),
    /// Primeiros 4 bytes diferentes de `INITCODE`.
    InitCode(u32),
    /// Versão de cliente fora do gate.
    Versao {
        /// Versão que o cliente declarou no `_MSG_AccountLogin`.
        recebida: i32,
        /// Versão do gate (`PROTOCOL_VERSION`).
        esperada: u16,
    },
    /// Opcode que o login não atende.
    Opcode(u16),
    /// Persistência de sessão recusou ou falhou ao abrir/liberar a sessão.
    Persistencia(String),
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(erro) => write!(f, "io: {erro}"),
            Self::Frame(motivo) => write!(f, "frame inválido: {motivo}"),
            Self::InitCode(recebido) => write!(f, "INITCODE divergente: {recebido:#010x}"),
            Self::Versao { recebida, esperada } => {
                write!(f, "versão {recebida} fora do gate (esperado {esperada})")
            }
            Self::Opcode(opcode) => write!(f, "opcode sem handler no login: {opcode:#06x}"),
            Self::Persistencia(motivo) => write!(f, "persistência de sessão: {motivo}"),
        }
    }
}

impl std::error::Error for Erro {}

impl From<std::io::Error> for Erro {
    fn from(erro: std::io::Error) -> Self {
        Self::Io(erro)
    }
}
