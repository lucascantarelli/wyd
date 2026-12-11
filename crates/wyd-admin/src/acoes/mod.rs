//! Um executor por ação do contrato C4.
//!
//! `moderacao` (ADM-04), `carteira` (ADM-05), `canal` (ADM-06), `economia`
//! (ADM-07), `controle` (ADM-08) e `mercado` (ADM-10) são as ações entregues.
//! `conteudo` é a leitura pública do gateway (`G1`).
//! As demais continuam reservas do plano (`planejamento-0.1.0/wyd-admin/`) e
//! ganham código com a página dona aceita.

pub mod canal;
pub mod carteira;
pub mod conta;
pub mod conteudo;
pub mod controle;
pub mod economia;
pub mod mercado;
pub mod moderacao;
