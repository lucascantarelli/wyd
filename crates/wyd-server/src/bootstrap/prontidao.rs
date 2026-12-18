//! Sonda de prontidão do processo: banco configurado e tick do core.
//!
//! Sem `WYD_DB_URL_GAME` o processo usa adaptadores em memória; não há banco a consultar, então
//! a condição de banco é preservada como verdadeira para manter o modo de desenvolvimento e os
//! e2e sem DSN. Com DSN, `SessaoPostgres::banco_alcancavel` faz um `SELECT 1` com teto próprio.

use std::sync::Arc;

use crate::adaptador::saida::postgres::SessaoPostgres;
use crate::bootstrap::composicao::MotorDoCanal;
use crate::porta::prontidao::SondaDeProntidao;

/// Dependências dinâmicas do `/ready` em produção.
pub(super) struct DependenciasDoProcesso {
    banco: Option<Arc<SessaoPostgres>>,
    motor: MotorDoCanal,
}

impl DependenciasDoProcesso {
    /// Monta a sonda com o banco opcional e o motor que sustenta o tick.
    pub(super) fn nova(banco: Option<Arc<SessaoPostgres>>, motor: MotorDoCanal) -> Self {
        Self { banco, motor }
    }
}

impl SondaDeProntidao for DependenciasDoProcesso {
    fn banco_alcancavel(&self) -> bool {
        match &self.banco {
            Some(banco) => banco.banco_alcancavel(),
            None => true,
        }
    }

    fn tick_rodando(&self) -> bool {
        self.motor.ticks() > 0
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    use crate::dominio::canal::Canal;

    #[test]
    fn sem_banco_configurado_o_modo_memoria_nao_reprova_prontidao() {
        let canal = Canal::novo(1, 1).expect("canal");
        let motor = MotorDoCanal::do_canal(&canal);
        let sonda = DependenciasDoProcesso::nova(None, motor);
        assert!(sonda.banco_alcancavel());
        assert!(sonda.tick_rodando());
    }
}
