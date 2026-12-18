//! Relatório canônico de um cenário (`S4`).
//!
//! O texto é estável e carrega um hash FNV-1a de 64 bits; o mesmo seed e a mesma entrada
//! produzem o mesmo texto e o mesmo hash em qualquer plataforma.

use std::fmt::Write as _;

use crate::cenario::entrada::Cenario;
use crate::hash::fnv1a;
use crate::modelo::rodada::Round;
use crate::version::Versoes;

/// Relatório determinístico de um cenário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relatorio {
    /// Texto canônico.
    pub texto: String,
    /// Hash FNV-1a do texto.
    pub hash: u64,
    /// Rounds executados.
    pub rounds: Vec<Round>,
}

impl Relatorio {
    /// Monta o texto canônico a partir da entrada e dos rounds já executados.
    #[must_use]
    pub(crate) fn montar(cenario: &Cenario, rounds: Vec<Round>) -> Self {
        let mut texto = String::new();
        let _ = writeln!(texto, "{}", Versoes::default().cabecalho());
        let _ = writeln!(
            texto,
            "seed={};rounds={};ataque={};defesa={};vida_inicial={};chance_bps={}",
            cenario.seed,
            cenario.rounds,
            cenario.ataque,
            cenario.defesa,
            cenario.vida,
            cenario.chance_acerto.raw()
        );
        for (indice, round) in rounds.iter().enumerate() {
            let _ = writeln!(
                texto,
                "round={};acertou={};dano={};vida={}",
                indice + 1,
                round.acertou,
                round.dano,
                round.vida
            );
        }
        let vida_final = rounds.last().map_or(cenario.vida, |round| round.vida);
        let _ = writeln!(texto, "vida_final={vida_final}");
        let hash = fnv1a(texto.as_bytes());
        Self {
            texto,
            hash,
            rounds,
        }
    }
}

/// Hash hexadecimal de 16 dígitos, para citação.
#[must_use]
pub fn hash_hex(hash: u64) -> String {
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::version::FORMULA_VERSION;

    #[test]
    fn relatorio_declara_versoes_e_hash() {
        let relatorio = crate::cenario::executar(&Cenario::referencia());
        // Da constante, não de um literal: a renomeação 1.0.0→0.1.0 deixou esta linha
        // para trás uma vez e o teste passou a verde sobre um cabeçalho errado.
        assert!(relatorio
            .texto
            .contains(&format!("formula_version={FORMULA_VERSION}")));
        assert!(relatorio.texto.contains("content_version=7"));
        assert_eq!(hash_hex(relatorio.hash).len(), 16);
        assert_eq!(relatorio.rounds.len(), 12);
    }
}
