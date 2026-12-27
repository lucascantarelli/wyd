use std::io::Write;
use std::time::Duration;

use wyd_protocol::payload::{
    CNFAccountLogin, CNFCharacterLogin, CharacterLoginFail, CreateMob, PKInfo, WirePayload,
};
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;

use crate::dominio::basemob::PK_NEUTRAL;

use super::super::testes::{abrir_login, frame_character_login, ler_resposta};
use super::suporte::{personagem, servidor};

#[test]
fn login_lista_personagens_e_selecao_entra_em_cena_pelo_fio() {
    let (bind, repo, liberacao) = servidor(vec![
        personagem(0, "Aprendiz", 31),
        personagem(3, "Caçadora", 33),
    ]);
    let (mut stream, cnf_pacote) = abrir_login(&bind);
    let cnf = CNFAccountLogin::decode_checked(&cnf_pacote).expect("CNFAccountLogin");
    assert_eq!(cnf.unknow_28, 1);
    assert_eq!(cnf.sel.name[0][..8], *b"Aprendiz");
    assert_eq!(cnf.sel.name[3][..8], *b"Ca\xe7adora");
    assert_eq!(cnf.sel.equip[3][0].index, 31, "rosto no slot 0");
    assert_eq!(cnf.sel.equip[3][1].index, 1553, "armadura no slot 1");
    assert_eq!(cnf.sel.score[3].level, 249, "250 no banco vira 249 no fio");
    assert_eq!(cnf.sel.coin[3], 500_000);

    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    let (opcode_cnf, pacote_cnf) = ler_resposta(&mut stream);
    assert_eq!(opcode_cnf, Opcode::CNFCharacterLogin.wire());
    assert_eq!(pacote_cnf.len(), CNFCharacterLogin::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([pacote_cnf[6], pacote_cnf[7]]), 30000);
    let cnf = CNFCharacterLogin::decode_checked(&pacote_cnf).expect("CNFCharacterLogin");
    assert_eq!(&cnf.mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(cnf.mob.mob_name[12], PK_NEUTRAL, "PK neutro no nome");
    assert_eq!(cnf.mob.current_score.level, 249);
    assert_eq!(cnf.slot, 3);
    assert!(cnf.client_id > 0);

    let (opcode_mob, pacote_mob) = ler_resposta(&mut stream);
    assert_eq!(opcode_mob, Opcode::CreateMob.wire());
    assert_eq!(pacote_mob.len(), CreateMob::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([pacote_mob[6], pacote_mob[7]]), 30000);
    let mob = CreateMob::decode_checked(&pacote_mob).expect("CreateMob");
    assert_eq!(mob.create_type, CreateMob::CREATE_JUST_ENTERED);
    assert_eq!(mob.mob_id, cnf.client_id);
    assert_eq!(&mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(mob.mob_name[12], PK_NEUTRAL, "PK neutro no CreateMob");
    assert_eq!(mob.level, 249);
    assert_eq!(mob.equip[0], 31);
    assert_eq!(mob.equip[1], 1553);

    let (opcode_pk, pacote_pk) = ler_resposta(&mut stream);
    assert_eq!(opcode_pk, Opcode::PKInfo.wire());
    assert_eq!(
        u16::from_le_bytes([pacote_pk[6], pacote_pk[7]]),
        cnf.client_id
    );
    let pk = PKInfo::decode_checked(&pacote_pk).expect("PKInfo");
    assert_eq!(pk.parm, PKInfo::NORMAL);

    assert_eq!(
        *repo.selecionados.lock().expect("lock"),
        vec![(11, 33)],
        "seleção persistida na sessão"
    );
    drop(stream);
    assert_eq!(
        liberacao
            .recv_timeout(Duration::from_secs(5))
            .expect("release no fim da conexão"),
        "11:Disconnect"
    );
}

#[test]
fn slot_vazio_recebe_character_login_fail_header_only() {
    let (bind, _, _) = servidor(vec![personagem(0, "Aprendiz", 31)]);
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(2, 0))
        .expect("CharacterLogin inválido");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CharacterLoginFail.wire());
    assert_eq!(pacote.len(), CharacterLoginFail::WIRE_LEN);
    assert_eq!(pacote.len(), HEADER_SIZE);
}
