//! Operações do gateway que antes viviam em `porta`.
//!
//! A fachada `crate::porta` reexporta estes módulos; o SQL e as transações
//! ficam confinados ao adaptador.

pub mod canal;
pub mod carteira;
pub mod conta;
pub mod conteudo;
pub mod controle;
pub mod economia;
pub mod entrega;
pub mod idempotencia;
pub mod mercado;
pub mod moderacao;
pub mod personagem;
pub mod salvar_personagem;
pub mod sessao;
pub mod sessao_portal;
