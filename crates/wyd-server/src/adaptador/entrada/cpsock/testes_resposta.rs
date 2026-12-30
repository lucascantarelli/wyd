use super::resposta;
use super::resposta_score::update_score_de;
use super::resposta_selecao::{
    cnf_personagem, corpo_cnf, create_mob, score_corrente, selchar_de_personagens,
};
use super::testes_selecao::personagem;
use crate::dominio::basemob::PK_NEUTRAL;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_protocol::payload::{CNFAccountLogin, CreateMob, WirePayload};
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;

#[test]
fn update_score_usa_nivel_0_based_e_merchant_da_classe_como_a_selecao() {
    let mut personagem = personagem(3, "Caçadora", 33);
    personagem.level = 6;
    personagem.class = 2;
    personagem.current_score.merchant = 0;

    let score = update_score_de(&personagem);

    assert_eq!(score.level, 5, "nível 6 do banco sai 0-based no fio");
    assert_eq!(
        score.merchant, 16,
        "merchant derivado da classe, como na seleção"
    );
}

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
    assert_eq!(packet.sel.equip[3][0].index, 31);
    assert_eq!(packet.sel.equip[3][1].index, 1553);
    assert_eq!(packet.sel.score[3].level, 249);
}

#[test]
fn personagem_legado_sem_posicao_usa_ponto_inicial_do_mapa() {
    let legado = personagem(0, "Aprendiz", 31);
    assert_eq!(
        (legado.pos_x, legado.pos_y, legado.recall_x, legado.recall_y),
        (0, 0, 0, 0)
    );
    let sel = selchar_de_personagens(std::slice::from_ref(&legado)).expect("selchar legado");
    assert_eq!((sel.spx[0], sel.spy[0]), (2096, 2096));
    let cnf = cnf_personagem(&legado, 0, 11).expect("cnf legado");
    assert_eq!((cnf.pos_x, cnf.pos_y), (2096, 2096));
    assert_eq!((cnf.mob.spx, cnf.mob.spy), (2096, 2096));
    assert_eq!((cnf.pos_x >> 7, cnf.pos_y >> 7), (16, 16));
    let mob = create_mob(&legado, 11).expect("create mob legado");
    assert_eq!((mob.pos_x, mob.pos_y), (2096, 2096));

    let mut retorno = legado.clone();
    retorno.recall_x = 2110;
    retorno.recall_y = 2046;
    let cnf = cnf_personagem(&retorno, 0, 11).expect("cnf retorno");
    assert_eq!((cnf.pos_x, cnf.pos_y), (2110, 2046));

    let mut salvo = retorno.clone();
    salvo.pos_x = 321;
    salvo.pos_y = 654;
    let cnf = cnf_personagem(&salvo, 0, 11).expect("cnf salvo");
    assert_eq!((cnf.pos_x, cnf.pos_y), (321, 654));
}

#[test]
fn personagem_em_cena_tem_nome_cp1252_e_create_type_2() {
    let p = personagem(3, "Caçadora", 33);
    let cnf = cnf_personagem(&p, 3, 11).expect("cnf");
    assert_eq!(&cnf.mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(cnf.slot, 3);
    assert_eq!(cnf.client_id, 11);
    assert_eq!(cnf.mob.equip[0].index, 31);
    assert_eq!(cnf.mob.equip[1].index, 1553);
    assert_eq!(cnf.mob.current_score.hp, 31_100);
    let mob = create_mob(&p, 11).expect("create mob");
    assert_eq!(mob.create_type, CreateMob::CREATE_JUST_ENTERED);
    assert_eq!(mob.mob_id, 11);
    assert_eq!(&mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(mob.equip[0], 31);
    assert_eq!(mob.equip[1], 1553);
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
    let erro = corpo_cnf("teste01", std::slice::from_ref(&longo)).expect_err("selchar longo");
    assert!(
        matches!(
            erro,
            super::Erro::Frame(ref motivo)
                if motivo.contains("CP1252:") && motivo.contains("não cabe no campo de 12")
        ),
        "selchar longo: {erro:?}"
    );
    let erro = cnf_personagem(&longo, 3, 11).expect_err("cnf longo");
    assert!(
        matches!(
            erro,
            super::Erro::Frame(ref motivo)
                if motivo.contains("CP1252:") && motivo.contains("não cabe no campo de 12")
        ),
        "cnf longo: {erro:?}"
    );
    let erro = create_mob(&longo, 11).expect_err("create mob longo");
    assert!(
        matches!(
            erro,
            super::Erro::Frame(ref motivo)
                if motivo.contains("CP1252:") && motivo.contains("não cabe no campo de 12")
        ),
        "create mob longo: {erro:?}"
    );
}

#[test]
fn nome_de_jogador_empacota_pk_neutro_e_nivel_um_vira_zero_no_fio() {
    let mut p = personagem(0, "Aprendiz", 31);
    p.class = 0;
    p.level = 1;
    p.current_score.level = 1;
    p.base_score.level = 1;
    p.equip = [ItemResumo::VAZIO; 16];
    p.equip[0].index = 1;
    let sel = selchar_de_personagens(std::slice::from_ref(&p)).expect("selchar");
    assert_eq!(&sel.name[0][..8], b"Aprendiz");
    assert_eq!(&sel.name[0][8..], &[0u8; 8], "SELCHAR sem metadados de PK");
    assert_eq!(sel.score[0].level, 0);

    let cnf = cnf_personagem(&p, 0, 7).expect("cnf");
    assert_eq!(&cnf.mob.mob_name[..8], b"Aprendiz");
    assert_eq!(&cnf.mob.mob_name[8..12], &[0u8; 4]);
    assert_eq!(cnf.mob.mob_name[12], PK_NEUTRAL);
    assert_eq!(&cnf.mob.mob_name[13..], &[0u8; 3]);
    assert_eq!(cnf.mob.base_score.level, 0);
    assert_eq!(cnf.mob.current_score.level, 0);

    let mob = create_mob(&p, 7).expect("create mob");
    assert_eq!(&mob.mob_name[..8], b"Aprendiz");
    assert_eq!(&mob.mob_name[8..12], &[0u8; 4]);
    assert_eq!(mob.mob_name[12], PK_NEUTRAL);
    assert_eq!(&mob.mob_name[13..], &[0u8; 3]);
    assert_eq!(mob.level, 0);

    let mut doze = personagem(0, "DozeBytes123", 32);
    doze.class = 0;
    let cnf = cnf_personagem(&doze, 0, 7).expect("cnf 12 bytes");
    assert_eq!(&cnf.mob.mob_name[..12], b"DozeBytes123");
    assert_eq!(cnf.mob.mob_name[12], PK_NEUTRAL);
    let mob = create_mob(&doze, 7).expect("create 12 bytes");
    assert_eq!(&mob.mob_name[..12], b"DozeBytes123");
    assert_eq!(mob.mob_name[12], PK_NEUTRAL);
}

#[test]
fn resposta_emite_rosto_pilha_kill_mark_e_merchant_do_basemob() {
    let mut p = personagem(2, "Caçadora", 44);
    p.coin = 5_000_000;
    p.pos_x = 2096;
    p.pos_y = 2096;
    p.recall_x = 2096;
    p.recall_y = 2096;
    p.critical = 255;
    p.save_mana = 255;
    p.resist = [-11; 4];
    p.short_skill = [255; 4];
    p.equip = [ItemResumo::VAZIO; 16];
    p.equip[0] = ItemResumo {
        index: 31,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    p.carry = [ItemResumo::VAZIO; 64];
    p.carry[0] = ItemResumo {
        index: 401,
        qty: 120,
        ..ItemResumo::VAZIO
    };
    p.carry[63] = ItemResumo {
        index: 547,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let cnf = cnf_personagem(&p, 2, 44).expect("cnf");
    assert_eq!((cnf.pos_x, cnf.pos_y), (2096, 2096));
    assert_eq!(cnf.short_skill, [255; 16]);
    assert_eq!(cnf.mob.equip[0].effect, [[43, 0], [98, 1], [0, 0]]);
    assert_eq!(cnf.mob.carry[0].effect[0], [61, 120]);
    assert_eq!(cnf.mob.carry[63].effect, [[75, 0], [76, 0], [77, 0]]);
    assert_eq!(cnf.mob.critical, 255);
    assert_eq!(cnf.mob.save_mana, 255);
    assert_eq!(cnf.mob.resist, [245; 4]);
    assert_eq!(cnf.mob.current_score.merchant, 0);
    assert_eq!(cnf.mob.current_score.chaos_rate, 0);

    p.class = 1;
    p.equip[0] = ItemResumo {
        index: 11,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    p.current_score.chaos_rate = 75;
    p.base_score.chaos_rate = 75;
    let maga = cnf_personagem(&p, 2, 44).expect("cnf maga");
    assert_eq!(maga.mob.current_score.merchant, 16);
    assert_eq!(maga.mob.base_score.merchant, 16);
    assert_eq!(maga.mob.equip[0].effect, [[43, 0], [98, 1], [0, 0]]);
}

#[test]
fn cnf_nao_duplica_atalhos_no_cabecalho() {
    let mut p = personagem(3, "Aprendiz", 33);
    p.short_skill = [1, 5, 8, 12];
    let cnf = cnf_personagem(&p, 0, 33).expect("cnf");
    assert_eq!(cnf.short_skill, [255; 16]);
    assert_eq!(cnf.mob.skill_bar, [1, 5, 8, 12]);
}

#[test]
fn montaria_no_slot_14_aumenta_attack_run_na_selecao_e_no_mundo() {
    let mut com = personagem(0, "Cavaleiro", 10);
    com.class = 0;
    com.level = 400;
    com.current_score.attack_run = 0x52;
    com.equip[14] = ItemResumo {
        index: 3988,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let mut sem = personagem(0, "Cavaleiro", 10);
    sem.class = 0;
    sem.current_score.attack_run = 0x52;
    assert_eq!(score_corrente(&sem).attack_run, 0x52);
    assert_eq!(score_corrente(&com).attack_run, 0x56);
    let cnf = cnf_personagem(&com, 0, 7).expect("cnf");
    assert_eq!(cnf.mob.current_score.attack_run, 0x56);
    let mob = create_mob(&com, 7).expect("create mob");
    assert_eq!(mob.attack_run, 0x56);
}

#[test]
fn registro_da_recusa_aponta_para_o_texto_do_cliente() {
    assert!(resposta::REGISTRO_DA_RECUSA.starts_with("12"));
    assert_eq!(Opcode::AlreadyPlaying.wire(), 0x011c);
    assert_eq!(Opcode::StillPlaying.wire(), 0x011d);
}
