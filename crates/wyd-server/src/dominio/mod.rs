//! Regras puras do `wyd-server`: canal, sessão, login, controle e entrega.
//!
//! Nada aqui abre socket, lê ambiente, acessa banco ou fala HTTP; as bordas ficam nos
//! módulos adaptadores e no bootstrap. As regras recebem valores prontos e devolvem
//! decisões tipadas.

pub mod apply_bonus;
pub mod arch_npc;
pub mod basemob;
pub mod bau;
pub mod canal;
pub mod canal_regras;
pub mod cidade;
pub mod comercio_npc;
pub mod controle;
pub mod conversa;
mod dialogo;
pub mod encodacao;
pub mod entrega;
pub mod gm;
pub mod login;
pub mod nivel;
pub mod npc;
pub mod personagem;
pub mod pin;
pub mod progressao;
pub mod quest;
pub mod renascimento;
pub mod score;
pub mod sessao;
pub mod skill_bonus;
pub mod skill_master;
pub mod teleporte;
pub mod troca_canal;
pub mod velocidade;
pub mod vida;
pub mod visibilidade;
