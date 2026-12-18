//! Leitura e assinatura do token legado de troca de canal.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use super::{ErroTroca, PREFIXO, TAMANHO_TOKEN};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct TokenLido {
    pub(super) destino: i16,
    pub(super) slot: i16,
    pub(super) expira_em: i64,
    pub(super) mac: [u16; 4],
}

pub(super) fn ler_token(token: &str) -> Result<TokenLido, ErroTroca> {
    if token.is_empty() || token.len() >= TAMANHO_TOKEN || !token.starts_with(PREFIXO) {
        return Err(ErroTroca::FormatoInvalido);
    }
    let corpo = &token[PREFIXO.len()..];
    let campos: Vec<&str> = corpo.split(' ').collect();
    if campos.len() != 10 || campos.iter().any(|campo| campo.is_empty()) {
        return Err(ErroTroca::FormatoInvalido);
    }
    let mut numeros = [0u32; 10];
    for (indice, campo) in campos.iter().enumerate() {
        if !campo.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(ErroTroca::FormatoInvalido);
        }
        numeros[indice] = campo.parse().map_err(|_| ErroTroca::FormatoInvalido)?;
    }
    if numeros[1] != numeros[0] || numeros[2] != numeros[9] {
        return Err(ErroTroca::FormatoInvalido);
    }
    let mac = [
        u16::try_from(numeros[5]).map_err(|_| ErroTroca::FormatoInvalido)?,
        u16::try_from(numeros[6]).map_err(|_| ErroTroca::FormatoInvalido)?,
        u16::try_from(numeros[7]).map_err(|_| ErroTroca::FormatoInvalido)?,
        u16::try_from(numeros[8]).map_err(|_| ErroTroca::FormatoInvalido)?,
    ];
    if numeros[3] > u32::from(u16::MAX) || numeros[4] > u32::from(u16::MAX) {
        return Err(ErroTroca::FormatoInvalido);
    }
    let destino = i16::try_from(numeros[0]).map_err(|_| ErroTroca::FormatoInvalido)?;
    let slot = i16::try_from(numeros[2]).map_err(|_| ErroTroca::FormatoInvalido)?;
    let exp_hi = i64::from(numeros[3]);
    let exp_lo = i64::from(numeros[4]);
    Ok(TokenLido {
        destino,
        slot,
        expira_em: (exp_hi << 16) | exp_lo,
        mac,
    })
}

pub(super) fn assinatura(
    chave: &str,
    conta: &str,
    grupo: i16,
    slot: i16,
    destino: i16,
    expira_em: i64,
) -> Result<[u16; 4], ErroTroca> {
    let mut mac =
        HmacSha256::new_from_slice(chave.as_bytes()).map_err(|_| ErroTroca::ChaveAusente)?;
    let mensagem = format!(
        "{}\0{grupo}\0{slot}\0{destino}\0{expira_em}",
        conta.trim().to_ascii_lowercase()
    );
    mac.update(mensagem.as_bytes());
    let bytes = mac.finalize().into_bytes();
    let mut palavras = [0u16; 4];
    for (palavra, par) in palavras.iter_mut().zip(bytes[..8].as_chunks::<2>().0) {
        *palavra = u16::from_be_bytes(*par);
    }
    Ok(palavras)
}
