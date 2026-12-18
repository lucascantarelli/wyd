//! Tabelas geradas — nunca editar à mão.
//!
//! Ficam isoladas nesta pasta desde a `P4` do plano de camadas; só recebem saída de
//! gerador e não contêm regra escrita à mão.
//!
//! - **Gerador:** comando `wyd-protocol-gerar` (`src/bin/gerar/`), versão `7662`,
//!   com entrada versionada em `entrada/7662/opcodes.tsv` e `entrada/7662/palavras.txt`.
//! - **Gerar:** `cargo run -p wyd-protocol --bin wyd-protocol-gerar`.
//! - **Verificar diff:** `cargo run -p wyd-protocol --bin wyd-protocol-gerar -- --verificar`;
//!   o teste versionado é `cargo test -p wyd-protocol --all-targets`, que executa o
//!   diff e a integridade das tabelas em `tests/contrato/gerado.rs`.
//! - **Histórico:** o gerador antigo `deprecated/tools/protocol/gen-protocol.mjs`
//!   ficou fora desta árvore; a tabela foi congelada a partir de Basedef.h/CPSock.cpp v7662.
//!
//! As tabelas são congeladas (`LPRT-16`, `Q20`) e a cobertura deve ficar fora do
//! denominador com `--ignore-filename-regex 'gerado'`.

pub mod opcodes;
pub mod palavras;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabelas_geradas_mantem_tamanho_e_valores_congelados() {
        assert_eq!(opcodes::Opcode::ALL.len(), 198);
        assert_eq!(palavras::KEY_TABLE.len(), 512);
        assert_eq!(opcodes::Opcode::AccountLogin.wire(), 0x020d);
        assert_eq!(opcodes::Opcode::BATTLEWOTE.wire(), 0x5001);
        assert_eq!(&palavras::KEY_TABLE[..2], &[0x84, 0x87]);
        assert_eq!(palavras::KEY_TABLE[511], 0x19);
    }
}
