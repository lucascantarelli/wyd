//! Hash e conferência de integridade — puros, sem arquivo nem rede.
//!
//! É a regra única para comparar um arquivo com `size` e `sha256` declarados no manifesto: o
//! `verify` (disco) e `patch::aplicar` (fonte) chamam este módulo em vez de repetir a comparação.

use std::path::{Component, Path};

use sha2::{Digest, Sha256};

use crate::modelo::manifesto::FileEntry;

/// Converte o digest em 64 dígitos hexadecimais minúsculos.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut saida = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}

/// `sha256` de `bytes` em 64 dígitos hexadecimais minúsculos.
///
/// Público porque é o mesmo cálculo que a aplicação do patch (`RF-LCH-003`) confere antes
/// de escrever, e o consumidor não deve reimplementar o formato.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// Divergência entre o declarado no manifesto e o medido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntegridadeError {
    /// O tamanho medido difere do declarado.
    Size {
        /// Tamanho declarado no manifesto.
        esperado: u64,
        /// Tamanho medido.
        obtido: u64,
    },
    /// O `sha256` medido difere do declarado.
    Hash {
        /// Hash declarado no manifesto.
        esperado: String,
        /// Hash medido.
        obtido: String,
    },
}

/// Compara tamanho e `sha256` já medidos com o arquivo declarado; `None` quando bate.
#[must_use]
pub fn conferir_medicao(
    arquivo: &FileEntry,
    tamanho: u64,
    sha256: &str,
) -> Option<IntegridadeError> {
    if tamanho != arquivo.size {
        return Some(IntegridadeError::Size {
            esperado: arquivo.size,
            obtido: tamanho,
        });
    }
    if sha256 != arquivo.sha256 {
        return Some(IntegridadeError::Hash {
            esperado: arquivo.sha256.clone(),
            obtido: sha256.to_string(),
        });
    }
    None
}

/// Confere os bytes de um arquivo contra o `size` e o `sha256` declarados; `None` quando bate.
#[must_use]
pub fn conferir(arquivo: &FileEntry, bytes: &[u8]) -> Option<IntegridadeError> {
    conferir_medicao(arquivo, bytes.len() as u64, &sha256_hex(bytes))
}

/// Recusa caminho que sairia da raiz: só componente `Normal` e `.` são aceitos.
#[must_use]
pub fn caminho_dentro_da_raiz(relativo: &str) -> bool {
    !relativo.is_empty()
        && Path::new(relativo)
            .components()
            .all(|componente| matches!(componente, Component::Normal(_) | Component::CurDir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_do_digest_tem_64_digitos() {
        assert_eq!(sha256_hex(b"wyd").len(), 64);
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
