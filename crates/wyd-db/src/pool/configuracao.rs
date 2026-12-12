//! Configuração de conexão e política de pool.
//!
//! O DSN é validado antes de chegar aqui; esta struct só carrega os parâmetros
//! que o pool precisa (tamanho, prazos). Nenhum segredo é armazenado.

/// Parâmetros de criação do pool.
#[derive(Debug, Clone)]
pub struct ConfiguracaoPool {
    /// Número máximo de conexões.
    pub max_conexoes: u32,
    /// Prazo máximo para adquirir uma conexão.
    pub prazo_aquisicao: std::time::Duration,
    /// Tempo ocioso antes de fechar uma conexão.
    pub ociosidade_max: std::time::Duration,
    /// Vida máxima de uma conexão.
    pub vida_max: std::time::Duration,
}

impl Default for ConfiguracaoPool {
    fn default() -> Self {
        Self {
            max_conexoes: 10,
            prazo_aquisicao: std::time::Duration::from_secs(30),
            ociosidade_max: std::time::Duration::from_secs(600),
            vida_max: std::time::Duration::from_secs(1800),
        }
    }
}
