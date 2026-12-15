use ed25519_dalek::{Signature, VerifyingKey};

use super::chaves::PublicKey;
use crate::dominio::canonizacao::{canonicalize_str, CanonError};

/// Verifica uma assinatura destacada contra uma chave conhecida.
pub fn verificar(
    manifest_json: &str,
    signature_file: &str,
    chave: &PublicKey,
) -> Result<(), SignatureError> {
    let canonico = canonicalize_str(manifest_json)?;
    let assinatura: [u8; 64] =
        hex_fixo(signature_file).map_err(SignatureError::SignatureEncoding)?;
    let bytes_chave: [u8; 32] = hex_fixo(&chave.hex).map_err(SignatureError::KeyEncoding)?;

    let verificador = VerifyingKey::from_bytes(&bytes_chave)
        .map_err(|erro| SignatureError::PublicKey(erro.to_string()))?;
    verificador
        .verify_strict(canonico.as_bytes(), &Signature::from_bytes(&assinatura))
        .map_err(|_| SignatureError::Invalid {
            key_id: chave.key_id.clone(),
        })
}

/// Hexadecimal minúsculo — a única forma aceita para assinatura e chave pública.
#[must_use]
pub fn hexadecimal(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut saida = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}

/// `Ok(bytes)` só para hexadecimal minúsculo do tamanho exato, com espaço nas pontas tolerado;
/// o erro devolve o tamanho medido (depois do `trim`) para a mensagem.
pub fn hex_fixo<const N: usize>(texto: &str) -> Result<[u8; N], usize> {
    let limpo = texto.trim();
    if limpo.len() != N * 2 {
        return Err(limpo.len());
    }
    let mut saida = [0u8; N];
    let (pares, _) = limpo.as_bytes().as_chunks::<2>();
    for (posicao, par) in pares.iter().enumerate() {
        let (Some(alto), Some(baixo)) = (valor_hex(par[0]), valor_hex(par[1])) else {
            return Err(limpo.len());
        };
        saida[posicao] = alto << 4 | baixo;
    }
    Ok(saida)
}

fn valor_hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

/// Falha de verificação — sempre antes de qualquer leitura de arquivo do patch.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SignatureError {
    /// Arquivo de assinatura com tamanho diferente de 128 hex.
    #[error("`manifest.json.sig` fora do formato (hex minúsculo, 128 caracteres): medido {0}")]
    SignatureEncoding(usize),
    /// Chave pública com tamanho diferente de 64 hex.
    #[error("chave pública fora do formato (hex minúsculo, 64 caracteres): medido {0}")]
    KeyEncoding(usize),
    /// `key_id` que não está no armazém de confiança.
    #[error("chave desconhecida: {0}")]
    UnknownKey(String),
    /// Chave pública que não é um ponto Ed25519 válido.
    #[error("chave pública inválida: {0}")]
    PublicKey(String),
    /// Assinatura que não confere com a chave indicada.
    #[error("assinatura não confere com a chave {key_id}")]
    Invalid {
        /// Identificador da chave usada na conferência.
        key_id: String,
    },
    /// Falha de canonização do documento assinado.
    #[error(transparent)]
    Canon(#[from] CanonError),
}
