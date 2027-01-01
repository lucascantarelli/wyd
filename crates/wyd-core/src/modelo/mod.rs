//! Tipos de valor do núcleo, sem regra de jogo nem IO (`C2`).
//!
//! O modelo guarda identidade, posição, componentes e o mundo determinístico. Regra de
//! classe, combate, skill, missão, cena e IA vive em [`crate::dominio`].

pub mod adicionais;
pub mod atributos;
pub mod bau;
pub mod bonus;
pub mod comercio;
pub mod gm;
pub mod id;
pub mod mundo;
pub mod nivel_item;
pub mod personagem;
pub mod posicao;
pub mod quest;
pub mod recompensa;
pub mod sessao;
pub mod skill;
pub mod sorteio;
pub mod troca;
