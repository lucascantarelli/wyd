//! SQL, um arquivo por agregado.
pub mod concessao;
pub mod conta;
/// Agregado de economia (carteira, nível, item).
pub mod economia;
/// Agregado de entrega (fila de entrega).
pub mod entrega;
pub mod idempotencia;
/// Agregado de personagem.
pub mod personagem;
/// Gateway do portal (`G2`/`G4`): pessoa, conta, CMS, painel e mercado.
pub mod portal;
/// Hash canônico do corpo para a idempotência.
pub mod resumo;
/// Agregado de sessão.
pub mod sessao;
/// Sessão revogável do portal (gateway, `G3`).
pub mod sessao_portal;
