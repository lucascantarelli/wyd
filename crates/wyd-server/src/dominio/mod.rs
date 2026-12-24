//! Regras puras do `wyd-server`: canal, sessão, login, controle e entrega.
//!
//! Nada aqui abre socket, lê ambiente, acessa banco ou fala HTTP; as bordas ficam nos
//! módulos adaptadores e no bootstrap. As regras recebem valores prontos e devolvem
//! decisões tipadas.

pub mod basemob;
pub mod canal;
pub mod canal_regras;
pub mod cidade;
pub mod controle;
pub mod conversa;
pub mod encodacao;
pub mod entrega;
pub mod login;
pub mod personagem;
pub mod pin;
pub mod sessao;
pub mod teleporte;
pub mod troca_canal;
pub mod velocidade;
pub mod visibilidade;
