//! Integração ponta a ponta (só API pública): pacote → fio → pacote.
//!
//! Cobre todo payload portado + header + ofuscação + checksum + rejeições.

#[path = "../comum/mod.rs"]
mod comum;

use comum::{open_packet, sealed_packet};
use wyd_protocol::payload::comercio::MAX_SHOPLIST;
use wyd_protocol::payload::{
    CNFDeleteCharacter, CNFNewCharacter, CreateMob, MessageChat, PKInfo, Quest, RemoveMob, SelChar,
};
use wyd_protocol::{
    decode_in_place, encode_in_place, split_frame, validate_size, verify_checksum, AccountLogin,
    AccountSecure, Action, ApplyBonus, AttackFull, AttackOne, AttackTwo, Buy, CharacterLogin,
    ChecksumPolicy, CreateCharacter, DeleteCharacter, Header, MessagePanel, Motion, Opcode,
    ReqShopList, Sell, SendItem, SetHpMp, ShopList, TargetDamage, TradingItem, UpdateWeather,
    UseItem, WirePayload,
};

fn account_login_sample() -> AccountLogin {
    let mut account_name = [0u8; 16];
    account_name[..4].copy_from_slice(b"test");
    AccountLogin {
        account_password: [1u8; 12],
        account_name,
        zero: [0u8; 52],
        client_version: 12_000,
        db_need_save: 1,
        adapter_name: [11, 22, 33, 44],
    }
}

/// Sela o payload, reabre pelo fio e exige ida e volta idêntica.
fn confere_ida_e_volta<T>(payload: &T, id: u16, key_word: u8)
where
    T: WirePayload + PartialEq + core::fmt::Debug,
{
    let mut wire = sealed_packet(payload, id, u32::from(id), key_word);
    let (header, lido): (Header, T) = open_packet(&mut wire);
    assert_eq!(header.id, id);
    assert_eq!(&lido, payload);
}

#[test]
fn full_packet_compose_matches_wire_layout() {
    let login = account_login_sample();
    let mut packet = vec![0u8; AccountLogin::WIRE_LEN];
    Header {
        size: AccountLogin::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: AccountLogin::OPCODE.wire(),
        id: 1,
        client_tick: 1,
    }
    .encode(&mut packet)
    .expect("cabeçalho");
    login.encode_into(&mut packet).expect("corpo");

    let (header, len) = split_frame(&packet).expect("frame válido");
    assert_eq!(len, AccountLogin::WIRE_LEN);
    assert_eq!(header.message_type, Opcode::AccountLogin.wire());

    let checksum = encode_in_place(&mut packet, 123).expect("ofuscação");
    assert_eq!(packet[3], checksum);
    let decoded_checksum = decode_in_place(&mut packet).expect("desofuscação");
    assert_eq!(decoded_checksum, checksum);

    let decoded = AccountLogin::decode(&packet).expect("payload");
    assert_eq!(decoded, login);
}

#[test]
fn every_ported_payload_survives_the_wire() {
    confere_conta_e_personagem();
    confere_comercio_e_inventario();
    confere_restantes();
    confere_paineis_e_clima();
    confere_ataques();
    confere_hp_mp();
}

fn confere_hp_mp() {
    confere_ida_e_volta(
        &SetHpMp {
            hp: 2,
            mp: 2050,
            req_hp: 2,
            req_mp: 2050,
        },
        26,
        63,
    );
    confere_ida_e_volta(
        &Motion {
            motion: 14,
            parm: 3,
            not_used: 0,
        },
        27,
        64,
    );
}

fn confere_conta_e_personagem() {
    confere_ida_e_volta(&account_login_sample(), 1, 7);
    confere_ida_e_volta(
        &AccountSecure {
            numeric_token: [1, 2, 3, 4, 5, 6],
            unknown: [0u8; 10],
            change_numeric: 1,
        },
        2,
        45,
    );
    confere_ida_e_volta(
        &CreateCharacter {
            slot: 2,
            mob_name: *b"Kae\0\0\0\0\0\0\0\0\0\0\0\0\0",
            mob_class: 3,
        },
        3,
        77,
    );
    confere_ida_e_volta(
        &DeleteCharacter {
            slot: 1,
            mob_name: *b"Kae\0\0\0\0\0\0\0\0\0\0\0\0\0",
            password: [9u8; 12],
        },
        4,
        1,
    );
    let mut sel = SelChar::default();
    sel.spx[0] = 2096;
    sel.name[0][..3].copy_from_slice(b"Kae");
    sel.score[0].level = 1;
    sel.equip[0][0].index = 31;
    confere_ida_e_volta(&CNFNewCharacter { sel }, 24, 61);
    confere_ida_e_volta(&CNFDeleteCharacter { sel }, 25, 62);
    confere_ida_e_volta(&CharacterLogin { slot: 3, force: 1 }, 5, 128);
    confere_ida_e_volta(
        &Action {
            pos_x: 100,
            pos_y: -200,
            effect: 1,
            speed: 4,
            route: [5u8; 24],
            target_x: 150,
            target_y: -260,
        },
        6,
        255,
    );
}

fn confere_comercio_e_inventario() {
    confere_ida_e_volta(
        &UseItem {
            sour_type: 1,
            sour_pos: 2,
            dest_type: 3,
            dest_pos: 4,
            grid_x: 5,
            grid_y: 6,
            warp_id: 7,
        },
        7,
        0,
    );
    confere_ida_e_volta(
        &TradingItem {
            dest_place: 1,
            dest_slot: 2,
            src_place: 3,
            src_slot: 4,
            warp_id: 99,
        },
        8,
        9,
    );
    confere_ida_e_volta(
        &Buy {
            target_id: 12,
            target_inven_pos: -1,
            my_inven_pos: 7,
            coin: 5000,
        },
        9,
        42,
    );
    confere_ida_e_volta(
        &Sell {
            target_id: 12,
            my_type: 2,
            my_pos: 8,
        },
        10,
        43,
    );
    confere_ida_e_volta(
        &ApplyBonus {
            bonus_type: 0,
            detail: 3,
            target_id: 55,
        },
        11,
        44,
    );

    let mut items = [[0u8; 8]; MAX_SHOPLIST];
    items[0] = [0x2f, 0x00, 43, 37, 0, 0, 0, 0];
    confere_ida_e_volta(
        &ShopList {
            shop_type: 0,
            items,
            tax: 0,
        },
        12,
        18,
    );
    confere_ida_e_volta(
        &ReqShopList {
            target: 4784,
            unk: 0,
        },
        13,
        53,
    );
    confere_ida_e_volta(
        &SendItem {
            inv_type: 1,
            slot: 3,
            item: [0x2f, 0x0d, 43, 37, 0, 0, 0, 0],
        },
        14,
        54,
    );
}

fn confere_restantes() {
    confere_ida_e_volta(
        &Quest {
            npc_index: 1042,
            confirm: 1,
        },
        15,
        17,
    );

    let mut texto = [0u8; 128];
    texto[..3].copy_from_slice(b"/cp");
    confere_ida_e_volta(&MessageChat { text: texto }, 16, 21);

    let mut mob_name = [0u8; 16];
    mob_name[..7].copy_from_slice(b"Ciclope");
    confere_ida_e_volta(
        &CreateMob {
            pos_x: 100,
            pos_y: 200,
            mob_id: 1001,
            mob_name,
            equip: [0; 16],
            affect: [0; 32],
            guild: 7,
            guild_member_type: 3,
            unknow: [0; 3],
            level: 171,
            ac: 40,
            damage: 55,
            merchant: 1,
            attack_run: 82,
            direction: 3,
            chaos_rate: 0,
            max_hp: 15_000,
            max_mp: 0,
            hp: 15_000,
            mp: 0,
            strength: 10,
            intelligence: 11,
            dexterity: 12,
            constitution: 13,
            create_type: CreateMob::CREATE_JUST_ENTERED,
            anct_code: [0; 16],
            tab: [0; 26],
            hold: 0,
        },
        17,
        22,
    );
    confere_ida_e_volta(
        &RemoveMob {
            remove_type: RemoveMob::DEATH,
        },
        18,
        23,
    );
    confere_ida_e_volta(&PKInfo { parm: PKInfo::PK }, 35, 60);
}

fn confere_paineis_e_clima() {
    let mut panel_text = [0u8; 128];
    panel_text[..5].copy_from_slice(b"hello");
    confere_ida_e_volta(&MessagePanel { text: panel_text }, 19, 46);
    confere_ida_e_volta(&UpdateWeather { current_weather: 3 }, 20, 47);
}

fn confere_ataques() {
    let full = AttackFull {
        unk_1: [1, 2, 3, 4],
        current_hp: 500,
        unk_2: [5, 6, 7, 8],
        current_exp: 9_000_000,
        unk_0: -1,
        pos_x: 100,
        pos_y: 200,
        target_x: 110,
        target_y: 210,
        attacker_id: 7,
        progress: 3,
        motion: 1,
        skill_parm: 2,
        double_critical: 1,
        flag_local: 0,
        rsv: 0,
        current_mp: 300,
        skill_index: 42,
        req_mp: 10,
        dam: std::array::from_fn(|index| TargetDamage {
            target_id: index as i32 + 1,
            damage: 100 + index as i32,
        }),
    };
    confere_ida_e_volta(&full, 21, 48);

    let one = AttackOne {
        unk_1: [0; 4],
        current_hp: 0,
        unk_2: [0; 4],
        current_exp: 0,
        unk_0: 0,
        pos_x: 0,
        pos_y: 0,
        target_x: 0,
        target_y: 0,
        attacker_id: 0,
        progress: 0,
        motion: 0,
        skill_parm: 0,
        double_critical: 0,
        flag_local: 0,
        rsv: 0,
        current_mp: 0,
        skill_index: 0,
        req_mp: 0,
        dam: [TargetDamage {
            target_id: 9,
            damage: 77,
        }],
    };
    confere_ida_e_volta(&one, 22, 49);

    let two = AttackTwo {
        unk_1: [0; 4],
        current_hp: 0,
        unk_2: [0; 4],
        current_exp: 0,
        unk_0: 0,
        pos_x: 0,
        pos_y: 0,
        target_x: 0,
        target_y: 0,
        attacker_id: 0,
        progress: 0,
        motion: 0,
        skill_parm: 0,
        double_critical: 0,
        flag_local: 0,
        rsv: 0,
        current_mp: 0,
        skill_index: 0,
        req_mp: 0,
        dam: [
            TargetDamage {
                target_id: 9,
                damage: 77,
            },
            TargetDamage {
                target_id: 10,
                damage: 88,
            },
        ],
    };
    confere_ida_e_volta(&two, 23, 50);
}

#[test]
fn modulos_em_portugues_sobrevivem_ao_fio() {
    use wyd_protocol::payload::autenticacao::AccountLogin as LoginDeConta;
    use wyd_protocol::payload::personagem::CreateCharacter as CriarPersonagem;

    let login: LoginDeConta = account_login_sample();
    confere_ida_e_volta(&login, 30, 99);
    let criar = CriarPersonagem {
        slot: 2,
        mob_name: *b"Kae\0\0\0\0\0\0\0\0\0\0\0\0\0",
        mob_class: 3,
    };
    confere_ida_e_volta(&criar, 31, 100);
}

#[test]
fn tabelas_geradas_em_gerado_alimentam_o_fio() {
    use wyd_protocol::gerado::{opcodes, palavras};

    assert_eq!(opcodes::Opcode::ALL.len(), 198);
    assert_eq!(palavras::KEY_TABLE.len(), 512);
    let login = account_login_sample();
    for key_word in [0u8, palavras::KEY_TABLE[0], 255] {
        let mut wire = sealed_packet(&login, 7, 42, key_word);
        let (header, decoded): (Header, AccountLogin) = open_packet(&mut wire);
        assert_eq!(header.message_type, opcodes::Opcode::AccountLogin.wire());
        assert_eq!(decoded, login);
    }
    for opcode in [
        opcodes::Opcode::AccountLogin,
        opcodes::Opcode::Action,
        opcodes::Opcode::BATTLEWOTE,
    ] {
        assert_eq!(opcodes::Opcode::from_wire(opcode.wire()), Some(opcode));
    }
}

#[test]
fn tampered_checksum_fails_strict_checksum() {
    // O checksum do CPSock é soma(cifrado) − soma(claro): cada byte contribui
    // com ±f(trans), ou seja, ele é função da chave, não do conteúdo. Adulterar
    // o CheckSum declarado no HEADER diverge do calculado; Strict recusa e
    // Tolerant aceita.
    let mut wire = sealed_packet(&account_login_sample(), 1, 1, 7);
    wire[3] ^= 0xFF;
    let computed = decode_in_place(&mut wire).expect("formato ainda válido");
    let (header, _) = split_frame(&wire).expect("enquadramento pós-decode");
    assert_eq!(header.checksum, 0xFF ^ sealed_checksum());
    assert!(verify_checksum(computed, header.checksum, ChecksumPolicy::Strict).is_err());
    assert!(verify_checksum(computed, header.checksum, ChecksumPolicy::Tolerant).is_ok());
}

fn sealed_checksum() -> u8 {
    let wire = sealed_packet(&account_login_sample(), 1, 1, 7);
    wire[3]
}

#[test]
fn invalid_sizes_and_unknown_opcodes_are_rejected() {
    assert!(validate_size(11).is_err());
    assert!(validate_size(8193).is_err());
    assert!(split_frame(&[0u8; 11]).is_err());
    assert_eq!(Opcode::from_wire(0xFFFF), None);
    assert!(AccountLogin::decode(&[0u8; 115]).is_err());
}
