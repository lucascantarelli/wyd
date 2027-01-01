//! Goldens de captura 7662 anonimizados (`tests/golden/*.json`).
//!
//! Cada JSON guarda o frame selado (`wireBytes`) e a ficha resumida. O teste
//! refaz o pipeline público: corte, desofuscação, checksum estrito, opcode
//! conhecido, decodificação do payload portado e reselagem byte-idêntica.

use std::fs;
use std::path::PathBuf;

use wyd_protocol::payload::interface::MessageChat;
use wyd_protocol::{
    decode_in_place, encode_in_place, inspect, split_frame, verify_checksum, AccountLogin,
    AccountSecure, Action, CNFAccountLogin, CNFCharacterLogin, ChangeCity, CharacterLogin,
    ChecksumPolicy, CreateMob, DBCNFServerChange, MessagePanel, MessageWhisper, Opcode, PKInfo,
    ReqShopList, ReqTeleport, SendItem, ShopList, UpdateEtc, UpdateScore, WirePayload, HEADER_SIZE,
};

fn extract_bytes(json: &str, key: &str) -> Vec<u8> {
    let needle = format!("\"{key}\": [");
    let start = json
        .find(&needle)
        .unwrap_or_else(|| panic!("golden tem {key}"))
        + needle.len();
    let end = json[start..]
        .find(']')
        .unwrap_or_else(|| panic!("{key} terminado"));
    json[start..start + end]
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u8>().expect("byte 0..=255"))
        .collect()
}

fn extract_number(json: &str, key: &str) -> u16 {
    let needle = format!("\"{key}\": ");
    let start = json
        .find(&needle)
        .unwrap_or_else(|| panic!("golden tem {key}"))
        + needle.len();
    let digits: String = json[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse::<u16>().expect("numero do golden")
}

#[test]
fn goldens_de_captura_anonimizados_decodificam() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("tests/golden legivel")
        .map(|entry| entry.expect("entrada legivel").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 21, "21 goldens de captura aceitos");

    for path in files {
        let json = fs::read_to_string(&path).expect("golden legivel");
        let wire = extract_bytes(&json, "wireBytes");
        let opcode_wire = extract_number(&json, "opcode_wire");
        let tamanho = extract_number(&json, "tamanho") as usize;

        let (header, len) = split_frame(&wire).expect("enquadramento valido");
        assert_eq!(len, wire.len(), "{}: frame exato", path.display());
        assert_eq!(header.size as usize, tamanho, "{}: tamanho", path.display());

        let mut clear = wire.clone();
        let computed = decode_in_place(&mut clear).expect("desofuscacao valida");
        verify_checksum(computed, header.checksum, ChecksumPolicy::Strict)
            .expect("checksum estrito confere");

        let (clear_header, clear_len) = split_frame(&clear).expect("corte no claro");
        assert_eq!(
            clear_len,
            clear.len(),
            "{}: frame claro exato",
            path.display()
        );
        assert_eq!(
            clear_header.message_type,
            opcode_wire,
            "{}: opcode no claro",
            path.display()
        );
        let frame = inspect(&clear).expect("opcode conhecido");
        assert_eq!(frame.opcode.wire(), opcode_wire);

        let decoded = match frame.opcode {
            Opcode::Ping => header.size as usize == HEADER_SIZE,
            Opcode::CharacterLogin => CharacterLogin::decode_client(&clear).is_ok(),
            Opcode::AccountLogin => AccountLogin::decode(&clear).is_ok(),
            Opcode::AccountSecure => AccountSecure::decode(&clear).is_ok(),
            Opcode::CNFAccountLogin => CNFAccountLogin::decode(&clear).is_ok(),
            Opcode::CNFCharacterLogin => CNFCharacterLogin::decode(&clear).is_ok(),
            Opcode::ChangeCity => ChangeCity::decode(&clear).is_ok(),
            Opcode::Action => Action::decode(&clear).is_ok(),
            Opcode::ReqTeleport => ReqTeleport::decode(&clear).is_ok(),
            Opcode::CreateMob => CreateMob::decode(&clear).is_ok(),
            Opcode::PKInfo => PKInfo::decode(&clear).is_ok(),
            Opcode::RemoveMob => wyd_protocol::RemoveMob::decode(&clear).is_ok(),
            Opcode::MessagePanel => MessagePanel::decode(&clear).is_ok(),
            Opcode::MessageChat => MessageChat::decode(&clear).is_ok(),
            Opcode::MessageWhisper => MessageWhisper::decode(&clear).is_ok(),
            Opcode::DBCNFServerChange => DBCNFServerChange::decode(&clear).is_ok(),
            Opcode::UpdateEtc => UpdateEtc::decode(&clear).is_ok(),
            Opcode::UpdateScore => UpdateScore::decode(&clear).is_ok(),
            Opcode::SendItem => SendItem::decode(&clear).is_ok(),
            Opcode::ShopList => ShopList::decode(&clear).is_ok(),
            Opcode::REQShopList => ReqShopList::decode(&clear).is_ok(),
            _ => false,
        };
        assert!(decoded, "{}: payload portado decodifica", path.display());

        let mut resealed = clear.clone();
        encode_in_place(&mut resealed, header.key_word).expect("reselagem valida");
        assert_eq!(
            resealed,
            wire,
            "{}: reselagem clara -> selada byte-identica",
            path.display()
        );
    }
}
