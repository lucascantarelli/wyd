//! Identidade da build 7662 do `WYD.exe` e ajuste de render target — puro, sem I/O.
//!
//! O adaptador de processo lê e grava bytes; reconhecer a variante da build e montar o original
//! ou o ajustado é regra de domínio.

use super::integridade::sha256_hex;

/// Tamanho exato da build 7662 usada nas capturas.
const WYD_TAMANHO: usize = 2_347_008;
/// `SHA-256` da build 7662 original (`registro-do-cliente.md` §4).
const WYD_SHA256_ORIGINAL: &str =
    "04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8";
/// `SHA-256` depois do ajuste dos seis imediatos de pool.
const WYD_SHA256_AJUSTADO: &str =
    "85d792dd550bc12f5432bffbf04c5969eceaad91b9708cea2ca9cfbbca483f3c";
/// Offsets no arquivo das seis chamadas `D3DXCreateTexture` de render target.
const WYD_OFFSETS_RENDER_TARGET: [usize; 6] =
    [0xc103c, 0xc1120, 0xc119f, 0xc122c, 0xc12d9, 0xc1350];

/// Variante conhecida do executável do cliente 7662.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VarianteWyd {
    /// `WYD.exe` original, com `D3DPOOL_MANAGED` nos seis render targets.
    Original,
    /// `WYD.exe` com os seis imediatos trocados para `D3DPOOL_DEFAULT`.
    Ajustado,
}

/// Reconhece a variante da build 7662 pelo tamanho e `SHA-256`; `None` fora da build.
pub(crate) fn variante_wyd(bytes: &[u8]) -> Option<VarianteWyd> {
    if bytes.len() != WYD_TAMANHO {
        return None;
    }
    match sha256_hex(bytes).as_str() {
        WYD_SHA256_ORIGINAL => Some(VarianteWyd::Original),
        WYD_SHA256_AJUSTADO => Some(VarianteWyd::Ajustado),
        _ => None,
    }
}

/// Devolve os bytes originais a partir de uma variante reconhecida.
pub(crate) fn bytes_originais(bytes: &[u8], variante: VarianteWyd) -> Option<Vec<u8>> {
    if bytes.len() != WYD_TAMANHO {
        return None;
    }
    match variante {
        VarianteWyd::Original => Some(bytes.to_vec()),
        VarianteWyd::Ajustado => {
            let mut original = bytes.to_vec();
            for offset in WYD_OFFSETS_RENDER_TARGET {
                original[offset + 1] = 0x01;
            }
            (variante_wyd(&original) == Some(VarianteWyd::Original)).then_some(original)
        }
    }
}

/// Monta os bytes ajustados para render target e confere a identidade da build.
pub(crate) fn bytes_ajustados(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() != WYD_TAMANHO {
        return None;
    }
    let mut ajustado = bytes.to_vec();
    for offset in WYD_OFFSETS_RENDER_TARGET {
        ajustado[offset + 1] = 0x00;
    }
    (variante_wyd(&ajustado) == Some(VarianteWyd::Ajustado)).then_some(ajustado)
}
