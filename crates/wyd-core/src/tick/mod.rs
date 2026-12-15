//! Tick determinístico (`RF-CORE-001`, fatia `WYDCORE-F1`).
//!
//! Um tick aplica o deslocamento de cada entidade, limita a posição à cena e consome um
//! valor do [`Sorteio`]. O estado completo — tick, estado do sorteio e mundo — tem resumo
//! textual determinístico, e é isso que o teste de regressão compara.
//!
//! **Semente:** `sim` é dono de fórmula pura e não recebe RNG (`LCORE-03`); o `core` consome
//! o sorteio. Nesta fatia nenhuma regra de jogo usa o valor sorteado: o fluxo é avançado e
//! entra no resumo para que qualquer regra futura herde o mesmo determinismo. Inventar
//! efeito de sorteio aqui seria regra de jogo sem página aceita.
//!
//! Sem `sleep`, sem relógio, sem I/O: o tempo é o número do tick.

use std::fmt::Write as _;

use crate::dominio::cena::Cena;
use crate::modelo::{id::EntityId, mundo::Mundo, posicao::Ponto};

/// Gerador determinístico (xorshift64*), sem dependência externa.
///
/// Semente zero é substituída por uma constante: xorshift com estado zero não sai de zero.
/// A semente e a sequência são as mesmas em qualquer plataforma.
#[derive(Debug, Clone)]
pub struct Sorteio {
    estado: u64,
}

impl Sorteio {
    /// Cria o gerador a partir da semente da simulação.
    pub fn novo(semente: u64) -> Self {
        Self {
            estado: if semente == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                semente
            },
        }
    }

    /// Próximo valor da sequência.
    pub fn proximo(&mut self) -> u64 {
        let mut x = self.estado;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.estado = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Estado interno, parte do resumo da simulação.
    pub fn estado(&self) -> u64 {
        self.estado
    }
}

/// Simulação: cena, mundo, sorteio e contador de tick.
#[derive(Debug, Clone)]
pub struct Simulacao {
    cena: Cena,
    mundo: Mundo,
    sorteio: Sorteio,
    tick: u64,
}

impl Simulacao {
    /// Cria a simulação vazia para `cena`, com a semente dada.
    pub fn nova(semente: u64, cena: Cena) -> Self {
        Self {
            cena,
            mundo: Mundo::new(),
            sorteio: Sorteio::novo(semente),
            tick: 0,
        }
    }

    /// Cena da simulação.
    pub fn cena(&self) -> &Cena {
        &self.cena
    }

    /// Mundo em memória.
    pub fn mundo(&self) -> &Mundo {
        &self.mundo
    }

    /// Mundo mutável — spawn e despawn acontecem fora do tick.
    pub fn mundo_mut(&mut self) -> &mut Mundo {
        &mut self.mundo
    }

    /// Quantidade de ticks já aplicados.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Aplica um tick e devolve o número dele.
    pub fn avancar(&mut self) -> u64 {
        self.tick += 1;
        let _sorteado = self.sorteio.proximo();

        let cena = self.cena.clone();
        let proximos: Vec<(EntityId, Ponto)> = self
            .mundo
            .iter()
            .map(|(id, entidade)| {
                (
                    id,
                    Ponto::novo(
                        entidade.posicao.x + entidade.deslocamento.x,
                        entidade.posicao.y + entidade.deslocamento.y,
                    ),
                )
            })
            .collect();
        for (id, ponto) in proximos {
            if let Some(entidade) = self.mundo.get_mut(id) {
                entidade.posicao = cena.limitar(ponto);
            }
        }
        self.tick
    }

    /// Resumo textual do estado completo, determinístico para a mesma entrada.
    pub fn resumo(&self) -> String {
        let mut saida = String::new();
        let _ = write!(
            saida,
            "tick={};sorteio={};mundo={}",
            self.tick,
            self.sorteio.estado(),
            self.mundo.resumo()
        );
        saida
    }
}
