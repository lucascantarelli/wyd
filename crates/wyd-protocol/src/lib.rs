//! Contratos de wire do WYD (CPSock): cabeçalho, opcodes, payloads tipados e
//! a ofuscação do legado.
//!
//! Tudo aqui é derivado de fonte canônica verificável:
//! - `wyd-docs/docs/sistemas/wyd-protocol/referencia/contrato-do-codec.md`
//!   (superfície, limites e o que ainda não é fato);
//! - `crates/wyd-protocol/src/gerado/opcodes.rs` (198 constantes `_MSG_*`, tabelas congeladas; fonte histórica Basedef.h v7662);
//! - `crates/wyd-protocol/src/gerado/palavras.rs` (tabela `pKeyWord[512]`).
//!
//! Árvore normativa em `wyd-docs/docs/sistemas/wyd-protocol/arquitetura/componentes.md`.
//!
//! Regras do crate (Hot Path):
//! - nenhum `panic`/`unwrap` em bytes vindos da rede — erros tipados;
//! - layout é contrato: offsets explícitos, little-endian, sem `repr(Rust)`;
//! - o que não está documentado **não é inventado**: fica marcado UNVERIFIED e
//!   fora dos tipos até a captura real (CLIENT-02).

#![deny(missing_docs)]

pub mod codec;
pub mod erro;
pub mod gerado;
pub mod modelo;
pub mod payload;
pub mod quadro;
pub mod wire;

pub use codec::{
    check_checksum, decode_in_place, encode_in_place, verify_checksum, ChecksumOutcome,
    ChecksumPolicy, TransformError, KEYWORD_OFFSET,
};
pub use erro::{ErrorClass, ProtocolError};
pub use modelo::{
    Flow, Header, HeaderError, Opcode, APP_VERSION, FLAG_CLIENT2GAME, FLAG_DB2GAME, FLAG_DB2NP,
    FLAG_GAME2CLIENT, FLAG_GAME2DB, FLAG_NEW, FLAG_NP2DB, HEADER_SIZE, INITCODE, MAX_MESSAGE_SIZE,
    MIN_MESSAGE_SIZE, SKIPCHECKTICK,
};
pub use payload::{
    declared_len, is_ported, ported_opcodes, require_ported, AccountLogin, AccountSecure, Action,
    ApplyBonus, Attack, AttackFull, AttackOne, AttackTwo, Buy, CNFAccountLogin, CNFCharacterLogin,
    CNFDeleteCharacter, CNFNewCharacter, ChangeCity, CharacterLogin, CharacterLoginFail,
    CreateCharacter, CreateMob, DBCNFServerChange, DeleteCharacter, DeleteCharacterFail, Deposit,
    MessagePanel, MessageWhisper, Motion, NewCharacterFail, PKInfo, RemoveMob, ReqShopList,
    ReqTeleport, Restart, SelChar, Sell, SendItem, SetHpMp, ShopList, StructItem, StructMob,
    StructScore, TargetDamage, TradingItem, UpdateCargoCoin, UpdateEtc, UpdateScore, UpdateWeather,
    UseItem, Withdraw,
};
pub use quadro::{
    fixed_string, inspect, inspect_exact, nul_trimmed, split_frame, split_frame_exact,
    validate_size, write_fixed_string, write_frame, FrameBuffer, FrameError, PayloadError,
    ValidFrame, WireField, WirePayload,
};

/// Versão de cliente esperada pelo servidor (medida em 2026-11-04: o cliente 7662 envia 12000).
pub const PROTOCOL_VERSION: u16 = 12_000;

/// Pacote autoritativo de cena (barra de EXP/HP só atualiza com este ID).
pub const ESCENE_FIELD: u16 = 30_000;

/// Retorna `true` quando o pacote é autoritativo de cena.
#[must_use]
pub fn is_authoritative_scene(id: u16) -> bool {
    id == ESCENE_FIELD
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_is_authoritative_only_for_escene_field() {
        assert!(is_authoritative_scene(ESCENE_FIELD));
        assert!(!is_authoritative_scene(0));
        assert_eq!(PROTOCOL_VERSION, 12_000);
    }

    #[test]
    fn opcode_catalog_covers_every_legacy_constant() {
        assert_eq!(
            Opcode::ALL.len(),
            198,
            "Basedef.h tem 198 constantes _MSG_*"
        );

        let mut wires: Vec<u16> = Opcode::ALL.iter().map(|op| op.wire()).collect();
        wires.sort_unstable();
        wires.dedup();
        assert_eq!(
            wires.len(),
            Opcode::ALL.len(),
            "nenhum valor de fio duplicado na tabela"
        );
    }

    #[test]
    fn opcode_wire_values_match_basedef() {
        assert_eq!(Opcode::AccountLogin.wire(), 525); // 0x020D
        assert_eq!(Opcode::AccountLogin.const_name(), "_MSG_AccountLogin");
        assert_eq!(Opcode::CharacterLogin.wire(), 531);
        assert_eq!(Opcode::Attack.wire(), 871);
        assert_eq!(Opcode::AttackOne.wire(), 925);
        assert_eq!(Opcode::AttackTwo.wire(), 926);
        assert_eq!(Opcode::MessagePanel.wire(), 257);
        assert_eq!(Opcode::Ping.wire(), 928);
        assert_eq!(Opcode::AccountSecure.wire(), 4062); // 0x0FDE
        assert_eq!(Opcode::DBAccountLogin.wire(), 2051); // 0x0803
        assert_eq!(Opcode::NPReqIDPASS.wire(), 4097); // 0x1001
        assert_eq!(
            Opcode::from_wire(0x020D).map(Opcode::const_name),
            Some("_MSG_AccountLogin")
        );
    }

    #[test]
    fn opcode_lookup_round_trips_for_every_entry() {
        for opcode in Opcode::ALL {
            let resolved = Opcode::from_wire(opcode.wire());
            assert_eq!(
                resolved.map(Opcode::wire),
                Some(opcode.wire()),
                "from_wire deve resolver o valor de fio de {:?}",
                opcode.const_name()
            );
        }
        assert_eq!(Opcode::from_wire(0xFFFF), None);
    }

    #[test]
    fn flows_reflect_direction_flags() {
        assert!(Opcode::AccountLogin.flows().contains(&Flow::Client2Game));
        assert!(Opcode::MessagePanel.flows().contains(&Flow::Game2Client));
        assert!(Opcode::DBAccountLogin.flows().contains(&Flow::Game2Db));
        assert!(Opcode::ExpMsgPanel.flows().is_empty());
    }

    /// DIV-02/AUD-02: o `Basedef.h` marca `CreateItem` como C→S, mas o dispatcher de recebimento
    /// do 7662 compara `0x026e` (`0x495dc5 cmp edx,0x26e` → `call 0x486c25`). A direção é S→C e o
    /// **valor de fio não muda** — o cliente casa o `Type` congelado, não o bit de direção.
    #[test]
    fn create_item_e_recebido_pelo_cliente_com_o_mesmo_valor_de_fio() {
        assert_eq!(Opcode::CreateItem.wire(), 0x026e);
        assert_eq!(Opcode::CreateItem.flows(), &[Flow::Game2Client]);
        assert_eq!(Opcode::CreateItem.const_name(), "_MSG_CreateItem");
    }
}

/// Códigos de motivo dos pacotes de recusa (`*Fail`), no trailer opcional de 1 byte.
///
/// Compatibilidade: o pacote antigo é só cabeçalho (12 B); o novo é cabeçalho + 1 B. Quem
/// ignora o trailer continua lendo o opcode normalmente, e quem o lê sem o byte cai em
/// [`motivo::CodigoRecusa::Desconhecido`] (0). Nunca muda o caminho de sucesso.
pub mod motivo {
    /// Motivo enviado imediatamente após o `HEADER` do pacote de recusa.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(u8)]
    pub enum CodigoRecusa {
        /// Pacote sem trailer (cliente/servidor antigo) ou motivo não catalogado.
        Desconhecido = 0,
        /// Conta/senha ou versão de cliente recusada.
        Senha = 1,
        /// PIN numérico não confere.
        PinIncorreto = 2,
        /// PIN bloqueado por excesso de tentativas (lockout).
        PinBloqueado = 3,
        /// Corpo de `_MSG_CharacterLogin` inválido (tamanho/payload).
        SelecaoInvalida = 4,
        /// Slot vazio, personagem inexistente ou já em uso.
        PersonagemIndisponivel = 5,
        /// Conta já tem sessão ativa em outro canal (cerca de sessão).
        ContaEmUso = 6,
        /// Zona/canal sem capacidade de entrada no momento.
        ZonaIndisponivel = 7,
    }

    impl CodigoRecusa {
        /// Lê o byte do trailer; ausente/desconhecido vira [`Self::Desconhecido`].
        #[must_use]
        pub fn from_byte(byte: Option<u8>) -> Self {
            match byte {
                Some(1) => Self::Senha,
                Some(2) => Self::PinIncorreto,
                Some(3) => Self::PinBloqueado,
                Some(4) => Self::SelecaoInvalida,
                Some(5) => Self::PersonagemIndisponivel,
                Some(6) => Self::ContaEmUso,
                Some(7) => Self::ZonaIndisponivel,
                _ => Self::Desconhecido,
            }
        }

        /// Byte gravado no trailer.
        #[must_use]
        pub const fn byte(self) -> u8 {
            self as u8
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn cada_causa_tem_codigo_proprio_e_o_ausente_cai_em_desconhecido() {
            let codigos = [
                CodigoRecusa::Senha,
                CodigoRecusa::PinIncorreto,
                CodigoRecusa::PinBloqueado,
                CodigoRecusa::SelecaoInvalida,
                CodigoRecusa::PersonagemIndisponivel,
                CodigoRecusa::ContaEmUso,
                CodigoRecusa::ZonaIndisponivel,
            ];
            let mut vistos = std::collections::BTreeSet::new();
            for codigo in codigos {
                assert_ne!(codigo.byte(), 0);
                assert!(vistos.insert(codigo.byte()), "código repetido: {codigo:?}");
                assert_eq!(CodigoRecusa::from_byte(Some(codigo.byte())), codigo);
            }
            assert_eq!(CodigoRecusa::from_byte(None), CodigoRecusa::Desconhecido);
            assert_eq!(
                CodigoRecusa::from_byte(Some(99)),
                CodigoRecusa::Desconhecido
            );
        }
    }
}
