//! Testes determinísticos da quest do Campo de Treinamento.

use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::sorteio::Sorteio;

use super::super::npc::{ItemNpc, NpcPronto, ScoreNpc};
use super::*;

fn npc(merchant: u8, grade: u8, template: &str) -> NpcPronto {
    NpcPronto {
        mob_id: 1000,
        npc_id: 1,
        nome: String::from("Treinador"),
        posicao: Ponto::novo(0, 0),
        merchant,
        score: ScoreNpc::default(),
        equip: [0; 16],
        grade,
        template_name: template.to_owned(),
        route_type: 0,
        generator_index: None,
        loja: Vec::new(),
        exp_reward: 0,
        coin_reward: 0,
        carry: [ItemNpc::default(); 64],
    }
}

fn personagem(nivel: i32) -> PersonagemResumo {
    PersonagemResumo {
        level: nivel,
        ..PersonagemResumo::default()
    }
}

fn item(index: i16) -> ItemResumo {
    ItemResumo {
        index,
        qty: 1,
        ..ItemResumo::VAZIO
    }
}

fn estado(progresso: u8, mortal: bool) -> EstadoDaQuest {
    EstadoDaQuest {
        progresso: Progresso::de_etapas(progresso).expect("progresso"),
        mortal,
    }
}

#[test]
fn roteia_merchants_e_chefe_por_grade_ou_template() {
    assert_eq!(estagio_do_npc(&npc(36, 0, "Treinador1")), Some(Estagio::Um));
    assert_eq!(
        estagio_do_npc(&npc(40, 0, "Treinador2")),
        Some(Estagio::Dois)
    );
    assert_eq!(
        estagio_do_npc(&npc(41, 0, "Treinador3")),
        Some(Estagio::Tres)
    );
    assert_eq!(
        estagio_do_npc(&npc(100, 16, "Chefe_de_Treino")),
        Some(Estagio::Quatro)
    );
    assert_eq!(estagio_do_npc(&npc(100, 0, "Treinador__")), None);
    assert_eq!(
        estagio_do_npc(&npc(100, 0, "TrainerChief")),
        Some(Estagio::Quatro),
        "fallback do chefe custom da seed sem grade"
    );
    assert_eq!(estagio_do_npc(&npc(1, 16, "Chefe")), None);
}

#[test]
fn recusa_nao_mortal_nivel_limite_e_estagio_errado() {
    let mut sorteio = Sorteio::novo(7);
    let p = personagem(1);
    let mut fala = |estado| match decidir_quest(Estagio::Um, &p, estado, &mut sorteio) {
        Ok(AcaoDeQuest::Fala(texto)) => texto,
        outro => panic!("esperada fala, veio {outro:?}"),
    };
    assert_eq!(fala(estado(0, false)), "Deus te abençoe.");
    assert_eq!(fala(estado(1, true)), "Deus te abençoe.");
    let p35 = personagem(NIVEL_LIMITE);
    assert!(matches!(
        decidir_quest(Estagio::Um, &p35, estado(0, true), &mut sorteio),
        Ok(AcaoDeQuest::Fala("Deus te abençoe."))
    ));
    let p34 = personagem(34);
    assert!(matches!(
        decidir_quest(Estagio::Um, &p34, estado(0, true), &mut sorteio),
        Ok(AcaoDeQuest::Fala(
            "Se não possuir a chave Gremlin Isca, não poderei lhe dar nada."
        ))
    ));
}

#[test]
fn etapa_1_entrega_caixa_e_preserva_chave() {
    let mut p = personagem(1);
    p.carry[2] = item(451);
    let acao =
        decidir_quest(Estagio::Um, &p, estado(0, true), &mut Sorteio::novo(1)).expect("decisão");
    let AcaoDeQuest::Concluir {
        progresso_novo,
        sem_espaco,
        mudancas,
        ..
    } = acao
    else {
        panic!("esperada conclusão");
    };
    assert_eq!(progresso_novo.etapas(), 1);
    assert!(!sem_espaco);
    assert_eq!(mudancas.len(), 1);
    let mudanca = mudancas[0];
    assert_eq!(mudanca.lugar, LugarDoItem::Mochila);
    assert_eq!(mudanca.slot, 0);
    assert_eq!(mudanca.esperado, None);
    assert_eq!(
        mudanca.resultado,
        Some(ItemResumo {
            index: 682,
            qty: 20,
            ..ItemResumo::VAZIO
        })
    );
    assert_eq!(mudanca.slot_no_banco(), 16);
    assert_eq!(p.carry[2].index, 451, "a chave não é consumida");
}

#[test]
fn etapa_2_e_3_aceitam_cada_chave_sem_consumir() {
    let mut p2 = personagem(10);
    p2.carry[0] = item(452);
    let acao2 = decidir_quest(Estagio::Dois, &p2, estado(1, true), &mut Sorteio::novo(1))
        .expect("decisão 2");
    assert!(matches!(
        acao2,
        AcaoDeQuest::Concluir {
            progresso_novo,
            ref mudancas,
            ..
        } if progresso_novo.etapas() == 2 && mudancas.is_empty()
    ));
    let mut p3 = personagem(10);
    p3.carry[0] = item(453);
    let acao3 = decidir_quest(Estagio::Tres, &p3, estado(2, true), &mut Sorteio::novo(1))
        .expect("decisão 3");
    assert!(matches!(
        acao3,
        AcaoDeQuest::Concluir {
            progresso_novo,
            ref mudancas,
            ..
        } if progresso_novo.etapas() == 3 && mudancas.is_empty()
    ));
}

#[test]
fn etapa_1_sem_espaco_avanca_e_marca_sem_espaco() {
    let mut p = personagem(1);
    for slot in p.carry.iter_mut().take(SLOTS_MOCHILA) {
        *slot = item(1);
    }
    p.carry[0] = item(451);
    let acao =
        decidir_quest(Estagio::Um, &p, estado(0, true), &mut Sorteio::novo(1)).expect("decisão");
    assert!(matches!(
        acao,
        AcaoDeQuest::Concluir {
            progresso_novo,
            sem_espaco: true,
            ref mudancas,
            ..
        } if progresso_novo.etapas() == 1 && mudancas.is_empty()
    ));
}

#[test]
fn etapa_3_refina_equipamentos_quando_arma_presente() {
    let mut p = personagem(10);
    p.carry[0] = item(453);
    p.equip[1] = ItemResumo {
        index: 20,
        qty: 1,
        gem_effect: 1,
        gem_value: 3,
        ..ItemResumo::VAZIO
    };
    p.equip[6] = item(10);
    let acao =
        decidir_quest(Estagio::Tres, &p, estado(2, true), &mut Sorteio::novo(1)).expect("decisão");
    let AcaoDeQuest::Concluir { mudancas, .. } = acao else {
        panic!("esperada conclusão");
    };
    assert_eq!(mudancas.len(), 2, "armadura e arma são refinadas");
    assert_eq!(mudancas[0].lugar, LugarDoItem::Equipamento);
    assert_eq!(mudancas[0].slot, 1);
    let resultado = mudancas[0].resultado.expect("resultado");
    assert_eq!(resultado.refine, 3);
    assert_eq!((resultado.gem_effect, resultado.gem_value), (0, 0));
    assert_eq!(resultado.qty, 1);
    assert_eq!(mudancas[0].slot_no_banco(), 1);
    assert_eq!(mudancas[1].slot, 6);
    p.equip[6] = ItemResumo::VAZIO;
    let sem_arma =
        decidir_quest(Estagio::Tres, &p, estado(2, true), &mut Sorteio::novo(1)).expect("decisão");
    assert!(matches!(
        sem_arma,
        AcaoDeQuest::Concluir { ref mudancas, .. } if mudancas.is_empty()
    ));
}

#[test]
fn etapa_4_consome_emblema_e_sorteia_recompensa() {
    let mut p = personagem(20);
    p.carry[0] = item(1);
    p.carry[5] = item(524);
    let mut referencia = Sorteio::novo(42);
    let escolha = usize::try_from(referencia.proximo() % 3).expect("escolha");
    let esperado = [682, 481, 652][escolha];
    let acao = decidir_quest(Estagio::Quatro, &p, estado(3, true), &mut Sorteio::novo(42))
        .expect("decisão");
    let AcaoDeQuest::Concluir {
        progresso_novo,
        sem_espaco,
        mudancas,
        ..
    } = acao
    else {
        panic!("esperada conclusão");
    };
    assert_eq!(progresso_novo.etapas(), 4);
    assert!(!sem_espaco);
    assert_eq!(mudancas.len(), 2);
    assert_eq!(
        (
            mudancas[0].slot,
            mudancas[0].esperado,
            mudancas[0].resultado
        ),
        (5, Some(item(524)), None)
    );
    let recompensa = mudancas[1].resultado.expect("recompensa");
    assert_eq!(mudancas[1].slot, 1);
    assert_eq!(recompensa.index, esperado);
    let qtd = if esperado == 682 { 20 } else { 1 };
    assert_eq!(recompensa.qty, qtd);
}

#[test]
fn etapa_4_reutiliza_o_slot_do_emblema_quando_e_o_primeiro_livre() {
    let mut p = personagem(20);
    p.carry[0] = item(524);
    for slot in p.carry.iter_mut().take(SLOTS_MOCHILA).skip(1) {
        *slot = item(1);
    }
    let acao = decidir_quest(Estagio::Quatro, &p, estado(3, true), &mut Sorteio::novo(42))
        .expect("decisão");
    let AcaoDeQuest::Concluir {
        progresso_novo,
        sem_espaco,
        mudancas,
        ..
    } = acao
    else {
        panic!("esperada conclusão");
    };
    assert_eq!(progresso_novo.etapas(), 4);
    assert!(!sem_espaco, "o emblema libera o slot da recompensa");
    assert_eq!(mudancas.len(), 1);
    assert_eq!(mudancas[0].slot, 0);
    assert_eq!(mudancas[0].esperado, Some(item(524)));
    assert!(mudancas[0].resultado.is_some_and(|item| item.index > 0));
}

#[test]
fn textos_da_quest_carregam_e_estagio_4_exige_chave_524() {
    validar_dialogos().expect("asset de diálogo");
    let p = personagem(20);
    let acao = decidir_quest(Estagio::Quatro, &p, estado(3, true), &mut Sorteio::novo(1))
        .expect("decisão");
    assert_eq!(
        acao,
        AcaoDeQuest::Fala("Traga-me a Capa do Orc ou não haverá recompensa.")
    );
}
