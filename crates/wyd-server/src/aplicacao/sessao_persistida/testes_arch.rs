//! Testes do caso de uso das quests oficiais e da criação do Arch com dublê.

use std::sync::Arc;

use wyd_core::dominio::arch::{
    ErroDeArch, LugarDoItemArch, QuestArch, ITENS_QUEST_VIDA_ETERNA, PEDRA_DA_IMORTALIDADE,
    SEPHIROT_BASE, VAGA_ARCH,
};
use wyd_core::dominio::personagem::Classe;
use wyd_core::modelo::id::{CharacterId, SessionId};
use wyd_core::modelo::personagem::ItemResumo;

use super::testes_arch_repo::{app, estado, item, RepoArch};
use super::ErroSessaoPersistida;

#[test]
fn quests_e_arch_completam_na_ordem_e_criam_na_vaga_1() {
    let repo = Arc::new(RepoArch::novo(estado(300)));
    let app = app(Arc::clone(&repo));
    let sessao = SessionId::novo(1);

    assert_eq!(
        app.concluir_quest_arch(sessao, QuestArch::NovoComeco),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::QuestPendente(
            QuestArch::ProcurarVidaEterna
        )))
    );
    assert!(repo.quests.lock().expect("quests").is_empty());
    let primeira = app
        .concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna)
        .expect("primeira quest");
    assert_eq!(
        primeira
            .iter()
            .map(|consumo| (consumo.lugar, consumo.slot, consumo.esperado.index))
            .collect::<Vec<_>>(),
        vec![
            (LugarDoItemArch::Mochila, 0, ITENS_QUEST_VIDA_ETERNA[0]),
            (LugarDoItemArch::Mochila, 1, ITENS_QUEST_VIDA_ETERNA[1]),
        ]
    );
    assert_eq!(
        app.concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::QuestJaConcluida(
            QuestArch::ProcurarVidaEterna
        )))
    );
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::QuestPendente(
            QuestArch::NovoComeco
        )))
    );
    app.concluir_quest_arch(sessao, QuestArch::NovoComeco)
        .expect("segunda quest");
    {
        let mut estado = repo.estado.lock().expect("estado");
        estado.quests = [false, false];
        estado.mochila[0] = ItemResumo::VAZIO;
    }
    assert_eq!(
        app.concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::ObjetivoNaoCumprido(
            QuestArch::ProcurarVidaEterna
        )))
    );
    {
        let mut estado = repo.estado.lock().expect("estado");
        estado.mochila[0] = item(ITENS_QUEST_VIDA_ETERNA[0]);
        estado.quests = [true, true];
    }
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::PedraNaoEquipada))
    );

    {
        let mut estado = repo.estado.lock().expect("estado");
        estado.equip[2] = item(PEDRA_DA_IMORTALIDADE);
        estado.equip[5] = item(SEPHIROT_BASE + 3);
    }
    let gravada = app.criar_arch(sessao).expect("arch");
    assert_eq!(gravada.arch_id, CharacterId::novo(99));
    assert_eq!(
        gravada
            .consumo
            .iter()
            .map(|consumo| (consumo.slot, consumo.esperado.index))
            .collect::<Vec<_>>(),
        vec![(2, PEDRA_DA_IMORTALIDADE), (5, SEPHIROT_BASE + 3),]
    );
    let criado = repo.criado.lock().expect("criado").clone().expect("novo");
    assert_eq!(criado.slot, VAGA_ARCH);
    assert_eq!(criado.nome, "Mortal");
    assert_eq!(criado.classe, Classe::Huntress);
    assert_eq!(
        repo.quests.lock().expect("quests").as_slice(),
        [QuestArch::ProcurarVidaEterna, QuestArch::NovoComeco]
    );
}

#[test]
fn arch_recusa_nao_mortal_nivel_e_vaga_ocupada() {
    let mut inicial = estado(299);
    inicial.equip[2] = item(PEDRA_DA_IMORTALIDADE);
    inicial.equip[3] = item(SEPHIROT_BASE);
    inicial.quests = [true, true];
    let repo = Arc::new(RepoArch::novo(inicial));
    let app = app(Arc::clone(&repo));
    let sessao = SessionId::novo(1);
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::NivelInsuficiente))
    );
    repo.estado.lock().expect("estado").nivel = 300;
    repo.estado.lock().expect("estado").mortal = false;
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::NaoMortal))
    );
    repo.estado.lock().expect("estado").mortal = true;
    repo.estado.lock().expect("estado").vaga_1_livre = false;
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::VagaOcupada))
    );
    assert!(repo.criado.lock().expect("criado").is_none());
}
