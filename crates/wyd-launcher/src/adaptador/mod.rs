//! Adaptadores de saída e formatos do launcher.
//!
//! Implementam as portas de [`crate::porta`] e os codecs binários do cliente 7662. Não decidem
//! confiança nem regra de negócio: a verificação de assinatura, hash e caminho continua no
//! domínio e na aplicação.

pub mod arquivo;
pub(crate) mod formato;
pub mod http;
pub mod processo;
pub mod relogio;
