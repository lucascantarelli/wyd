//! Mercado do portal no gateway (`G4`): anúncio, lance, compra, fechamento, avaliação e disputa.
//!
//! O portal deixa de transacionar `portal.market_*`: a transação, a carteira, a custódia e a
//! notificação rodam no `wyd-admin`. Os módulos são divididos por operação e todos devolvem JSON
//! pronto para a borda HTTP.

pub mod anuncio;
pub mod avaliacao;
pub mod compra;
pub mod comum;
pub mod disputa;
pub mod fechamento;
pub mod lance;
pub mod leitura;
