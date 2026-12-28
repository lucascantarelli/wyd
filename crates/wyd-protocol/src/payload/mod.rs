//! Payloads tipados do protocolo CPSock (round-trip encode/decode).
//!
//! Cada struct representa o pacote **inteiro** (o `HEADER` de 12 bytes continua no
//! início), mas apenas o corpo é lido/escrito — o cabeçalho é responsabilidade de
//! [`Header`](crate::modelo::Header). Offsets e tamanhos vêm do
//! `wyd-docs/docs/sistemas/wyd-protocol/referencia/contrato-do-codec.md` §1 e
//! de `arquitetura/componentes.md`; o golden por família ainda não existe.
//!
//! O contrato comum (erro, `WirePayload`, campo little-endian, string fixa e a
//! macro de layout) mora em `crate::quadro::campos` e é exposto por
//! [`crate::quadro::validacao`] e reexportado aqui para os consumidores dos
//! tipos de payload. Este módulo guarda apenas os tipos, os reexports e o
//! índice de tamanhos portados.
//!
//! Regras de segurança do parser:
//! - nada de `unwrap`/`panic` em bytes de rede: toda entrada é validada por
//!   [`PayloadError::BadLength`] antes de qualquer leitura;
//! - somente layouts **documentados** viram tipo aqui. Pacote com layout
//!   UNVERIFIED (ex.: `MSG_Trade`) fica de fora até a captura real (CLIENT-02);
//! - strings do protocolo são `char[N]` em bytes crus — nada de UTF-8 assumido.

pub use crate::quadro::validacao::{
    fixed_string, nul_trimmed, write_fixed_string, PayloadError, WireField, WirePayload,
};

pub mod autenticacao;
pub mod bau;
pub mod cena;
pub mod combate;
pub mod comercio;
pub mod criacao;
pub mod entrada_em_cena;
pub mod estado_etc;
pub mod estado_hpmp;
pub mod estado_personagem;
pub mod estado_score;
pub mod interface;
pub mod inventario;
pub mod motion;
pub mod movimento;
pub mod personagem;
pub mod quest;
pub mod restart;
pub mod selecao;
pub mod teleporte;
pub mod troca_de_canal;

pub use autenticacao::{AccountLogin, AccountSecure};
pub use bau::{Deposit, UpdateCargoCoin, Withdraw};
pub use cena::{CreateMob, PKInfo, RemoveMob};
pub use combate::{Attack, AttackFull, AttackOne, AttackTwo, TargetDamage};
pub use comercio::{Buy, ReqShopList, Sell, ShopList};
pub use criacao::{CNFDeleteCharacter, CNFNewCharacter, DeleteCharacterFail, NewCharacterFail};
pub use entrada_em_cena::CNFCharacterLogin;
pub use estado_etc::UpdateEtc;
pub use estado_hpmp::SetHpMp;
pub use estado_personagem::StructMob;
pub use estado_score::UpdateScore;
pub use interface::{MessageChat, MessagePanel, UpdateWeather};
pub use inventario::{ApplyBonus, SendItem, TradingItem, UseItem};
pub use motion::Motion;
pub use movimento::Action;
pub use personagem::{CharacterLogin, CreateCharacter, DeleteCharacter, StructItem, StructScore};
pub use quest::Quest;
pub use restart::Restart;
pub use selecao::{CNFAccountLogin, CharacterLoginFail, SelChar};
pub use teleporte::{ChangeCity, ReqTeleport};
pub use troca_de_canal::{DBCNFServerChange, MessageWhisper};

/// Exige layout documentado para o opcode (etapa payload do pipeline).
///
/// `Unported` nunca vira parse: é o gate contra layout UNVERIFIED.
pub fn require_ported(opcode: crate::modelo::Opcode) -> Result<usize, PayloadError> {
    declared_len(opcode).ok_or(PayloadError::Unported { opcode })
}

/// `true` quando o opcode já tem um tipo de payload implementado.
#[must_use]
pub fn is_ported(opcode: crate::modelo::Opcode) -> bool {
    declared_len(opcode).is_some()
}

/// Itera os opcodes com layout portado, derivados de [`declared_len`].
pub fn ported_opcodes() -> impl Iterator<Item = crate::modelo::Opcode> + 'static {
    crate::modelo::Opcode::ALL
        .iter()
        .copied()
        .filter(|opcode| declared_len(*opcode).is_some())
}

/// Tamanho documentado do pacote, quando o layout já foi portado para um tipo.
///
/// `None` = layout ainda não documentado/UNVERIFIED (vai para a CLIENT-02).
#[must_use]
pub fn declared_len(opcode: crate::modelo::Opcode) -> Option<usize> {
    use crate::modelo::Opcode;
    match opcode {
        Opcode::AccountLogin => Some(AccountLogin::WIRE_LEN),
        Opcode::CNFAccountLogin => Some(CNFAccountLogin::WIRE_LEN),
        Opcode::CNFCharacterLogin => Some(CNFCharacterLogin::WIRE_LEN),
        Opcode::CharacterLoginFail => Some(CharacterLoginFail::WIRE_LEN),
        Opcode::ReqTeleport => Some(ReqTeleport::WIRE_LEN),
        Opcode::ChangeCity => Some(ChangeCity::WIRE_LEN),
        Opcode::CreateCharacter => Some(CreateCharacter::WIRE_LEN),
        Opcode::DeleteCharacter => Some(DeleteCharacter::WIRE_LEN),
        Opcode::CNFNewCharacter => Some(CNFNewCharacter::WIRE_LEN),
        Opcode::CNFDeleteCharacter => Some(CNFDeleteCharacter::WIRE_LEN),
        Opcode::NewCharacterFail => Some(NewCharacterFail::WIRE_LEN),
        Opcode::DeleteCharacterFail => Some(DeleteCharacterFail::WIRE_LEN),
        Opcode::CharacterLogin => Some(CharacterLogin::WIRE_LEN),
        Opcode::Action => Some(Action::WIRE_LEN),
        Opcode::Motion => Some(Motion::WIRE_LEN),
        Opcode::UseItem => Some(UseItem::WIRE_LEN),
        Opcode::Quest => Some(Quest::WIRE_LEN),
        Opcode::TradingItem => Some(TradingItem::WIRE_LEN),
        Opcode::Buy => Some(Buy::WIRE_LEN),
        Opcode::Sell => Some(Sell::WIRE_LEN),
        Opcode::ShopList => Some(ShopList::WIRE_LEN),
        Opcode::REQShopList => Some(ReqShopList::WIRE_LEN),
        Opcode::ApplyBonus => Some(ApplyBonus::WIRE_LEN),
        Opcode::SendItem => Some(SendItem::WIRE_LEN),
        Opcode::AccountSecure => Some(AccountSecure::WIRE_LEN),
        Opcode::MessagePanel => Some(MessagePanel::WIRE_LEN),
        Opcode::MessageChat => Some(MessageChat::WIRE_LEN),
        Opcode::MessageWhisper => Some(MessageWhisper::WIRE_LEN),
        Opcode::DBCNFServerChange => Some(DBCNFServerChange::WIRE_LEN),
        Opcode::UpdateWeather => Some(UpdateWeather::WIRE_LEN),
        Opcode::UpdateEtc => Some(UpdateEtc::WIRE_LEN),
        Opcode::UpdateScore => Some(UpdateScore::WIRE_LEN),
        Opcode::SetHpMp => Some(SetHpMp::WIRE_LEN),
        Opcode::UpdateCargoCoin => Some(UpdateCargoCoin::WIRE_LEN),
        Opcode::Deposit => Some(Deposit::WIRE_LEN),
        Opcode::Withdraw => Some(Withdraw::WIRE_LEN),
        Opcode::Attack => Some(AttackFull::WIRE_LEN),
        Opcode::AttackOne => Some(AttackOne::WIRE_LEN),
        Opcode::AttackTwo => Some(AttackTwo::WIRE_LEN),
        Opcode::CreateMob => Some(CreateMob::WIRE_LEN),
        Opcode::RemoveMob => Some(RemoveMob::WIRE_LEN),
        Opcode::PKInfo => Some(PKInfo::WIRE_LEN),
        Opcode::Restart => Some(Restart::WIRE_LEN),
        _ => None,
    }
}

/// Codifica em `T::WIRE_LEN` bytes e decodifica de volta (uso dos testes de domínio).
#[cfg(test)]
pub(crate) fn round_trip<T>(value: T) -> T
where
    T: WirePayload + PartialEq + core::fmt::Debug,
{
    let mut buf = vec![0u8; T::WIRE_LEN];
    value
        .encode_into(&mut buf)
        .expect("encode com tamanho correto");
    T::decode(&buf).expect("decode do que acabou de ser codificado")
}

#[cfg(test)]
mod tests {
    use super::autenticacao::AccountLogin;
    use super::movimento::Action;
    use super::*;

    #[test]
    fn wrong_length_is_rejected_without_panic() {
        for len in [0usize, 11, 12, 115, 117, 8192] {
            let buf = vec![0u8; len];
            assert!(AccountLogin::decode(&buf).is_err());
        }
        let action = Action {
            pos_x: 0,
            pos_y: 0,
            effect: 0,
            speed: 0,
            route: [0u8; 24],
            target_x: 0,
            target_y: 0,
        };
        let mut too_long = vec![0u8; Action::WIRE_LEN + 1];
        assert!(action.encode_into(&mut too_long).is_err());
        let mut too_short = vec![0u8; Action::WIRE_LEN - 1];
        assert!(action.encode_into(&mut too_short).is_err());
    }

    #[test]
    fn require_ported_rejects_unverified_layout() {
        assert_eq!(require_ported(crate::Opcode::AccountLogin), Ok(116));
        assert_eq!(
            require_ported(crate::Opcode::Trade),
            Err(PayloadError::Unported {
                opcode: crate::Opcode::Trade
            })
        );
    }

    #[test]
    fn declared_len_covers_every_portable_message() {
        use crate::Opcode;
        assert_eq!(declared_len(Opcode::AccountLogin), Some(116));
        assert_eq!(declared_len(Opcode::Attack), Some(164));
        assert_eq!(declared_len(Opcode::AttackOne), Some(68));
        assert_eq!(declared_len(Opcode::AttackTwo), Some(76));
        assert_eq!(declared_len(Opcode::MessagePanel), Some(140));
        assert_eq!(declared_len(Opcode::MessageChat), Some(140));
        assert_eq!(declared_len(Opcode::MessageWhisper), Some(160));
        assert_eq!(declared_len(Opcode::DBCNFServerChange), Some(80));
        assert_eq!(declared_len(Opcode::CNFAccountLogin), Some(2008));
        assert_eq!(declared_len(Opcode::CNFCharacterLogin), Some(1832));
        assert_eq!(declared_len(Opcode::CharacterLoginFail), Some(12));
        assert_eq!(declared_len(Opcode::ReqTeleport), Some(16));
        assert_eq!(declared_len(Opcode::ChangeCity), Some(16));
        assert_eq!(declared_len(Opcode::Restart), Some(12));
        assert_eq!(declared_len(Opcode::Motion), Some(20));
        assert_eq!(declared_len(Opcode::UpdateScore), Some(152));
        assert_eq!(declared_len(Opcode::SetHpMp), Some(28));
        assert_eq!(declared_len(Opcode::UpdateCargoCoin), Some(57));
        assert_eq!(declared_len(Opcode::War), None);
    }

    #[test]
    fn nul_trimmed_stops_at_first_zero() {
        assert_eq!(nul_trimmed(b"abc\0def"), b"abc");
        assert_eq!(nul_trimmed(b"abcdef"), b"abcdef");
        assert!(nul_trimmed(b"\0abc").is_empty());
    }
}
