//! Cenário determinístico e relatório citável (`WYDSIM-F2`).
//!
//! O cenário é um duelo de rounds fixos: cada round consome um roll de acerto e, quando
//! acerta, aplica a cadeia de dano documentada. O relatório é texto estável e carrega um
//! hash FNV-1a de 64 bits; o mesmo seed e a mesma entrada produzem o mesmo hash em qualquer
//! plataforma.

use std::fmt::Write as _;

use crate::accuracy::hits;
use crate::arithmetic::Bps;
use crate::damage::{damage_chain, DamageInput};
use crate::version::Versoes;

/// Entrada de um duelo simulado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cenario {
    /// Semente do gerador.
    pub seed: u64,
    /// Quantidade de rounds.
    pub rounds: u32,
    /// Dano base do atacante.
    pub ataque: u32,
    /// Defesa do alvo.
    pub defesa: u32,
    /// Vida inicial do alvo.
    pub vida: u32,
    /// Chance de acerto em bps.
    pub chance_acerto: Bps,
}

impl Cenario {
    /// Duelo de referência usado nos testes e no contrato.
    #[must_use]
    pub fn referencia() -> Self {
        Self {
            seed: 42,
            rounds: 12,
            ataque: 120,
            defesa: 30,
            vida: 1_000,
            chance_acerto: Bps::from_percent(85),
        }
    }
}

/// Resultado de um round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Round {
    /// Acertou?
    pub acertou: bool,
    /// Dano aplicado.
    pub dano: u32,
    /// Vida restante.
    pub vida: u32,
}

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

/// Executa o cenário.
#[must_use]
pub fn executar(cenario: &Cenario) -> Relatorio {
    let mut estado = if cenario.seed == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        cenario.seed
    };
    let mut vida = cenario.vida;
    let mut rounds = Vec::with_capacity(cenario.rounds as usize);
    for _ in 0..cenario.rounds {
        estado = proximo(estado);
        let roll = u32::try_from(estado % 10_000).unwrap_or(0);
        let acertou = hits(roll, cenario.chance_acerto);
        let dano = if acertou && vida > 0 {
            damage_chain(&DamageInput {
                base: cenario.ataque,
                defense: cenario.defesa,
                ..DamageInput::new(0)
            })
            .min(vida)
        } else {
            0
        };
        vida = vida.saturating_sub(dano);
        rounds.push(Round {
            acertou,
            dano,
            vida,
        });
    }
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
    let _ = writeln!(texto, "vida_final={vida}");
    let hash = fnv1a(texto.as_bytes());
    Relatorio {
        texto,
        hash,
        rounds,
    }
}

fn proximo(mut x: u64) -> u64 {
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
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
    fn mesmo_seed_produz_mesmo_texto_e_hash() {
        let a = executar(&Cenario::referencia());
        let b = executar(&Cenario::referencia());
        assert_eq!(a.texto, b.texto);
        assert_eq!(a.hash, b.hash);
        assert_eq!(a.rounds, b.rounds);
    }

    #[test]
    fn seed_diferente_muda_o_relatorio() {
        let a = executar(&Cenario::referencia());
        let b = executar(&Cenario {
            seed: 43,
            ..Cenario::referencia()
        });
        assert_ne!(a.hash, b.hash);
    }

    #[test]
    fn relatorio_declara_versoes_e_hash() {
        let relatorio = executar(&Cenario::referencia());
        // Da constante, não de um literal: a renomeação 1.0.0→0.1.0 deixou esta linha
        // para trás uma vez e o teste passou a verde sobre um cabeçalho errado.
        assert!(relatorio
            .texto
            .contains(&format!("formula_version={FORMULA_VERSION}")));
        assert!(relatorio.texto.contains("content_version=7662"));
        assert_eq!(hash_hex(relatorio.hash).len(), 16);
        assert_eq!(relatorio.rounds.len(), 12);
    }
}
