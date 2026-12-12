//! Casos de uso: a orquestração de cada ação, sem HTTP e sem SQL.

pub mod ajustar_carteira;
pub mod cancelar_custodia;
pub mod configurar_canal;
pub mod consultar_acao;
pub mod criar_conta;
pub mod custodiar_item;
pub mod definir_imposto;
pub mod definir_preco;
pub mod devolver_custodia;
pub mod entregar_custodia;
pub mod expulsar_sessao;
pub mod moderar_conta;
pub mod transmitir;

/// Saída de uma ação: executada agora ou replay idempotente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saida<T> {
    /// A ação executou.
    Executada(T),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}
