//! Fachada pública dos contratos por agregado.
//!
//! O SQL vive em `crate::adaptador::postgres::gateway`; esta camada mantém os
//! caminhos que o `wyd-admin` consome e não abre transação.
/// Operações de canal.
pub mod canal {
    pub use crate::adaptador::postgres::gateway::canal::*;
}
/// Operações de carteira.
pub mod carteira {
    pub use crate::adaptador::postgres::gateway::carteira::*;
}
/// Operações de conta.
pub mod conta {
    pub use crate::adaptador::postgres::gateway::conta::*;
}
/// Operações de conteúdo.
pub mod conteudo {
    pub use crate::adaptador::postgres::gateway::conteudo::*;
}
/// Operações de controle de sessão.
pub mod controle {
    pub use crate::adaptador::postgres::gateway::controle::*;
}
/// Operações de economia.
pub mod economia {
    pub use crate::adaptador::postgres::gateway::economia::*;
}
/// Operações de idempotência.
pub mod idempotencia {
    pub use crate::adaptador::postgres::gateway::idempotencia::*;
}
/// Operações de mercado.
pub mod mercado {
    pub use crate::adaptador::postgres::gateway::mercado::*;
}
/// Operações de moderação.
pub mod moderacao {
    pub use crate::adaptador::postgres::gateway::moderacao::*;
}
/// Operações de sessão do portal.
pub mod sessao_portal {
    pub use crate::adaptador::postgres::gateway::sessao_portal::*;
}
/// Contrato da entrega.
pub mod entrega {
    pub use crate::adaptador::postgres::gateway::entrega::*;
}
/// Contrato do personagem.
pub mod personagem {
    pub use crate::adaptador::postgres::gateway::personagem::*;
}
/// Contrato da sessão.
pub mod sessao {
    pub use crate::adaptador::postgres::gateway::sessao::*;
}
/// Fachada das leituras do portal.
pub mod portal;
/// Contrato da unidade de trabalho.
pub mod unidade_de_trabalho;
pub use unidade_de_trabalho::UnidadeDeTrabalho;
