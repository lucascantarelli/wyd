//! Regras puras do `wyd-server`: canal, sessão, login, controle e entrega.
//!
//! Nada aqui abre socket, lê ambiente, acessa banco ou fala HTTP; as bordas ficam nos
//! módulos adaptadores e no bootstrap. As regras recebem valores prontos e devolvem
//! decisões tipadas.

pub mod canal;
pub mod controle;
pub mod encodacao;
pub mod entrega;
pub mod login;
pub mod sessao;
