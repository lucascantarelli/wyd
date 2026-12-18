//! Casos de uso dos bots (`B3`/`B5`): QA, carga, convivência, login e movimento.
//!
//! A aplicação recebe cliente e relógio pelas portas, não lê ambiente nem
//! formata relatório; um dublê substitui o transporte nos testes.

use std::time::Instant;

use crate::porta::relogio::PortaDeRelogio;

pub mod executar_carga;
pub mod executar_cenario;
pub mod executar_convivencia;
pub mod executar_login;
pub mod executar_movimento;

/// Milissegundos decorridos desde `inicio` no relógio informado.
pub(crate) fn millis_desde(inicio: Instant, relogio: &dyn PortaDeRelogio) -> u64 {
    let duracao = relogio.agora().saturating_duration_since(inicio);
    u64::try_from(duracao.as_millis()).unwrap_or(u64::MAX)
}
