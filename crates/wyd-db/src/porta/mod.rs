//! Contrato de repositório, um por agregado.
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
pub mod portal;
pub mod sessao;
pub mod sessao_portal;
pub mod unidade_de_trabalho;

pub use unidade_de_trabalho::UnidadeDeTrabalho;
