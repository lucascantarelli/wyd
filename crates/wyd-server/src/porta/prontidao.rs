//! Porta da prontidão dinâmica do processo (`LSRV-03`).
//!
//! O `/ready` combina os listeners já abertos com o estado do banco configurado e do tick do
//! core. A borda HTTP não conhece driver nem simulação; o bootstrap injeta a sonda concreta.

/// Dependências dinâmicas verificadas a cada pedido de prontidão.
pub trait SondaDeProntidao: Send + Sync {
    /// Verdadeiro quando o banco configurado aceita uma consulta; no modo sem DSN em memória,
    /// não há banco a verificar e a resposta é verdadeira.
    fn banco_alcancavel(&self) -> bool;

    /// Verdadeiro quando o tick do core foi inicializado e já executou ao menos uma vez.
    fn tick_rodando(&self) -> bool;
}
