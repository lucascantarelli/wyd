use crate::dominio::integridade::{self, sha256_hex, IntegridadeError};
use crate::modelo::manifesto::FileEntry;

/// Uma divergência entre o manifesto e o arquivo medido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Divergence {
    /// O arquivo declarado não existe na raiz do cliente.
    Missing {
        /// Caminho relativo do arquivo ausente.
        path: String,
    },
    /// O tamanho medido difere do declarado.
    Size {
        /// Caminho relativo do arquivo.
        path: String,
        /// Tamanho declarado no manifesto.
        expected: u64,
        /// Tamanho medido no disco.
        actual: u64,
    },
    /// O `sha256` medido difere do declarado.
    Hash {
        /// Caminho relativo do arquivo.
        path: String,
        /// Hash declarado no manifesto.
        expected: String,
        /// Hash medido no disco.
        actual: String,
    },
}

impl Divergence {
    /// Caminho relativo do arquivo que divergiu.
    pub fn path(&self) -> &str {
        match self {
            Self::Missing { path } | Self::Size { path, .. } | Self::Hash { path, .. } => path,
        }
    }
}

/// Resultado da verificação: quantos arquivos foram checados e o que divergiu.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// Quantidade de arquivos conferidos.
    pub checked: usize,
    /// Divergências encontradas, uma por arquivo.
    pub divergences: Vec<Divergence>,
}

impl Report {
    /// `true` quando nenhum arquivo divergiu.
    pub fn is_ok(&self) -> bool {
        self.divergences.is_empty()
    }
}

/// Classifica um arquivo medido contra o manifesto; `None` quando tamanho e hash batem.
pub fn conferir_medicao(arquivo: &FileEntry, tamanho: u64, sha256: &str) -> Option<Divergence> {
    match integridade::conferir_medicao(arquivo, tamanho, sha256) {
        None => None,
        Some(IntegridadeError::Size {
            esperado,
            obtido: atual,
        }) => Some(Divergence::Size {
            path: arquivo.path.clone(),
            expected: esperado,
            actual: atual,
        }),
        Some(IntegridadeError::Hash {
            esperado,
            obtido: atual,
        }) => Some(Divergence::Hash {
            path: arquivo.path.clone(),
            expected: esperado,
            actual: atual,
        }),
    }
}

/// Confere bytes em memória contra o `size` e o `sha256` declarados; `None` quando bate.
///
/// `None` em `bytes` representa arquivo ausente. É a forma pura da regra de [`crate::verify()`].
pub fn conferir_bytes(arquivo: &FileEntry, bytes: Option<&[u8]>) -> Option<Divergence> {
    let Some(bytes) = bytes else {
        return Some(Divergence::Missing {
            path: arquivo.path.clone(),
        });
    };
    conferir_medicao(arquivo, bytes.len() as u64, &sha256_hex(bytes))
}
