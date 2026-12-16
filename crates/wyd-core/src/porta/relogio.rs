//! Porta de relógio do tick (`C4`).
//!
//! O core não lê o relógio do sistema nem o banco: todo instante entra por esta porta.
//! O adaptador em memória é determinístico para testes; um adaptador de produção pode
//! ler a fonte de tempo do servidor sem mudar a regra.

/// Porta de leitura do instante atual em milissegundos.
pub trait Relogio {
    /// Instante atual em milissegundos, na origem escolhida pelo adaptador.
    fn agora_ms(&self) -> u64;
}
