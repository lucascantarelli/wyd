//! Unidade de trabalho: abre transação e entrega repositórios.
//!
//! O `wyd-admin` não abre `BEGIN` nem define `statement_timeout` por conta própria.
//! A UoW define prazo de transação e entrega os repositórios por agregado.

/// Contrato de unidade de trabalho do crate.
///
/// Cada chamada a `executar` abre uma transação com os `SET LOCAL` documentados
/// (statement_timeout 2 s, lock_timeout 1,5 s) e entrega os repositórios ao
/// fechamento. O chamador não recebe transação nem pool do driver.
pub trait UnidadeDeTrabalho {
    /// Tipo de erro da transação.
    type Erro;

    /// Executa o bloco dentro de uma transação e fecha com commit ou rollback.
    fn executar<F, Fut, T>(&self, bloco: F) -> Fut
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<T, Self::Erro>>;
}
