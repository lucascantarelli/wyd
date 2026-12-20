//! SQL, um arquivo por agregado.
pub mod concessao;
pub mod conta;
/// Adaptador PostgreSQL do contrato C4 (`CoreRepository`).
pub mod core_repository;
/// Agregado de economia (carteira, nível, item).
pub mod economia;
/// Agregado de entrega (fila de entrega).
pub mod entrega;
/// Gateway do portal (pessoa, conta, CMS, painel e mercado).
pub mod gateway;
pub mod idempotencia;
/// Agregado de personagem.
pub mod personagem;
/// SQL do PIN de `game.account` (cadastro, bloqueio e auditoria).
pub(crate) mod pin;
/// Agregado do portal (pessoa, conta, CMS, painel e mercado).
pub mod portal;
/// Hash canônico do corpo para a idempotência.
pub mod resumo;
/// Agregado de sessão.
pub mod sessao;
/// Sessão revogável do portal (gateway, `G3`).
pub mod sessao_portal;

pub use pin::ResultadoPinBanco;
