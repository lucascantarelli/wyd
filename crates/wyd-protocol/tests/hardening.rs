//! Contratos de endurecimento do codec (sub-issues PROTO-HARD-08..15).
//!
//! Só API pública: cada teste prova um limite que bytes de rede podem atingir.

#[path = "common/mod.rs"]
mod common;

use common::sealed_packet;
use wyd_protocol::{
    decode_in_place, encode_in_place, fixed_string, is_ported, ported_opcodes, split_frame,
    split_frame_exact, write_fixed_string, Action, ChecksumPolicy, Header, Opcode, PayloadError,
    ProtocolError, WirePayload, HEADER_SIZE, MAX_MESSAGE_SIZE,
};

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

fn clear_action_frame() -> Vec<u8> {
    let mut wire = sealed_packet(&action(), 3, 4, 7);
    decode_in_place(&mut wire).expect("frame selado válido");
    wire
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
    assert_eq!(ported.len(), 23, "layouts portados atuais");
    assert!(ported.contains(&Opcode::AccountLogin));
    assert!(ported.contains(&Opcode::Action));
    assert!(is_ported(Opcode::AccountLogin));
    assert!(!is_ported(Opcode::Trade));
}

#[test]
fn decode_checked_requires_matching_opcode_and_size() {
    let clear = clear_action_frame();
    assert_eq!(
        Action::decode_checked(&clear).expect("opcode e tamanho corretos"),
        action()
    );

    let mut wrong_opcode = clear.clone();
    wrong_opcode[4..6].copy_from_slice(&Opcode::MessagePanel.wire().to_le_bytes());
    assert_eq!(
        Action::decode_checked(&wrong_opcode),
        Err(ProtocolError::Payload(PayloadError::WrongOpcode {
            expected: Opcode::Action,
            got: Opcode::MessagePanel.wire(),
        }))
    );

    let mut wrong_size = clear[..HEADER_SIZE].to_vec();
    wrong_size[..2].copy_from_slice(&(HEADER_SIZE as u16).to_le_bytes());
    assert_eq!(
        Action::decode_checked(&wrong_size),
        Err(ProtocolError::Payload(PayloadError::BadLength {
            expected: Action::WIRE_LEN,
            got: HEADER_SIZE,
        }))
    );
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
        let _ = wyd_protocol::inspect(prefix);
        let _ = Action::decode(prefix);
        let mut copy = prefix.to_vec();
        let _ = decode_in_place(&mut copy);
    }
}

#[test]
fn every_valid_size_is_handled_without_panic() {
    for size in HEADER_SIZE..=MAX_MESSAGE_SIZE {
        let mut buf = vec![0u8; size];
        Header {
            size: size as u16,
            key_word: 0,
            checksum: 0,
            message_type: Opcode::Action.wire(),
            id: 1,
            client_tick: 1,
        }
        .encode(&mut buf)
        .expect("cabeçalho cabe");

        let _ = split_frame(&buf);
        let _ = split_frame_exact(&buf);
        let _ = wyd_protocol::inspect(&buf);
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
                size: size as u16,
                key_word,
                checksum: 0,
                message_type: Opcode::Action.wire(),
                id: 9,
                client_tick: 11,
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
