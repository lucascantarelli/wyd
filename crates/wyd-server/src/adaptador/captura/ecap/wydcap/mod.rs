//! Formato binário `capture.wydcap` versão 1 (`endpoint-de-captura.md` §4.2).
//!
//! Layout: magic `WYDCAP01`, `u16` versão = 1, `u16` tamanho do cabeçalho JSON, o cabeçalho e
//! registros sequenciais (`u8` direção, `u8` tipo, `u16` flags, `u64` seq, `u64` ts_ns, `u64`
//! offset do sentido, `u32` tamanho, payload, `u32` CRC32 do registro sem o CRC).

mod formato;
mod gravador;
mod leitura;
#[cfg(test)]
mod testes;

use std::path::{Path, PathBuf};

pub use formato::Cabecalho;
pub use gravador::Gravador;
pub use leitura::{ler_fluxo, verificar, Fluxo, Resumo};

/// Magic dos oito primeiros bytes.
pub const MAGIC: [u8; 8] = *b"WYDCAP01";
/// Versão do formato.
pub const VERSAO: u16 = 1;
/// Direção `META` (sem bytes de jogo).
pub const DIR_META: u8 = 0;
/// Direção cliente → servidor.
pub const DIR_C2S: u8 = 1;
/// Direção servidor → cliente.
pub const DIR_S2C: u8 = 2;
/// Registro de dados.
pub const TIPO_DATA: u8 = 1;
/// Registro de marca.
pub const TIPO_MARK: u8 = 2;
/// Registro final.
pub const TIPO_END: u8 = 3;

/// Erro de escrita/leitura do arquivo.
#[derive(Debug)]
pub enum ErroCap {
    /// Falha de I/O.
    Io(std::io::Error),
    /// Magic diferente de `WYDCAP01`.
    Magic,
    /// Versão não suportada.
    Versao(u16),
    /// CRC de um registro não confere.
    Crc {
        /// Sequência do registro com CRC inválido.
        seq: u64,
    },
    /// Já existe captura no caminho: a spec não permite sobrescrever.
    JaExiste,
    /// `seq` ou offset com buraco.
    Seq {
        /// Valor esperado.
        esperado: u64,
        /// Valor lido.
        obtido: u64,
    },
    /// Arquivo termina sem `END`.
    SemFim,
    /// Registro truncado.
    Truncado,
}

impl std::fmt::Display for ErroCap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io: {e}"),
            Self::Magic => write!(f, "magic inválido"),
            Self::Versao(v) => write!(f, "versão {v} não suportada"),
            Self::Crc { seq } => write!(f, "CRC não confere no seq {seq}"),
            Self::Seq { esperado, obtido } => write!(f, "seq {obtido}, esperado {esperado}"),
            Self::JaExiste => write!(f, "já existe captura no caminho; não sobrescrevo"),
            Self::SemFim => write!(f, "arquivo sem END"),
            Self::Truncado => write!(f, "registro truncado"),
        }
    }
}

impl std::error::Error for ErroCap {}

impl From<std::io::Error> for ErroCap {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Caminho do bruto dentro da pasta da sessão.
pub(super) fn caminho_bruto(raiz: &Path, sessao: &str) -> PathBuf {
    raiz.join(sessao).join("capture.wydcap")
}
