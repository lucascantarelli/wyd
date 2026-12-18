use super::resposta;
use super::resposta_selecao::{cnf_personagem, corpo_cnf, create_mob};
use super::testes_selecao::personagem;
use wyd_protocol::payload::{CNFAccountLogin, CreateMob, WirePayload};
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;

#[test]
fn corpo_cnf_tem_o_layout_medido_e_selchar_preenchido() {
    let corpo = corpo_cnf("teste01", &[personagem(3, "Caçadora", 33)]).expect("corpo");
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
    let p = personagem(3, "Caçadora", 33);
    let cnf = cnf_personagem(&p, 3, 11).expect("cnf");
    assert_eq!(&cnf.mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(cnf.slot, 3);
    assert_eq!(cnf.client_id, 11);
    assert_eq!(cnf.mob.equip[0].index, 1553);
    assert_eq!(cnf.mob.current_score.hp, 31_100);
    let mob = create_mob(&p, 11).expect("create mob");
    assert_eq!(mob.create_type, CreateMob::CREATE_JUST_ENTERED);
    assert_eq!(mob.mob_id, 11);
    assert_eq!(&mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(mob.equip[0], 1553);
    assert_eq!(mob.max_hp, 31_100);
}

#[test]
fn corpo_cnf_trunca_o_nome_no_campo_de_16_em_cp1252() {
    let corpo = corpo_cnf("AçãoAçãoAçãoAçãoX", &[]).expect("corpo");
    assert_eq!(
        &corpo[1888..1904],
        b"A\xe7\xe3oA\xe7\xe3oA\xe7\xe3oA\xe7\xe3o"
    );
    assert_eq!(corpo.len(), resposta::CORPO_CNF);
}

#[test]
fn respostas_de_selecao_recusam_nome_fora_do_cp1252_ou_longo() {
    let fora = personagem(3, "名前", 33);
    let erro = corpo_cnf("teste01", std::slice::from_ref(&fora)).expect_err("cnf");
    assert!(
        matches!(
            erro,
            super::Erro::Frame(ref motivo)
                if motivo.starts_with("CP1252:") && motivo.contains("fora do CP1252")
        ),
        "cnf: {erro:?}"
    );
    let erro = cnf_personagem(&fora, 3, 11).expect_err("cnf personagem");
    assert!(
        matches!(erro, super::Erro::Frame(ref motivo) if motivo.starts_with("CP1252:")),
        "cnf personagem: {erro:?}"
    );
    let erro = create_mob(&fora, 11).expect_err("create mob");
    assert!(
        matches!(erro, super::Erro::Frame(ref motivo) if motivo.starts_with("CP1252:")),
        "create mob: {erro:?}"
    );
    let erro = corpo_cnf("名前", &[]).expect_err("conta");
    assert!(
        matches!(erro, super::Erro::Frame(ref motivo) if motivo.starts_with("CP1252:")),
        "conta: {erro:?}"
    );

    let longo = personagem(3, "PersonagemNomeLongo", 33);
    let erro = cnf_personagem(&longo, 3, 11).expect_err("cnf longo");
    assert!(
        matches!(
            erro,
            super::Erro::Frame(ref motivo)
                if motivo.contains("CP1252:") && motivo.contains("não cabe no campo de 16")
        ),
        "cnf longo: {erro:?}"
    );
    let erro = create_mob(&longo, 11).expect_err("create mob longo");
    assert!(
        matches!(
            erro,
            super::Erro::Frame(ref motivo)
                if motivo.contains("CP1252:") && motivo.contains("não cabe no campo de 16")
        ),
        "create mob longo: {erro:?}"
    );
}

#[test]
fn registro_da_recusa_aponta_para_o_texto_do_cliente() {
    assert!(resposta::REGISTRO_DA_RECUSA.starts_with("12"));
    assert_eq!(Opcode::AlreadyPlaying.wire(), 0x011c);
    assert_eq!(Opcode::StillPlaying.wire(), 0x011d);
}
