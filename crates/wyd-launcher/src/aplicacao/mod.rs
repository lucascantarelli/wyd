//! Casos de uso do launcher — orquestram domínio e portas sem abrir socket, arquivo ou processo.
//!
//! Cada caso de uso recebe suas dependências por trait:
//! [`crate::porta::arquivo::Arquivo`], [`crate::porta::fonte_http::Fonte`] e
//! [`crate::porta::processo::Processo`]. Hash e integridade são regras puras do domínio.

pub mod abrir_jogo;
pub mod aplicar_atualizacao;
mod enderecos_locais;
pub mod preparar_configuracao;
pub mod sincronizar_canais;
pub mod verificar_manifesto;
