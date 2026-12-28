mod bau;
mod bau_item;
mod bau_replay;
mod bau_suporte;
mod combate;
mod combate_cena;
mod combate_concorrencia;
mod combate_morte;
mod combate_skill;
mod comercio;
mod comercio_suporte;
mod comercio_venda;
mod concorrencia;
mod concorrencia_comum;
mod concorrencia_movimentos;
mod concorrencia_passos_teleporte;
mod concorrencia_selecoes;
mod deltas;
mod despacho_lento;
mod falha;
mod falha_bau_comercio;
mod falha_brancos;
mod logout;
mod loja;
mod loja_bordas;
mod npcs;
mod passo;
mod repo;
mod restart;
mod suporte;
mod teleporte;
use super::testes::{frame_character_login, ler_resposta};
use std::{io::Write, time::Duration};
use suporte::{
    abrir, abrir_com_cnf, frame_req_teleport, ler_action, ler_create_mob, ler_pk_info,
    ler_remove_mob, selecionar,
};
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{CNFCharacterLogin, CreateMob, PKInfo, RemoveMob, WirePayload};
use wyd_protocol::wire::{header::Header, opcode::Opcode};
#[test]
fn selecao_usa_resumo_fresco_do_mundo_em_cnf_create_mob_e_cena() {
    let (bind, presenca) = self::repo::servidor_com_dois_clientes_divergentes();
    let (mut a, cnf_login) = abrir_com_cnf(&bind, "teste01");
    assert_eq!(
        &cnf_login.sel.name[3][..9],
        b"AprendizV",
        "CNFAccountLogin recebe o snapshot antigo"
    );
    assert_eq!(cnf_login.sel.score[3].level, 0, "snapshot antigo no login");
    let mut b = abrir(&bind, "teste02");

    a.write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin A");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf_a = CNFCharacterLogin::decode_checked(&pacote).expect("CNFCharacterLogin A");
    assert_eq!(&cnf_a.mob.mob_name[..8], b"Aprendiz", "CNF usa nome fresco");
    assert_eq!(cnf_a.mob.current_score.level, 249, "CNF usa nível fresco");
    assert_eq!(cnf_a.mob.coin, 500_000, "CNF usa moeda fresca");
    assert_eq!(cnf_a.mob.equip[0].index, 31, "CNF usa equipamento fresco");
    assert_eq!(
        (cnf_a.pos_x, cnf_a.pos_y),
        (2116, 2100),
        "CNF usa posição fresca"
    );

    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    let mob_a = CreateMob::decode_checked(&pacote).expect("CreateMob A");
    assert_eq!(
        &mob_a.mob_name[..8],
        b"Aprendiz",
        "CreateMob usa nome fresco"
    );
    assert_eq!(mob_a.level, 249, "CreateMob usa nível fresco");
    assert_eq!(mob_a.equip[0], 31, "CreateMob usa equipamento fresco");
    assert_eq!(
        (mob_a.pos_x, mob_a.pos_y),
        (2116, 2100),
        "CreateMob usa posição fresca"
    );
    let (opcode, _) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::PKInfo.wire());
    assert_eq!(
        presenca.entradas.lock().expect("entradas").as_slice(),
        &[(11, 33, Ponto::novo(2116, 2100))],
        "mundo entra com o resumo fresco"
    );

    b.write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin B");
    for esperado in [Opcode::CNFCharacterLogin, Opcode::CreateMob, Opcode::PKInfo] {
        let (opcode, _) = ler_resposta(&mut b);
        assert_eq!(opcode, esperado.wire(), "seleção de B");
    }
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    let mob_de_a = CreateMob::decode_checked(&pacote).expect("CreateMob de A na cena");
    assert_eq!(
        &mob_de_a.mob_name[..8],
        b"Aprendiz",
        "cena guarda o nome fresco"
    );
    assert_eq!(mob_de_a.level, 249, "cena guarda o nível fresco");
    assert_eq!(mob_de_a.equip[0], 31, "cena guarda o equipamento fresco");
    assert_eq!(
        (mob_de_a.pos_x, mob_de_a.pos_y),
        (2116, 2100),
        "cena guarda a posição fresca"
    );
    let (opcode, _) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::PKInfo.wire());
    let (opcode, _) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    let (opcode, _) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::PKInfo.wire());

    a.write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin repetido A");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf_rep = CNFCharacterLogin::decode_checked(&pacote).expect("CNF repetido");
    assert_eq!(
        &cnf_rep.mob.mob_name[..8],
        b"Aprendiz",
        "CNF repetido mantém o resumo fresco"
    );
    assert_eq!(cnf_rep.mob.current_score.level, 249);
    assert_eq!((cnf_rep.pos_x, cnf_rep.pos_y), (2116, 2100));
}
#[test]
fn selecao_e_logout_enviam_create_e_remove_mob_ao_cliente_em_cena() {
    let (bind, _presenca) = repo::servidor_com_dois_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    drop(b);
    ler_remove_mob(&mut a, 12, RemoveMob::LOGOUT);
    drop(a);
}

#[test]
fn login_revela_jogadores_em_cena_e_avisa_os_existentes() {
    let (bind, _presenca) = repo::servidor_com_dois_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    a.write_all(&passo::frame_action((2116, 2100), (2118, 2100), 2, 77))
        .expect("Action do jogador já em cena");
    let (_, resposta) = ler_action(&mut a, 30000);
    assert_eq!((resposta.pos_x, resposta.pos_y), (2118, 2100));
    selecionar(&mut b);
    ler_create_mob(&mut b, 11, (2118, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    drop(a);
    drop(b);
}

#[test]
fn teleporte_avisa_segundo_cliente_com_grid_multicast_remove_mob_e_create_mob() {
    let (bind, presenca) = repo::servidor_com_dois_clientes();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2116, 2100), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    a.write_all(&frame_req_teleport(1234, 91, 9))
        .expect("ReqTeleport ida");
    let (cabecalho_a, action_a) = ler_action(&mut a, 11);
    assert_eq!((action_a.pos_x, action_a.pos_y), (2116, 2100));
    assert_eq!((action_a.target_x, action_a.target_y), (1044, 1724));
    assert_eq!(action_a.effect, 1);
    assert_eq!(action_a.speed, 2);
    assert_eq!(action_a.route, [0u8; 24]);
    ler_remove_mob(&mut a, 12, RemoveMob::OUT_OF_VIEW);

    let (cabecalho_b, action_b) = ler_action(&mut b, 11);
    assert_eq!(
        cabecalho_b.client_tick, cabecalho_a.client_tick,
        "GridMulticast"
    );
    assert_eq!((action_b.pos_x, action_b.pos_y), (2116, 2100));
    assert_eq!((action_b.target_x, action_b.target_y), (1044, 1724));
    assert_eq!(action_b.effect, 1);
    assert_eq!(action_b.speed, 2);
    assert_eq!(action_b.route, [0u8; 24]);

    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::RemoveMob.wire());
    assert_eq!(pacote.len(), RemoveMob::WIRE_LEN);
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 11);
    let remove = RemoveMob::decode_checked(&pacote).expect("RemoveMob");
    assert_eq!(remove.remove_type, RemoveMob::OUT_OF_VIEW);

    a.write_all(&frame_req_teleport(0, 92, 4))
        .expect("ReqTeleport volta");
    let (cabecalho_volta_a, action_volta_a) = ler_action(&mut a, 11);
    assert_eq!((action_volta_a.pos_x, action_volta_a.pos_y), (1044, 1724));
    assert_eq!(
        (action_volta_a.target_x, action_volta_a.target_y),
        (2116, 2100)
    );
    assert_eq!(action_volta_a.effect, 1);
    ler_create_mob(&mut a, 12, (2120, 2100), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);

    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    assert_eq!(pacote.len(), CreateMob::WIRE_LEN);
    let cabecalho_mob = Header::decode(&pacote).expect("cabeçalho CreateMob");
    assert_eq!(cabecalho_mob.id, 30000, "HEADER.ID de cena no CreateMob");
    let mob = CreateMob::decode_checked(&pacote).expect("CreateMob");
    assert_eq!(mob.mob_id, 11);
    assert_eq!((mob.pos_x, mob.pos_y), (2116, 2100));
    assert_eq!(mob.create_type, CreateMob::CREATE_NORMAL);
    assert_eq!(mob.name_bytes(), b"Aprendiz");

    let (cabecalho_volta_b, action_volta_b) = ler_action(&mut b, 11);
    assert_eq!(
        cabecalho_volta_b.client_tick, cabecalho_volta_a.client_tick,
        "volta"
    );
    assert_eq!((action_volta_b.pos_x, action_volta_b.pos_y), (1044, 1724));
    assert_eq!(
        (action_volta_b.target_x, action_volta_b.target_y),
        (2116, 2100)
    );
    assert_eq!(action_volta_b.effect, 1);
    assert_eq!(action_volta_b.speed, 2);

    assert_eq!(
        *presenca.teleportes.lock().expect("teleportes"),
        vec![(11, Ponto::novo(1044, 1724)), (11, Ponto::novo(2116, 2100)),]
    );
    drop(a);
    drop(b);
}

#[test]
fn falha_de_escrita_em_um_observador_nao_impede_o_action_ao_saudavel() {
    use super::testes::par_tcp;
    use super::testes_selecao::personagem;
    use super::visibilidade::CentralDeCena;
    use wyd_core::modelo::id::SessionId;

    let central = CentralDeCena::nova();
    let falho = repo::escritor_falho();
    let mut personagem_falho = personagem(3, "Falho", 34);
    personagem_falho.pos_x = 100;
    personagem_falho.pos_y = 100;
    central.registrar(SessionId::novo(2), falho, personagem_falho);
    let (cliente_mover, servidor_mover) = par_tcp();
    let mut personagem_mover = personagem(3, "Aprendiz", 33);
    personagem_mover.pos_x = 100;
    personagem_mover.pos_y = 100;
    central.registrar(
        SessionId::novo(1),
        repo::escritor(servidor_mover),
        personagem_mover,
    );
    let (mut cliente_saudavel, servidor_saudavel) = par_tcp();
    cliente_saudavel
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let mut personagem_saudavel = personagem(3, "Saudavel", 35);
    personagem_saudavel.pos_x = 100;
    personagem_saudavel.pos_y = 100;
    central.registrar(
        SessionId::novo(3),
        repo::escritor(servidor_saudavel),
        personagem_saudavel,
    );
    ler_pk_info(&mut cliente_saudavel, 3, PKInfo::NORMAL);
    for _ in 0..2 {
        assert_eq!(
            ler_resposta(&mut cliente_saudavel).0,
            Opcode::CreateMob.wire()
        );
        assert_eq!(ler_resposta(&mut cliente_saudavel).0, Opcode::PKInfo.wire());
    }
    central.mover_sem_resposta(
        SessionId::novo(1),
        &passo::acao((102, 100), (102, 100), 2),
        77,
    );
    let (cabecalho, resposta) = ler_action(&mut cliente_saudavel, 1);
    assert_eq!(cabecalho.client_tick, 77);
    assert_eq!((resposta.pos_x, resposta.pos_y), (102, 100));
    drop((cliente_mover, cliente_saudavel));
}
