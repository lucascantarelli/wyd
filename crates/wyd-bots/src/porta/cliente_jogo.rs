//! Porta de cliente dos bots (`B3`).
//!
//! O caso de uso só conhece a operação de consultar uma rota e obter o status; o
//! transporte concreto (HTTP de processo hoje, CPSock na `B4`) fica no adaptador.

use std::time::Duration;

/// Cliente mínimo usado por QA, carga e convivência.
pub trait PortaDeCliente: Send + Sync {
    /// Consulta `rota` e devolve o status da resposta, dentro do prazo.
    fn status(&self, rota: &str, timeout: Duration) -> Result<u16, String>;
}
