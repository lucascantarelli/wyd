//! Quest do Campo de Treinamento (`_MSG_Quest`) em loopback no CPSock.

use std::io::Write;
use std::net::TcpStream;

use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{Quest, SendItem, WirePayload};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::super::loja::ler_fala;
use super::super::repo::sem_quadro;
use super::super::suporte::ler_create_mob;
use super::{inicial_com, iniciar, ler_painel, ler_send_item, npc_com_loja};
use crate::dominio::encodacao::decodificar_cp1252;
use crate::dominio::npc::NpcPronto;
use crate::dominio::quest::Progresso;

fn npc_quest(mob_id: u16, merchant: u8, grade: u8, template: &str) -> NpcPronto {
    let mut npc = npc_com_loja(mob_id, merchant, (2116, 2110), Vec::new());
    npc.nome = String::from("Treinador");
    npc.grade = grade;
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

fn personagem_com_chaves(nivel: i32, chaves: &[(usize, i16)]) -> PersonagemResumo {
    let mut inicial = inicial_com(0);
    inicial.level = nivel;
    for (slot, chave) in chaves {
        inicial.carry[*slot] = item(*chave);
    }
    inicial
}

pub(super) fn frame_quest(target: u16, confirm: i32) -> Vec<u8> {
    let pedido = Quest {
        npc_index: i32::from(target),
        confirm,
    };
    let mut frame = vec![0u8; Quest::WIRE_LEN];
    pedido.encode_into(&mut frame).expect("corpo Quest");
    Header {
        size: Quest::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Quest.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho Quest");
    encode_in_place(&mut frame, 0).expect("ofuscação Quest");
    frame
}

fn texto_cp1252(bytes: &[u8]) -> String {
    let fim = bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(bytes.len());
    decodificar_cp1252(&bytes[..fim]).expect("CP1252")
}

pub(super) fn ler_fala_quest(stream: &mut TcpStream, id: u16) -> String {
    texto_cp1252(&ler_fala(stream, id))
}

fn ler_painel_quest(stream: &mut TcpStream) -> String {
    texto_cp1252(&ler_painel(stream))
}

pub(super) fn indice_do_item(pacote: &SendItem) -> i16 {
    i16::from_le_bytes([pacote.item[0], pacote.item[1]])
}

#[test]
fn quest_etapa_1_responde_e_persiste_com_confirm_ignorado() {
    let npc = npc_quest(1000, 36, 0, "Treinador1");
    let (mut a, comercio) = iniciar(vec![npc], personagem_com_chaves(33, &[(2, 451)]));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Treinador");
    a.write_all(&frame_quest(1000, 999)).expect("Quest");
    assert_eq!(
        ler_fala_quest(&mut a, 1000),
        "Começou. Pegue isto e siga em frente."
    );
    assert_eq!(
        ler_painel_quest(&mut a),
        "Recebeu Caixa de Poção de Cura (20) como recompensa."
    );
    let envio = ler_send_item(&mut a);
    assert_eq!((envio.inv_type, envio.slot), (1, 0));
    assert_eq!(indice_do_item(&envio), 682);
    assert_eq!((envio.item[2], envio.item[3]), (61, 20));
    let alteracoes = comercio.alteracoes_quest();
    assert_eq!(alteracoes.len(), 1);
    assert_eq!(
        (alteracoes[0].etapa_esperada, alteracoes[0].etapa_resultante),
        (0, 1)
    );
    assert_eq!(alteracoes[0].itens.len(), 1);
    let mudanca = &alteracoes[0].itens[0];
    assert_eq!(mudanca.slot, 16);
    assert_eq!(mudanca.item_esperado, None);
    assert_eq!(mudanca.item_resultante.expect("item").index, 682);
    a.write_all(&frame_quest(1000, 0)).expect("Quest repetida");
    assert_eq!(ler_fala_quest(&mut a, 1000), "Deus te abençoe.");
    assert_eq!(comercio.alteracoes_quest().len(), 1);
    sem_quadro(&mut a, "fala de recusa não persiste");
}

#[test]
fn quest_percorre_etapas_1_a_4_e_consome_emblema() {
    let npcs = vec![
        npc_quest(1000, 36, 0, "Treinador1"),
        npc_quest(1001, 40, 0, "Treinador2"),
        npc_quest(1002, 41, 0, "Treinador3"),
        npc_quest(1003, 100, 16, "Chefe_de_Treino"),
    ];
    let inicial = personagem_com_chaves(30, &[(3, 451), (4, 452), (5, 453), (6, 524)]);
    let (mut a, comercio) = iniciar(npcs, inicial);
    for id in 1000..=1003 {
        ler_create_mob(&mut a, id, (2116, 2110), b"Treinador");
    }
    a.write_all(&frame_quest(1000, 0)).expect("etapa 1");
    assert_eq!(
        ler_fala_quest(&mut a, 1000),
        "Começou. Pegue isto e siga em frente."
    );
    let _ = ler_painel_quest(&mut a);
    assert_eq!(indice_do_item(&ler_send_item(&mut a)), 682);
    a.write_all(&frame_quest(1001, 0)).expect("etapa 2");
    assert_eq!(
        ler_fala_quest(&mut a, 1001),
        "Sua arma parece ruim. Posso resolver isto."
    );
    assert_eq!(
        ler_painel_quest(&mut a),
        "Como recompensa, a opção da arma foi alterada."
    );
    a.write_all(&frame_quest(1002, 0)).expect("etapa 3");
    assert_eq!(ler_fala_quest(&mut a, 1002), "Aqui, isto lhe dará força.");
    assert_eq!(
        ler_painel_quest(&mut a),
        "Armas e Armaduras foram refinadas."
    );
    a.write_all(&frame_quest(1003, 0)).expect("etapa 4");
    assert_eq!(
        ler_fala_quest(&mut a, 1003),
        "Você não é mais um iniciante. Precisará disto."
    );
    assert_eq!(
        ler_painel_quest(&mut a),
        "Ganhou um prêmio por finalizar a quest."
    );
    let limpeza = ler_send_item(&mut a);
    assert_eq!(
        (limpeza.inv_type, limpeza.slot, indice_do_item(&limpeza)),
        (1, 6, 0)
    );
    let premio = ler_send_item(&mut a);
    assert_eq!((premio.inv_type, premio.slot), (1, 1));
    assert!(matches!(indice_do_item(&premio), 682 | 481 | 652));
    let alteracoes = comercio.alteracoes_quest();
    assert_eq!(alteracoes.len(), 4);
    assert!(alteracoes[1].itens.is_empty());
    assert!(alteracoes[2].itens.is_empty());
    let ultima = &alteracoes[3];
    assert_eq!((ultima.etapa_esperada, ultima.etapa_resultante), (3, 4));
    assert_eq!(ultima.itens.len(), 2);
    assert_eq!(ultima.itens[0].slot, 22);
    assert_eq!(ultima.itens[0].item_esperado.expect("emblema").index, 524);
    assert_eq!(ultima.itens[0].item_resultante, None);
    assert_eq!(ultima.itens[1].slot, 17);
    a.write_all(&frame_quest(1000, 0)).expect("quest concluída");
    assert_eq!(ler_fala_quest(&mut a, 1000), "Deus te abençoe.");
}

#[test]
fn quest_recusa_morto_nivel_estagio_e_sem_chave() {
    let npcs = vec![
        npc_quest(1000, 36, 0, "Treinador1"),
        npc_quest(1001, 40, 0, "Treinador2"),
    ];
    let (mut a, comercio) = iniciar(npcs, personagem_com_chaves(34, &[(0, 451)]));
    for id in [1000, 1001] {
        ler_create_mob(&mut a, id, (2116, 2110), b"Treinador");
    }
    comercio.definir_quest(Progresso::INICIAL, false);
    a.write_all(&frame_quest(1000, 0)).expect("não mortal");
    assert_eq!(ler_fala_quest(&mut a, 1000), "Deus te abençoe.");
    comercio.definir_quest(Progresso::de_etapas(1).expect("progresso"), true);
    a.write_all(&frame_quest(1000, 0)).expect("estágio errado");
    assert_eq!(ler_fala_quest(&mut a, 1000), "Deus te abençoe.");
    comercio.definir_quest(Progresso::de_etapas(1).expect("progresso"), true);
    a.write_all(&frame_quest(1001, 0))
        .expect("estágio 2 sem chave");
    assert_eq!(
        ler_fala_quest(&mut a, 1001),
        "Se não possuir a chave para o portal 2, não poderei ajudá-lo."
    );
    assert!(comercio.alteracoes_quest().is_empty());
    sem_quadro(&mut a, "recusas não respondem painel");
}

#[test]
fn quest_recusa_nivel_35_e_falha_de_persistencia_nao_responde() {
    let npc = npc_quest(1000, 36, 0, "Treinador1");
    let (mut a, _) = iniciar(vec![npc], personagem_com_chaves(35, &[(0, 451)]));
    ler_create_mob(&mut a, 1000, (2116, 2110), b"Treinador");
    a.write_all(&frame_quest(1000, 0)).expect("nível 35");
    assert_eq!(ler_fala_quest(&mut a, 1000), "Deus te abençoe.");

    let npc = npc_quest(1000, 36, 0, "Treinador1");
    let (mut b, comercio) = iniciar(vec![npc], personagem_com_chaves(34, &[(0, 451)]));
    ler_create_mob(&mut b, 1000, (2116, 2110), b"Treinador");
    comercio.falhar_quest_uma_vez(StoreError::VersionConflict);
    b.write_all(&frame_quest(1000, 0)).expect("falha");
    b.write_all(&frame_quest(1000, 0)).expect("retry");
    assert_eq!(
        ler_fala_quest(&mut b, 1000),
        "Começou. Pegue isto e siga em frente."
    );
    let _ = ler_painel_quest(&mut b);
    assert_eq!(indice_do_item(&ler_send_item(&mut b)), 682);
    assert_eq!(comercio.alteracoes_quest().len(), 1);
    sem_quadro(&mut b, "falha não responde");
}

#[test]
fn quest_silencia_fora_da_vista_e_chefe_sem_grade() {
    let mut longe = npc_quest(1000, 36, 0, "Treinador1");
    longe.posicao = wyd_core::modelo::posicao::Ponto::novo(2140, 2100);
    let falso_chefe = npc_quest(1001, 100, 0, "Treinador__");
    let (mut a, comercio) = iniciar(
        vec![longe, falso_chefe],
        personagem_com_chaves(10, &[(0, 451)]),
    );
    ler_create_mob(&mut a, 1001, (2116, 2110), b"Treinador");
    a.write_all(&frame_quest(1000, 0)).expect("fora da vista");
    a.write_all(&frame_quest(1001, 0))
        .expect("merchant 100 sem grade");
    sem_quadro(&mut a, "NPC fora da vista ou sem quest não responde");
    assert!(comercio.alteracoes_quest().is_empty());
}
