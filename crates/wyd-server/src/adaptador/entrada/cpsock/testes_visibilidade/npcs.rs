use std::io::Write;

use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{CreateMob, RemoveMob, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::testes::ler_resposta;
use super::passo::frame_action;
use super::repo::{sem_quadro, servidor_com_dois_clientes_com_npcs};
use super::suporte::{
    abrir, frame_req_teleport, ler_action, ler_create_mob, ler_remove_mob, selecionar,
};
use crate::dominio::npc::{NpcPronto, ScoreNpc};

fn npc(mob_id: u16, nome: &str, pos: (i32, i32)) -> NpcPronto {
    NpcPronto {
        mob_id,
        npc_id: i32::from(mob_id),
        nome: nome.to_string(),
        posicao: Ponto::novo(pos.0, pos.1),
        merchant: 1,
        score: ScoreNpc {
            level: 2,
            ac: 3000,
            damage: 500,
            merchant: 1,
            attack_run: 7,
            direction: 7,
            chaos_rate: 75,
            max_hp: 9000,
            max_mp: 0,
            hp: 9000,
            mp: 0,
            strength: 0,
            intelligence: 0,
            dexterity: 0,
            constitution: 1000,
        },
        equip: [59, 120, 121, 122, 123, 124, 0, 0, 0, 0, 0, 0, 4152, 0, 0, 0],
        grade: 0,
        template_name: String::from("Acessorios"),
        route_type: 0,
        generator_index: None,
        loja: Vec::new(),
        exp_reward: 0,
        coin_reward: 0,
        carry: [crate::dominio::npc::ItemNpc::default(); 64],
    }
}

#[test]
fn selecao_envia_create_mob_dos_npcs_na_vista() {
    let npcs = vec![
        npc(1000, "Acessorios", (2116, 2110)),
        npc(1001, "Fora da Vista", (2140, 2100)),
    ];
    let bind = servidor_com_dois_clientes_com_npcs(npcs);
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::CreateMob.wire());
    assert_eq!(Header::decode(&pacote).expect("cabeçalho").id, 30000);
    let mob = CreateMob::decode_checked(&pacote).expect("CreateMob de NPC");
    assert_eq!(mob.mob_id, 1000);
    assert_eq!(mob.name_bytes(), b"Acessorios");
    assert_eq!((mob.pos_x, mob.pos_y), (2116, 2110));
    assert_eq!(mob.merchant, 1);
    assert_eq!(mob.create_type, CreateMob::CREATE_NORMAL);
    assert_eq!((mob.level, mob.ac, mob.damage), (2, 3000, 500));
    assert_eq!((mob.attack_run, mob.direction), (7, 7));
    assert_eq!(mob.chaos_rate, 75);
    assert_eq!((mob.hp, mob.max_hp), (9000, 9000));
    assert_eq!((mob.mp, mob.max_mp), (0, 0));
    assert_eq!(mob.constitution, 1000);
    assert_eq!(
        mob.equip,
        [59, 120, 121, 122, 123, 124, 0, 0, 0, 0, 0, 0, 4152, 0, 0, 0]
    );
    assert_eq!(mob.affect, [0; 32]);
    sem_quadro(&mut a, "NPC fora da vista não é enviado");
}

#[test]
fn passo_atualiza_npcs_que_saem_e_entram_na_vista() {
    let npcs = vec![
        npc(1000, "Saiu", (2100, 2100)),
        npc(1001, "Ficou", (2120, 2100)),
        npc(1002, "Entrou", (2133, 2100)),
    ];
    let bind = servidor_com_dois_clientes_com_npcs(npcs);
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2100, 2100), b"Saiu");
    ler_create_mob(&mut a, 1001, (2120, 2100), b"Ficou");

    a.write_all(&frame_action((2116, 2100), (2118, 2100), 2, 77))
        .expect("Action");
    let (cabecalho, _) = ler_action(&mut a, 30000);
    assert_eq!(cabecalho.client_tick, 77);
    ler_remove_mob(&mut a, 1000, RemoveMob::OUT_OF_VIEW);
    ler_create_mob(&mut a, 1002, (2133, 2100), b"Entrou");
    sem_quadro(&mut a, "NPC que ficou na vista não é reenviado");
}

#[test]
fn teleporte_troca_npcs_da_vista() {
    let npcs = vec![
        npc(1000, "Armia", (2116, 2110)),
        npc(1001, "Noatum", (1044, 1724)),
        npc(1002, "Longe", (1020, 1724)),
    ];
    let bind = servidor_com_dois_clientes_com_npcs(npcs);
    let mut a = abrir(&bind, "teste01");
    selecionar(&mut a);
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Armia");

    a.write_all(&frame_req_teleport(0, 91, 1))
        .expect("ReqTeleport");
    let (_, action) = ler_action(&mut a, 11);
    assert_eq!((action.target_x, action.target_y), (1044, 1724));
    ler_remove_mob(&mut a, 1000, RemoveMob::OUT_OF_VIEW);
    ler_create_mob(&mut a, 1001, (1044, 1724), b"Noatum");
    sem_quadro(&mut a, "NPC fora das duas janelas não gera quadro");
}
