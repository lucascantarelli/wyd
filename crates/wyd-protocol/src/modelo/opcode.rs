//! Catálogo de `Type`: `Opcode`, direção (`Flow`) e lookup.
//!
//! Todo o conteúdo é CONGELADO (tabelas versionadas; fonte histórica Basedef.h v7662).
//! O gerador histórico está em `deprecated/tools/protocol/gen-protocol.mjs`, fora do
//! que é versionado; a fonte canônica vive em [`crate::wire::generated::opcode_table`] e
//! aqui só há re-export com documentação.

pub use crate::wire::generated::opcode_table::{
    Flow, Opcode, FLAG_CLIENT2GAME, FLAG_DB2GAME, FLAG_DB2NP, FLAG_GAME2CLIENT, FLAG_GAME2DB,
    FLAG_NEW, FLAG_NP2DB,
};

impl Opcode {
    /// `true` quando a tabela gerada declara esta direção para o opcode.
    #[must_use]
    pub fn accepts(self, flow: Flow) -> bool {
        self.flows().contains(&flow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_the_declared_direction() {
        assert!(Opcode::AccountLogin.accepts(Flow::Client2Game));
        assert!(!Opcode::AccountLogin.accepts(Flow::Game2Client));
        assert!(Opcode::MessagePanel.accepts(Flow::Game2Client));
    }

    #[test]
    fn bidirectional_opcode_accepts_both_sides() {
        assert!(Opcode::MessageChat.accepts(Flow::Game2Client));
        assert!(Opcode::MessageChat.accepts(Flow::Client2Game));
        assert!(!Opcode::MessageChat.accepts(Flow::Game2Db));
    }
}
