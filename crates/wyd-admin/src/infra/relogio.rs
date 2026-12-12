//! Relógio do sistema para a porta de tempo.

use crate::aplicacao::porta::relogio::Relogio;
use std::time::{SystemTime, UNIX_EPOCH};

/// Relógio de parede do processo.
#[derive(Debug, Clone, Copy, Default)]
pub struct RelogioSistema;

impl RelogioSistema {
    /// Relógio do sistema.
    #[must_use]
    pub fn novo() -> Self {
        Self
    }
}

impl Relogio for RelogioSistema {
    fn agora(&self) -> String {
        let segundos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0) as i64;
        let dias = segundos.div_euclid(86_400);
        let resto = segundos.rem_euclid(86_400);
        let (hora, minuto, segundo) = (resto / 3_600, (resto % 3_600) / 60, resto % 60);
        let (ano, mes, dia) = civil_from_days(dias);
        format!("{ano:04}-{mes:02}-{dia:02}T{hora:02}:{minuto:02}:{segundo:02}Z")
    }
}

fn civil_from_days(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let ano = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if mes <= 2 { ano + 1 } else { ano }, mes, dia)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn instante_tem_a_forma_rfc_3339() {
        let instante = RelogioSistema::novo().agora();
        assert_eq!(instante.len(), 20, "{instante}");
        assert!(instante.ends_with('Z'), "{instante}");
        assert_eq!(&instante[4..5], "-");
        assert_eq!(&instante[10..11], "T");
    }
}
