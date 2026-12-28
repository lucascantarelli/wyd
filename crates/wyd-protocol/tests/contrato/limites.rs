//! Contratos de limite do codec e dos payloads portados.
//!
//! Só API pública: cada teste prova um limite que bytes de rede podem atingir.

#[path = "../comum/mod.rs"]
mod comum;

use comum::sealed_packet;
use wyd_protocol::payload::{
    CreateMob, DBCNFServerChange, MessageChat, MessageWhisper, Motion, PKInfo, Quest, RemoveMob,
};
use wyd_protocol::{
    decode_in_place, encode_in_place, fixed_string, inspect, inspect_exact, is_ported,
    ported_opcodes, split_frame, split_frame_exact, validate_size, write_fixed_string,
    AccountLogin, AccountSecure, Action, ApplyBonus, AttackFull, AttackOne, AttackTwo, Buy,
    CNFAccountLogin, CNFCharacterLogin, CNFDeleteCharacter, CNFNewCharacter, ChangeCity,
    CharacterLogin, CharacterLoginFail, ChecksumPolicy, CreateCharacter, DeleteCharacter,
    DeleteCharacterFail, Deposit, FrameError, Header, HeaderError, MessagePanel, NewCharacterFail,
    Opcode, PayloadError, ProtocolError, ReqShopList, ReqTeleport, Restart, Sell, SendItem,
    SetHpMp, ShopList, TradingItem, TransformError, UpdateCargoCoin, UpdateEtc, UpdateScore,
    UpdateWeather, UseItem, WirePayload, Withdraw, HEADER_SIZE, MAX_MESSAGE_SIZE,
};

const SIZES_ABSURDOS: [u16; 4] = [0, 11, 8193, u16::MAX];

fn cabecalho(size: u16, message_type: u16) -> Header {
    Header {
        size,
        key_word: 0,
        checksum: 0,
        message_type,
        id: 1,
        client_tick: 1,
    }
}

fn action() -> Action {
    let mut route = [0u8; 24];
    route[..3].copy_from_slice(&[1, 2, 3]);
    Action {
        pos_x: 100,
        pos_y: -200,
        effect: 1,
        speed: 4,
        route,
        target_x: 150,
        target_y: -260,
    }
}

fn contrato_de_erro_do_payload<T: WirePayload>() -> u16 {
    let mut frame = vec![0u8; T::WIRE_LEN];
    cabecalho(T::WIRE_LEN as u16, T::OPCODE.wire())
        .encode(&mut frame)
        .expect("cabeçalho cabe no frame");
    let valor = T::decode_checked(&frame).expect("opcode e tamanho corretos");

    assert!(matches!(
        T::decode(&frame[..T::WIRE_LEN - 1]),
        Err(PayloadError::BadLength { expected, got })
            if expected == T::WIRE_LEN && got == T::WIRE_LEN - 1
    ));
    let mut curto = vec![0u8; T::WIRE_LEN - 1];
    assert!(matches!(
        valor.encode_into(&mut curto),
        Err(PayloadError::BadLength { expected, got })
            if expected == T::WIRE_LEN && got == T::WIRE_LEN - 1
    ));
    let mut longo = vec![0u8; T::WIRE_LEN + 1];
    assert!(matches!(
        valor.encode_into(&mut longo),
        Err(PayloadError::BadLength { expected, got })
            if expected == T::WIRE_LEN && got == T::WIRE_LEN + 1
    ));

    let outro = if T::OPCODE == Opcode::Action {
        Opcode::MessagePanel
    } else {
        Opcode::Action
    };
    let mut errado = frame.clone();
    errado[4..6].copy_from_slice(&outro.wire().to_le_bytes());
    assert!(matches!(
        T::decode_checked(&errado),
        Err(ProtocolError::Payload(PayloadError::WrongOpcode { expected, got }))
            if expected == T::OPCODE && got == outro.wire()
    ));

    let (mut tamanho_errado, tamanho) = if T::WIRE_LEN == HEADER_SIZE {
        let mut maior = vec![0u8; HEADER_SIZE + 1];
        maior[..HEADER_SIZE].copy_from_slice(&frame);
        (maior, HEADER_SIZE + 1)
    } else {
        (frame.clone(), HEADER_SIZE)
    };
    tamanho_errado[..2].copy_from_slice(&(tamanho as u16).to_le_bytes());
    assert!(matches!(
        T::decode_checked(&tamanho_errado),
        Err(ProtocolError::Payload(PayloadError::BadLength { expected, got }))
            if expected == T::WIRE_LEN && got == tamanho
    ));

    if T::WIRE_LEN == HEADER_SIZE {
        assert!(matches!(
            T::decode_checked(&frame[..HEADER_SIZE - 1]),
            Err(ProtocolError::Header(HeaderError::BufferTooShort { needed, got }))
                if needed == HEADER_SIZE && got == HEADER_SIZE - 1
        ));
    } else {
        assert!(matches!(
            T::decode_checked(&frame[..T::WIRE_LEN - 1]),
            Err(ProtocolError::Header(HeaderError::FrameIncomplete {
                declared,
                available
            })) if declared == T::WIRE_LEN && available == T::WIRE_LEN - 1
        ));
    }

    T::OPCODE.wire()
}

#[test]
fn every_ported_payload_rejects_truncation_size_and_wrong_opcode() {
    let mut cobertos = vec![
        contrato_de_erro_do_payload::<AccountLogin>(),
        contrato_de_erro_do_payload::<CNFAccountLogin>(),
        contrato_de_erro_do_payload::<CNFCharacterLogin>(),
        contrato_de_erro_do_payload::<CharacterLoginFail>(),
        contrato_de_erro_do_payload::<ReqTeleport>(),
        contrato_de_erro_do_payload::<ChangeCity>(),
        contrato_de_erro_do_payload::<AccountSecure>(),
        contrato_de_erro_do_payload::<CreateCharacter>(),
        contrato_de_erro_do_payload::<DeleteCharacter>(),
        contrato_de_erro_do_payload::<CNFNewCharacter>(),
        contrato_de_erro_do_payload::<CNFDeleteCharacter>(),
        contrato_de_erro_do_payload::<NewCharacterFail>(),
        contrato_de_erro_do_payload::<DeleteCharacterFail>(),
        contrato_de_erro_do_payload::<CharacterLogin>(),
        contrato_de_erro_do_payload::<Action>(),
        contrato_de_erro_do_payload::<Motion>(),
        contrato_de_erro_do_payload::<UseItem>(),
        contrato_de_erro_do_payload::<Quest>(),
        contrato_de_erro_do_payload::<TradingItem>(),
        contrato_de_erro_do_payload::<Buy>(),
        contrato_de_erro_do_payload::<Sell>(),
        contrato_de_erro_do_payload::<ShopList>(),
        contrato_de_erro_do_payload::<ReqShopList>(),
        contrato_de_erro_do_payload::<ApplyBonus>(),
        contrato_de_erro_do_payload::<SendItem>(),
        contrato_de_erro_do_payload::<MessagePanel>(),
        contrato_de_erro_do_payload::<MessageChat>(),
        contrato_de_erro_do_payload::<MessageWhisper>(),
        contrato_de_erro_do_payload::<DBCNFServerChange>(),
        contrato_de_erro_do_payload::<UpdateWeather>(),
        contrato_de_erro_do_payload::<UpdateEtc>(),
        contrato_de_erro_do_payload::<UpdateScore>(),
        contrato_de_erro_do_payload::<SetHpMp>(),
        contrato_de_erro_do_payload::<UpdateCargoCoin>(),
        contrato_de_erro_do_payload::<Deposit>(),
        contrato_de_erro_do_payload::<Withdraw>(),
        contrato_de_erro_do_payload::<AttackFull>(),
        contrato_de_erro_do_payload::<AttackOne>(),
        contrato_de_erro_do_payload::<AttackTwo>(),
        contrato_de_erro_do_payload::<CreateMob>(),
        contrato_de_erro_do_payload::<RemoveMob>(),
        contrato_de_erro_do_payload::<PKInfo>(),
        contrato_de_erro_do_payload::<Restart>(),
    ];
    let mut portados: Vec<u16> = ported_opcodes().map(Opcode::wire).collect();
    cobertos.sort_unstable();
    portados.sort_unstable();
    assert_eq!(cobertos, portados, "cada payload portado tem caso de erro");
}

#[test]
fn max_frame_size_is_accepted_and_absurd_sizes_are_rejected() {
    assert_eq!(validate_size(MAX_MESSAGE_SIZE as u16), Ok(MAX_MESSAGE_SIZE));
    let mut max = vec![0u8; MAX_MESSAGE_SIZE];
    cabecalho(MAX_MESSAGE_SIZE as u16, Opcode::Action.wire())
        .encode(&mut max)
        .expect("cabeçalho cabe no frame máximo");
    let (header, len) = split_frame(&max).expect("Size 8192 é aceito");
    assert_eq!(len, MAX_MESSAGE_SIZE);
    assert_eq!(usize::from(header.size), MAX_MESSAGE_SIZE);
    assert_eq!(
        split_frame_exact(&max).expect("frame exato").1,
        MAX_MESSAGE_SIZE
    );
    assert_eq!(
        inspect(&max).expect("opcode conhecido").opcode,
        Opcode::Action
    );
    assert_eq!(
        inspect_exact(&max).expect("frame exato conhecido").opcode,
        Opcode::Action
    );

    for size in SIZES_ABSURDOS {
        let erro = FrameError::SizeOutOfRange {
            size: usize::from(size),
        };
        assert_eq!(validate_size(size), Err(erro));
        let mut buf = [0u8; HEADER_SIZE];
        cabecalho(size, Opcode::Action.wire())
            .encode(&mut buf)
            .expect("cabeçalho cabe em 12 bytes");
        assert_eq!(split_frame(&buf), Err(erro));
        assert_eq!(split_frame_exact(&buf), Err(erro));
        assert_eq!(inspect(&buf), Err(ProtocolError::Frame(erro)));
    }
}

#[test]
fn codec_rejects_invalid_size_and_truncated_frame() {
    for size in SIZES_ABSURDOS {
        let mut buf = [0u8; HEADER_SIZE];
        cabecalho(size, Opcode::Action.wire())
            .encode(&mut buf)
            .expect("cabeçalho cabe");
        let erro = TransformError::InvalidSize { size };
        assert_eq!(decode_in_place(&mut buf), Err(erro));
        assert_eq!(encode_in_place(&mut buf, 3), Err(erro));
    }

    let erro_curto = TransformError::BufferTooShort {
        needed: HEADER_SIZE,
        got: HEADER_SIZE - 1,
    };
    let mut curto = [0u8; HEADER_SIZE - 1];
    assert_eq!(decode_in_place(&mut curto), Err(erro_curto));
    assert_eq!(encode_in_place(&mut curto, 3), Err(erro_curto));

    let mut frame = sealed_packet(&action(), 5, 5, 7);
    frame.pop();
    let erro = TransformError::LengthMismatch {
        declared: Action::WIRE_LEN,
        got: Action::WIRE_LEN - 1,
    };
    assert_eq!(decode_in_place(&mut frame), Err(erro));
    assert_eq!(encode_in_place(&mut frame, 7), Err(erro));
}

#[test]
fn opcode_all_has_no_duplicate_or_unresolved_entry() {
    for opcode in Opcode::ALL {
        assert_eq!(
            Opcode::from_wire(opcode.wire()),
            Some(*opcode),
            "from_wire deve resolver {:?}",
            opcode.const_name()
        );
        assert!(opcode.const_name().starts_with("_MSG_"));
        if !matches!(*opcode, Opcode::ExpMsgPanel | Opcode::BATTLEWOTE) {
            assert!(
                !opcode.flows().is_empty(),
                "{} sem direção declarada",
                opcode.const_name()
            );
        }
    }
}

#[test]
fn ported_opcodes_are_exactly_the_implemented_layouts() {
    let ported: Vec<_> = ported_opcodes().collect();
    assert_eq!(ported.len(), 43, "layouts portados atuais");
    assert!(ported.contains(&Opcode::AccountLogin));
    assert!(ported.contains(&Opcode::CNFAccountLogin));
    assert!(ported.contains(&Opcode::CNFCharacterLogin));
    assert!(ported.contains(&Opcode::CharacterLoginFail));
    assert!(ported.contains(&Opcode::ReqTeleport));
    assert!(ported.contains(&Opcode::Restart));
    assert!(ported.contains(&Opcode::ChangeCity));
    assert!(ported.contains(&Opcode::Action));
    assert!(ported.contains(&Opcode::MessageWhisper));
    assert!(ported.contains(&Opcode::DBCNFServerChange));
    assert!(ported.contains(&Opcode::PKInfo));
    assert!(ported.contains(&Opcode::Motion));
    assert!(ported.contains(&Opcode::UpdateEtc));
    assert!(ported.contains(&Opcode::UpdateScore));
    assert!(ported.contains(&Opcode::SetHpMp));
    assert!(ported.contains(&Opcode::UpdateCargoCoin));
    assert!(ported.contains(&Opcode::Deposit));
    assert!(ported.contains(&Opcode::Withdraw));
    assert!(is_ported(Opcode::AccountLogin));
    assert!(!is_ported(Opcode::Trade));
}

#[test]
fn fixed_string_pads_and_refuses_overflow_without_touching_destination() {
    let mut out = [0xAAu8; 16];
    write_fixed_string(&mut out, b"abc").expect("cabe");
    assert_eq!(&out[..4], b"abc\0");
    assert_eq!(&out[4..], &[0u8; 12]);

    let before = out;
    assert_eq!(
        write_fixed_string(&mut out, &[7u8; 17]),
        Err(PayloadError::StringTooLong { max: 16, got: 17 })
    );
    assert_eq!(out, before, "erro não pode copiar parcialmente");

    assert_eq!(
        fixed_string::<4>(b"xy").expect("cabe em 4"),
        [b'x', b'y', 0, 0]
    );
}

#[test]
fn checksum_policy_preserves_the_observable_result() {
    assert_eq!(
        wyd_protocol::check_checksum(0xAB, 0xAB, ChecksumPolicy::Tolerant),
        Ok(wyd_protocol::ChecksumOutcome::Match)
    );
    assert_eq!(
        wyd_protocol::check_checksum(0xAB, 0xAC, ChecksumPolicy::Tolerant),
        Ok(wyd_protocol::ChecksumOutcome::Mismatch {
            computed: 0xAB,
            declared: 0xAC,
        })
    );
}

#[test]
fn no_prefix_of_a_valid_frame_panics() {
    let sealed = sealed_packet(&action(), 1, 1, 7);
    for end in 0..=sealed.len() {
        let prefix = &sealed[..end];
        let _ = Header::decode(prefix);
        let _ = Header::decode_checked(prefix);
        let _ = split_frame(prefix);
        let _ = split_frame_exact(prefix);
        let _ = inspect(prefix);
        let _ = Action::decode(prefix);
        let mut copy = prefix.to_vec();
        let _ = decode_in_place(&mut copy);
    }
}

#[test]
fn every_valid_size_is_handled_without_panic() {
    for size in HEADER_SIZE..=MAX_MESSAGE_SIZE {
        let mut buf = vec![0u8; size];
        cabecalho(size as u16, Opcode::Action.wire())
            .encode(&mut buf)
            .expect("cabeçalho cabe");

        let _ = split_frame(&buf);
        let _ = split_frame_exact(&buf);
        let _ = inspect(&buf);
        let _ = Action::decode(&buf);
        let mut copy = buf.clone();
        let _ = decode_in_place(&mut copy);
    }
}

#[test]
fn every_key_word_round_trips_for_small_bodies() {
    for key_word in 0..=u8::MAX {
        for body_len in 0..=64 {
            let size = HEADER_SIZE + body_len;
            let mut buf = vec![0u8; size];
            Header {
                key_word,
                id: 9,
                client_tick: 11,
                ..cabecalho(size as u16, Opcode::Action.wire())
            }
            .encode(&mut buf)
            .expect("cabeçalho cabe");
            for (index, slot) in buf[HEADER_SIZE..].iter_mut().enumerate() {
                *slot = (index as u8).wrapping_mul(37).wrapping_add(key_word);
            }
            let plain_body = buf[HEADER_SIZE..].to_vec();

            let checksum = encode_in_place(&mut buf, key_word).expect("ofuscação");
            assert_eq!(buf[2], key_word);
            assert_eq!(buf[3], checksum);
            assert_eq!(
                decode_in_place(&mut buf).expect("desofuscação"),
                checksum,
                "key_word {key_word}, body_len {body_len}"
            );
            assert_eq!(&buf[HEADER_SIZE..], &plain_body[..]);
        }
    }
}
