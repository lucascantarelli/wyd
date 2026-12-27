//! Casos de uso do `wyd-server`.
//!
//! Cada caso de uso orquestra regras de [`crate::dominio`] e portas de [`crate::porta`], sem
//! conhecer listener TCP, rota HTTP, driver SQL ou arquivo concreto.

pub mod autenticar_conta;
pub mod consumir_controle;
pub mod conteudo_npc;
pub mod drenar_entrega;
pub mod executar_controle;
pub mod publicar_status;
pub mod sessao_persistida;
pub mod validar_pin;
