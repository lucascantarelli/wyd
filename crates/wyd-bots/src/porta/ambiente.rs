//! Porta de ambiente dos bots (`B0`).
//!
//! O cenário recebe alvo, relógio e saída por esta porta; o adaptador local usa o alvo
//! configurado, o relógio do sistema e a saída padrão. O domínio do bot não chama
//! `std::env` nem abre socket diretamente para descobrir o ambiente.

use std::time::Instant;

use crate::config::Alvo;

/// Porta do ambiente de execução dos cenários.
pub trait PortaDeAmbiente {
    /// Alvo configurado para os cenários.
    fn alvo(&self) -> Alvo;

    /// Instante atual do relógio do ambiente.
    fn agora(&self) -> Instant;

    /// Escreve uma linha no relatório de saída.
    fn escrever(&self, texto: &str);
}
