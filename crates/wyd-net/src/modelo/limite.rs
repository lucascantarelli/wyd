//! Limites de bloco e de quadro do transporte local (`N2`).
//!
//! Os valores são parâmetros de segurança, não números de produção; o limite de taxa e
//! de fila continua vindo do chamador (`LNET-01`).

/// Maior bloco aceito em uma leitura; acima disso a conexão falha sem alocar o restante.
pub const MAX_BLOCO: usize = 64 * 1024;

/// Maior corpo de quadro aceito pelo harness local.
pub const MAX_QUADRO: usize = 60 * 1024;
