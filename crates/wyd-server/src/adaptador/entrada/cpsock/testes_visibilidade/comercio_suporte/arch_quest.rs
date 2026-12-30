//! Fluxo Mortal→Arch nos NPCs Oráculo/Rei em loopback no CPSock.

use std::io::Write;
use std::net::TcpStream;

use wyd_core::dominio::arch::{
    EstadoDeArch, QuestArch, ITENS_QUEST_NOVO_COMECO, ITENS_QUEST_VIDA_ETERNA,
    PEDRA_DA_IMORTALIDADE, SEPHIROT_BASE,
};
use wyd_core::dominio::personagem::Classe;
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::payload::{CNFNewCharacter, WirePayload};

use super::super::super::testes::ler_resposta;
use super::super::repo::sem_quadro;
use super::super::suporte::ler_create_mob;
use super::quest::{frame_quest, indice_do_item, ler_fala_quest};
use super::{iniciar, ler_send_item, npc_com_loja};
use crate::dominio::arch_npc::{MERCHANT_ORACULO, MERCHANT_REI};
use crate::dominio::npc::NpcPronto;

fn npc_arch(mob_id: u16, merchant: u8, nome: &str, template: &str) -> NpcPronto {
    let mut npc = npc_com_loja(mob_id, merchant, (2116, 2110), Vec::new());
    npc.nome = nome.to_owned();
    npc.template_name = template.to_owned();
    npc
}

fn item(index: i16) -> ItemResumo {
    ItemResumo {
        index,
        qty: 1,
        ..ItemResumo::VAZIO
    }
}

fn com_objetivos(mut estado: EstadoDeArch) -> EstadoDeArch {
    for (slot, indice) in ITENS_QUEST_VIDA_ETERNA
        .iter()
        .chain(ITENS_QUEST_NOVO_COMECO.iter())
        .enumerate()
    {
        estado.mochila[slot] = item(*indice);
    }
    estado
}

fn estado_arch(nivel: i32, quests: [bool; 2], itens: bool) -> EstadoDeArch {
    let mut equip = [ItemResumo::VAZIO; 16];
    if itens {
        equip[2] = item(PEDRA_DA_IMORTALIDADE);
        equip[5] = item(SEPHIROT_BASE + 3);
    }
    EstadoDeArch {
        nome: "Aprendiz".to_owned(),
        mortal: true,
        nivel,
        quests,
        equip,
        mochila: [ItemResumo::VAZIO; 64],
        vaga_1_livre: true,
    }
}

fn personagem_com_itens() -> PersonagemResumo {
    let mut inicial = super::inicial_com(0);
    inicial.level = 300;
    inicial.equip[2] = item(PEDRA_DA_IMORTALIDADE);
    inicial.equip[5] = item(SEPHIROT_BASE + 3);
    for (slot, indice) in ITENS_QUEST_VIDA_ETERNA
        .iter()
        .chain(ITENS_QUEST_NOVO_COMECO.iter())
        .enumerate()
    {
        inicial.carry[slot] = item(*indice);
    }
    inicial
}

fn ler_cnf_novo(stream: &mut TcpStream) -> CNFNewCharacter {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, CNFNewCharacter::OPCODE.wire());
    assert_eq!(pacote.len(), CNFNewCharacter::WIRE_LEN);
    CNFNewCharacter::decode_checked(&pacote).expect("CNFNewCharacter")
}

fn ler_consumo(stream: &mut TcpStream, slot: u16, indice: i16) {
    let envio = ler_send_item(stream);
    assert_eq!((envio.inv_type, envio.slot), (1, slot));
    assert_eq!(indice_do_item(&envio), indice);
}

fn ler_fala(stream: &mut TcpStream, id: u16, esperada: &str) {
    assert_eq!(ler_fala_quest(stream, id), esperada);
}

#[test]
fn arch_fluxo_completo_pelo_oraculo_e_rei() {
    let npcs = vec![
        npc_arch(1000, MERCHANT_ORACULO, "Oraculo", "Oraculo_Negro"),
        npc_arch(1001, MERCHANT_REI, "Rei", "King_Harabard"),
    ];
    let (mut a, comercio) = iniciar(npcs, personagem_com_itens());
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Oraculo");
    ler_create_mob(&mut a, 1001, (2116, 2110), b"Rei");
    comercio.definir_estado_arch(com_objetivos(estado_arch(300, [false, false], true)));

    a.write_all(&frame_quest(1000, 0)).expect("oferta 1");
    ler_fala(
        &mut a,
        1000,
        "Junte as Pedras da Imortalidade de Fênix e Unicórnio e entregue-as para o Oráculo.",
    );
    assert!(comercio.quests_arch().is_empty());
    a.write_all(&frame_quest(1000, 1)).expect("conclui 1");
    ler_fala(
        &mut a,
        1000,
        "Quest finalizada. Procure o Oráculo para Um novo começo.",
    );
    ler_consumo(&mut a, 0, 0);
    ler_consumo(&mut a, 1, 0);
    a.write_all(&frame_quest(1000, 0)).expect("oferta 2");
    ler_fala(
        &mut a,
        1000,
        "Junte os 8 elementos de Sephira mais o GOLD necessário e vá para o Mestre de Skill de Armia.",
    );
    a.write_all(&frame_quest(1000, 1)).expect("conclui 2");
    ler_fala(
        &mut a,
        1000,
        "Espero que a glória do Sephira esteja sempre com você!",
    );
    for slot in 2..10 {
        ler_consumo(&mut a, slot, 0);
    }
    assert_eq!(
        comercio.quests_arch(),
        vec![QuestArch::ProcurarVidaEterna, QuestArch::NovoComeco]
    );
    a.write_all(&frame_quest(1000, 1)).expect("já concluída");
    ler_fala(&mut a, 1000, "Quest finalizada.");

    a.write_all(&frame_quest(1001, 0)).expect("oferta Arch");
    ler_fala(
        &mut a,
        1001,
        "Deseja criar o Arch com a Pedra da Imortalidade e Sephirot?",
    );
    assert!(comercio.arch_criado().is_none());
    a.write_all(&frame_quest(1001, 1)).expect("cria Arch");
    ler_fala(
        &mut a,
        1001,
        "Você criou o Arch. Que a glória de Sephira esteja com você.",
    );
    for (slot, indice) in [(2, 0), (5, 0)] {
        let envio = ler_send_item(&mut a);
        assert_eq!((envio.inv_type, envio.slot), (0, slot));
        assert_eq!(indice_do_item(&envio), indice);
    }
    let cnf = ler_cnf_novo(&mut a);
    assert_eq!(
        &cnf.sel.name[1][..8],
        b"Aprendiz",
        "Arch aparece sem relogar"
    );
    assert_eq!(cnf.sel.score[1].level, 0, "Arch nível 1 no banco");
    let criado = comercio.arch_criado().expect("NovoPersonagem");
    assert_eq!(criado.slot, 1);
    assert_eq!(criado.nome, "Aprendiz");
    assert_eq!(criado.classe, Classe::Huntress);
}

#[test]
fn arch_recusa_sem_requisitos_e_falha_de_persistencia_nao_responde() {
    let npcs = vec![
        npc_arch(1000, MERCHANT_ORACULO, "Oraculo", "Oraculo_Negro"),
        npc_arch(1001, MERCHANT_REI, "Rei", "King_Harabard"),
    ];
    let (mut a, comercio) = iniciar(npcs, personagem_com_itens());
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Oraculo");
    ler_create_mob(&mut a, 1001, (2116, 2110), b"Rei");
    comercio.definir_estado_arch(estado_arch(299, [false, false], true));
    a.write_all(&frame_quest(1000, 1)).expect("nível baixo");
    ler_fala(
        &mut a,
        1000,
        "Disposto a seguir o caminho da vida eterna? Evolua antes seu nível.",
    );
    assert!(comercio.quests_arch().is_empty());

    comercio.definir_estado_arch(estado_arch(300, [false, false], true));
    a.write_all(&frame_quest(1000, 1)).expect("sem objetivos");
    ler_fala(
        &mut a,
        1000,
        "Traga os itens exigidos pela quest para concluí-la.",
    );
    assert!(comercio.quests_arch().is_empty());
    a.write_all(&frame_quest(1000, 0))
        .expect("oferta ainda visível");
    ler_fala(
        &mut a,
        1000,
        "Junte as Pedras da Imortalidade de Fênix e Unicórnio e entregue-as para o Oráculo.",
    );
    a.write_all(&frame_quest(1001, 1))
        .expect("quests pendentes");
    ler_fala(
        &mut a,
        1001,
        "Conclua as quests oficiais para criar o Arch.",
    );
    assert!(comercio.arch_criado().is_none());

    comercio.definir_estado_arch(estado_arch(300, [true, true], false));
    a.write_all(&frame_quest(1001, 1)).expect("sem itens");
    ler_fala(
        &mut a,
        1001,
        "Equipe a Pedra da Imortalidade e o Sephirot para criar o Arch.",
    );
    assert!(comercio.arch_criado().is_none());

    comercio.definir_estado_arch(estado_arch(300, [true, true], true));
    comercio.falhar_arch_uma_vez(StoreError::VersionConflict);
    a.write_all(&frame_quest(1001, 1)).expect("falha");
    sem_quadro(&mut a, "falha de estado não responde");
    assert!(comercio.arch_criado().is_none());
    a.set_nonblocking(false).expect("voltar a bloqueante");
    a.write_all(&frame_quest(1001, 1)).expect("retry");
    ler_fala(
        &mut a,
        1001,
        "Você criou o Arch. Que a glória de Sephira esteja com você.",
    );
    let _ = ler_send_item(&mut a);
    let _ = ler_send_item(&mut a);
    let _ = ler_cnf_novo(&mut a);
    assert!(comercio.arch_criado().is_some());
}
