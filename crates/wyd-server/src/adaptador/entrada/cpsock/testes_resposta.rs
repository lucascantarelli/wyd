use super::resposta;
use super::resposta_selecao::{cnf_personagem, corpo_cnf, create_mob};
use wyd_core::modelo::id::{AccountId, CharacterId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::{CNFAccountLogin, CreateMob, WirePayload};
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;

fn personagem(slot: i16, nome: &str) -> PersonagemResumo {
    let mut p = PersonagemResumo {
        character_id: CharacterId::novo(33),
        account_id: AccountId::novo(7),
        slot,
        name: nome.to_owned(),
        class: 3,
        level: 250,
        exp: 6_250_000,
        coin: 500_000,
        hp: 31_100,
        mp: 10_050,
        hp_max: 31_100,
        mp_max: 10_050,
        ..PersonagemResumo::default()
    };
    p.current_score.level = 250;
    p.current_score.max_hp = 31_100;
    p.current_score.max_mp = 10_050;
    p.current_score.hp = 31_100;
    p.current_score.mp = 10_050;
    p.current_score.strength = 72;
    p.current_score.intelligence = 60;
    p.current_score.dexterity = 135;
    p.current_score.constitution = 93;
    p.equip[0].index = 1553;
    p
}

#[test]
fn corpo_cnf_tem_o_layout_medido_e_selchar_preenchido() {
    let corpo = corpo_cnf("teste01", &[personagem(3, "Caçadora")]).expect("corpo");
    assert_eq!(corpo.len(), resposta::CORPO_CNF);
    assert_eq!(&corpo[16..20], &1u32.to_le_bytes(), "Unknow_28 = 1");
    assert_eq!(
        &corpo[20 + 16 + 3 * 16..20 + 16 + 3 * 16 + 8],
        b"Ca\xe7adora"
    );
    assert_eq!(&corpo[1888..1895], b"teste01");
    assert_eq!(&corpo[1895..1904], &[0u8; 9], "resto do campo de 16 B");
    assert_eq!(corpo[1916..], [0u8; 80]);
    let mut full = vec![0u8; CNFAccountLogin::WIRE_LEN];
    full[HEADER_SIZE..].copy_from_slice(&corpo);
    let packet = CNFAccountLogin::decode(&full).expect("decodifica corpo");
    assert_eq!(packet.sel.name[3][..8], *b"Ca\xe7adora");
    assert_eq!(packet.sel.coin[3], 500_000);
    assert_eq!(packet.sel.equip[3][0].index, 1553);
}

#[test]
fn personagem_em_cena_tem_nome_cp1252_e_create_type_2() {
    let p = personagem(3, "Caçadora");
    let cnf = cnf_personagem(&p, 3, 11).expect("cnf");
    assert_eq!(&cnf.mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(cnf.slot, 3);
    assert_eq!(cnf.client_id, 11);
    assert_eq!(cnf.mob.equip[0].index, 1553);
    let mob = create_mob(&p, 11).expect("create mob");
    assert_eq!(mob.create_type, CreateMob::CREATE_JUST_ENTERED);
    assert_eq!(mob.mob_id, 11);
    assert_eq!(&mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(mob.equip[0], 1553);
}

#[test]
fn corpo_cnf_trunca_o_nome_no_campo_de_16() {
    let corpo = corpo_cnf("conta_com_nome_longo", &[]).expect("corpo");
    assert_eq!(&corpo[1888..1904], b"conta_com_nome_l");
    assert_eq!(corpo.len(), resposta::CORPO_CNF);
}

#[test]
fn registro_da_recusa_aponta_para_o_texto_do_cliente() {
    assert!(resposta::REGISTRO_DA_RECUSA.starts_with("12"));
    assert_eq!(Opcode::AlreadyPlaying.wire(), 0x011c);
    assert_eq!(Opcode::StillPlaying.wire(), 0x011d);
}
