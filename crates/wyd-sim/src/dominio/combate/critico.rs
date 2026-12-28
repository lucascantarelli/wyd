//! RNG do `rand()` da CRT MSVC, tabela `g_pHitRate` e crítico duplo.
//!
//! Fonte: `Basedef.cpp:6122` (`BASE_GetDoubleCritical`) e
//! `tmserver/internal/combat/critical.go`/`tmserver/internal/rng/rng.go`
//! (referência arquivada no histórico git). A sequência do LCG é determinística
//! a partir da semente; a mesma ordem de chamadas reproduz o legado.

/// LCG do `rand()` da CRT Microsoft (`semente` 1 é a padrão do legado).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeradorMsvc {
    estado: u32,
}

impl GeradorMsvc {
    /// Semente padrão do servidor legado (`srand` não é chamado; estado = 1).
    pub const SEMENTE_PADRAO: u32 = 1;

    /// Cria o gerador com semente explícita; zero vira a semente padrão.
    #[must_use]
    pub const fn novo(semente: u32) -> Self {
        Self {
            estado: if semente == 0 {
                Self::SEMENTE_PADRAO
            } else {
                semente
            },
        }
    }

    /// Próximo `rand()` em `0..32768`.
    pub fn proximo(&mut self) -> u32 {
        self.estado = self.estado.wrapping_mul(214_013).wrapping_add(2_531_011);
        (self.estado >> 16) & 0x7FFF
    }

    /// `rand() % n`; `n == 0` devolve zero para não entrar em pânico.
    pub fn intn(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            self.proximo() % n
        }
    }
}

fn tabela_hit_rate() -> [i32; 1024] {
    let mut tabela = [0i32; 1024];
    let mut salto = 512i32;
    let mut inicio = 0i32;
    let mut quadrante = 0i32;
    loop {
        for valor in &mut tabela {
            if *valor != 0 {
                continue;
            }
            let calculado = match quadrante {
                0 => inicio,
                1 => 512 - inicio,
                2 => inicio + 512,
                _ => 1024 - inicio,
            };
            *valor = calculado.min(999);
            quadrante += 1;
            if quadrante >= 4 {
                quadrante = 0;
            }
            if quadrante == 0 {
                inicio += 1;
            }
        }
        salto /= 2;
        if salto == 0 {
            break;
        }
    }
    tabela[0] = 512;
    tabela
}

/// `BASE_GetDoubleCritical`: bit 0 = crítico total, bit 1 = crítico parcial.
///
/// Atualiza os dois contadores (`servidor` e `cliente`, este vindo do
/// `Attack.Progress`) e consome exatamente um `rand()%255` — a ordem importa
/// para a paridade do LCG. Devolve o bitfield e o progresso do cliente já
/// incrementado (o servidor fica em `servidor`).
#[must_use]
pub fn double_critical(
    rng: &mut GeradorMsvc,
    attack_run: u8,
    critical: i32,
    servidor: &mut u16,
    cliente: &mut u16,
) -> u8 {
    if cliente != servidor {
        *servidor = *cliente;
    }
    let valor = tabela_hit_rate()[usize::from(*cliente & 1023)];
    let mut bits = 0u8;
    let limite_total = 100 * (i32::from(attack_run >> 4) - 5);
    if valor < limite_total {
        bits |= 1;
    }
    let critico = critical.clamp(0, 255).cast_unsigned();
    if rng.intn(255) < critico {
        bits |= 2;
    }
    *servidor = servidor.wrapping_add(1);
    *cliente = cliente.wrapping_add(1);
    bits
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lcg_reproduz_a_semente_1_da_crt() {
        let mut rng = GeradorMsvc::novo(1);
        assert_eq!(
            [rng.proximo(), rng.proximo(), rng.proximo()],
            [41, 18_467, 6_334]
        );
        assert_eq!(
            GeradorMsvc::novo(0).proximo(),
            GeradorMsvc::novo(1).proximo()
        );
    }

    #[test]
    fn critico_percentual_acompanha_o_rng_e_incrementa_progresso() {
        let mut rng = GeradorMsvc::novo(1);
        let (mut servidor, mut cliente) = (0, 0);
        let bits = double_critical(&mut rng, 0, 0, &mut servidor, &mut cliente);
        assert_eq!(bits, 0);
        assert_eq!((servidor, cliente), (1, 1));
        let bits = double_critical(&mut rng, 0, 255, &mut servidor, &mut cliente);
        assert_eq!(bits & 2, 2);
        assert_eq!((servidor, cliente), (2, 2));
    }
}
