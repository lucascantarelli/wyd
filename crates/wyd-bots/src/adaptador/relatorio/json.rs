//! Formato JSON do relatório de carga (`B4`).
//!
//! JSON canônico de uma linha, sem corpo de resposta nem identificador de
//! jogador; o hash FNV-1a é calculado sobre o texto formatado.

use wyd_sim::hash::fnv1a;

use crate::reporting::RelatorioCarga;

/// JSON canônico de uma linha do relatório de carga.
#[must_use]
pub fn formatar(relatorio: &RelatorioCarga) -> String {
    format!(
        "{{\"conexoes\":{},\"sucesso\":{},\"erros\":{},\"erro_bps\":{},\"p50_ms\":{},\"p95_ms\":{},\"p99_ms\":{},\"max_ms\":{}}}",
        relatorio.conexoes,
        relatorio.sucesso,
        relatorio.erros,
        relatorio.erro_bps(),
        relatorio.p50_ms,
        relatorio.p95_ms,
        relatorio.p99_ms,
        relatorio.max_ms
    )
}

/// Hash FNV-1a do JSON do relatório.
#[must_use]
pub fn hash(relatorio: &RelatorioCarga) -> u64 {
    fnv1a(formatar(relatorio).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_e_hash_sao_estaveis() {
        let relatorio = RelatorioCarga::novo(4, 3, 1, vec![40, 10, 30, 20]);
        assert_eq!(
            formatar(&relatorio),
            "{\"conexoes\":4,\"sucesso\":3,\"erros\":1,\"erro_bps\":2500,\"p50_ms\":20,\"p95_ms\":40,\"p99_ms\":40,\"max_ms\":40}"
        );
        assert_eq!(hash(&relatorio), 0x938f_a6b9_9b02_2851);
    }
}
