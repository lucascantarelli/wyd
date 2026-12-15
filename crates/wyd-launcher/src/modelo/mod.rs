//! Modelo de dados do launcher — tipos puros, sem acesso a arquivo, rede ou processo.
//!
//! Cada tipo aqui é o vocabulário compartilhado entre o domínio e os adaptadores. As regras
//! que operam sobre estes tipos vivem em [`crate::dominio`]; os módulos de topo continuam
//! reexportando os mesmos caminhos públicos até as fases `L3`/`L4`.

pub mod canal;
pub mod configuracao;
pub mod manifesto;
pub mod patch;
