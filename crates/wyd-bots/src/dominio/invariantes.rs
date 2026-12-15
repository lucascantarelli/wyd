//! Invariantes puros de perfil e cenário (`B2`).
//!
//! Valores inválidos são recusados antes de qualquer socket; a execução só recebe
//! cenário já validado.

use crate::modelo::cenario::{Cenario, PerfilCarga};

impl PerfilCarga {
    /// Valida os limites antes de qualquer socket.
    pub fn validar(self) -> Result<Self, String> {
        if self.conexoes == 0 || self.conexoes > 1_024 {
            return Err("conexões precisa ficar em 1..=1024".to_string());
        }
        if self.duracao_ms == 0 || self.duracao_ms > 60_000 {
            return Err("duração precisa ficar em 1..=60000 ms".to_string());
        }
        if self.timeout_ms == 0 || self.timeout_ms > 30_000 {
            return Err("timeout precisa ficar em 1..=30000 ms".to_string());
        }
        Ok(self)
    }
}

/// Valida os parâmetros do cenário de convivência.
pub fn validar_convivencia(clientes: usize, timeout_ms: u64) -> Result<(), String> {
    if clientes == 0 || timeout_ms == 0 {
        return Err("convivência exige clientes e timeout positivos".to_string());
    }
    Ok(())
}

/// Valida o cenário inteiro antes da execução.
pub fn validar_cenario(cenario: &Cenario) -> Result<(), String> {
    match cenario {
        Cenario::QaProcesso => Ok(()),
        Cenario::Carga(perfil) => perfil.validar().map(|_| ()),
        Cenario::Convivencia {
            clientes,
            timeout_ms,
        } => validar_convivencia(*clientes, *timeout_ms),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validar_cenario_recusa_carga_e_convivencia_invalidas() {
        assert!(validar_cenario(&Cenario::QaProcesso).is_ok());
        assert!(validar_cenario(&Cenario::Convivencia {
            clientes: 0,
            timeout_ms: 1
        })
        .is_err());
        assert!(validar_cenario(&Cenario::Convivencia {
            clientes: 1,
            timeout_ms: 0
        })
        .is_err());
        assert!(validar_cenario(&Cenario::Carga(PerfilCarga {
            conexoes: 0,
            ..PerfilCarga::referencia()
        }))
        .is_err());
    }

    #[test]
    fn validar_convivencia_aceita_positivos() {
        assert!(validar_convivencia(1, 1).is_ok());
        assert!(validar_convivencia(8, 1_000).is_ok());
    }
}
