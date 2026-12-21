//! Domínio puro do launcher — regras sem arquivo, rede, processo ou ambiente.
//!
//! Hash e integridade, canonização RFC 8785, verificação de manifesto e assinatura, e regras da
//! lista de canais moram aqui. Quem lê arquivo ou baixa pela rede é o adaptador; os módulos de
//! topo preservam as fachadas da API pública histórica.

pub mod assinatura;
pub(crate) mod build_wyd;
pub mod canonizacao;
pub mod integridade;
pub mod lista_servidores;
pub mod verificacao;

/// Converte bytes em hexadecimal minúsculo, forma única de assinatura e hash no domínio.
pub(crate) fn hexadecimal(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut saida = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}
