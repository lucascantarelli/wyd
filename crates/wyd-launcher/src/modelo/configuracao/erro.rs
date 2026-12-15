use std::fmt;
use std::io;
use std::path::PathBuf;

use super::modos::MODOS;
use super::{TAMANHO, TAMANHO_COM_TRAILER};

/// Recusas da configuração do jogo.
#[derive(Debug)]
pub enum ConfigError {
    /// Arquivo ilegível ou não gravável.
    Io(io::Error),
    /// Tamanho diferente de 30 (ou 32 com trailer legado).
    Tamanho(usize),
    /// Modo de vídeo fora de `1..=11`.
    ModoInvalido(u8),
    /// Valor fora da faixa que o cliente aceita.
    Valor {
        /// Nome do campo.
        campo: &'static str,
        /// Valor recusado.
        valor: i64,
    },
    /// Arquivo ausente na pasta do jogo.
    Ausente(PathBuf),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "erro de E/S na configuração do jogo: {e}"),
            Self::Tamanho(n) => write!(
                f,
                "Config.bin com {n} byte(s); o cliente exige {TAMANHO} (ou {TAMANHO_COM_TRAILER} com trailer)"
            ),
            Self::ModoInvalido(n) => {
                write!(f, "modo de vídeo {n} fora de 1..={}", MODOS.len())
            }
            Self::Valor { campo, valor } => {
                write!(f, "`{campo}` recusado: {valor} fora da faixa do cliente")
            }
            Self::Ausente(p) => write!(f, "Config.bin ausente em {}", p.display()),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}
