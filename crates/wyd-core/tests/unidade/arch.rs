//! Regra pública de criação do Arch exercitada de fora do crate.

use wyd_core::dominio::arch::{
    planejar_conclusao_quest_arch, validar_conclusao_quest_arch, validar_criacao_arch, ErroDeArch,
    EstadoDeArch, ItemConsumido, LugarDoItemArch, QuestArch, ITENS_QUEST_NOVO_COMECO,
    ITENS_QUEST_VIDA_ETERNA, NIVEL_MINIMO_ARCH, PEDRA_DA_IMORTALIDADE, SEPHIROT_BASE,
};
use wyd_core::dominio::personagem::Classe;
use wyd_core::modelo::personagem::ItemResumo;

fn item(indice: i16) -> ItemResumo {
    ItemResumo {
        index: indice,
        qty: 1,
        ..ItemResumo::VAZIO
    }
}

fn pronto() -> EstadoDeArch {
    let mut equip = [ItemResumo::VAZIO; 16];
    equip[2] = item(PEDRA_DA_IMORTALIDADE);
    equip[4] = item(SEPHIROT_BASE + 1);
    EstadoDeArch {
        nome: "Mortal".to_owned(),
        mortal: true,
        nivel: NIVEL_MINIMO_ARCH,
        quests: [true, true],
        equip,
        mochila: [ItemResumo::VAZIO; 64],
        vaga_1_livre: true,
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

#[test]
fn plano_do_arch_usa_classe_do_sephirot_e_slots_equipados() {
    let plano = validar_criacao_arch(&pronto()).expect("plano válido");
    assert_eq!(plano.classe, Classe::Foema);
    assert_eq!((plano.pedra_slot, plano.sephirot_slot), (2, 4));
}

#[test]
fn quests_e_criacao_recusam_cada_pre_requisito() {
    let mut estado = pronto();
    estado.mortal = false;
    assert_eq!(validar_criacao_arch(&estado), Err(ErroDeArch::NaoMortal));
    estado = pronto();
    estado.nivel = NIVEL_MINIMO_ARCH - 1;
    assert_eq!(
        validar_criacao_arch(&estado),
        Err(ErroDeArch::NivelInsuficiente)
    );
    estado = pronto();
    estado.quests = [true, false];
    assert_eq!(
        validar_criacao_arch(&estado),
        Err(ErroDeArch::QuestPendente(QuestArch::NovoComeco))
    );
    estado = pronto();
    estado.vaga_1_livre = false;
    assert_eq!(validar_criacao_arch(&estado), Err(ErroDeArch::VagaOcupada));
    estado = pronto();
    estado.equip[2] = ItemResumo::VAZIO;
    assert_eq!(
        validar_criacao_arch(&estado),
        Err(ErroDeArch::PedraNaoEquipada)
    );
    estado = pronto();
    estado.equip[4] = item(SEPHIROT_BASE + 4);
    assert_eq!(
        validar_criacao_arch(&estado),
        Err(ErroDeArch::SephirotNaoEquipado)
    );
    estado = pronto();
    estado.quests = [false, false];
    assert_eq!(
        validar_conclusao_quest_arch(&estado, QuestArch::NovoComeco),
        Err(ErroDeArch::QuestPendente(QuestArch::ProcurarVidaEterna))
    );
    assert_eq!(
        validar_conclusao_quest_arch(
            &com_objetivos(estado.clone()),
            QuestArch::ProcurarVidaEterna
        ),
        Ok(())
    );
    estado.quests = [true, false];
    assert_eq!(
        validar_conclusao_quest_arch(&estado, QuestArch::ProcurarVidaEterna),
        Err(ErroDeArch::QuestJaConcluida(QuestArch::ProcurarVidaEterna))
    );
}

#[test]
fn quest_exige_e_planeja_consumo_dos_objetivos() {
    let mut estado = pronto();
    estado.quests = [false, false];
    estado.mochila = [ItemResumo::VAZIO; 64];
    assert_eq!(
        validar_conclusao_quest_arch(&estado, QuestArch::ProcurarVidaEterna),
        Err(ErroDeArch::ObjetivoNaoCumprido(
            QuestArch::ProcurarVidaEterna
        ))
    );
    estado.mochila[3] = item(ITENS_QUEST_VIDA_ETERNA[0]);
    estado.equip[7] = item(ITENS_QUEST_VIDA_ETERNA[1]);
    let plano = planejar_conclusao_quest_arch(&estado, QuestArch::ProcurarVidaEterna)
        .expect("objetivos presentes");
    assert_eq!(
        plano,
        vec![
            ItemConsumido {
                lugar: LugarDoItemArch::Mochila,
                slot: 3,
                indice: ITENS_QUEST_VIDA_ETERNA[0],
            },
            ItemConsumido {
                lugar: LugarDoItemArch::Equipamento,
                slot: 7,
                indice: ITENS_QUEST_VIDA_ETERNA[1],
            },
        ]
    );
    assert_eq!(plano[0].slot_no_banco(), 19);
    assert_eq!(plano[1].slot_no_banco(), 7);
    estado.quests[0] = true;
    assert_eq!(
        validar_conclusao_quest_arch(&estado, QuestArch::NovoComeco),
        Err(ErroDeArch::ObjetivoNaoCumprido(QuestArch::NovoComeco))
    );
    let com_objetivos = com_objetivos(estado);
    let plano = planejar_conclusao_quest_arch(&com_objetivos, QuestArch::NovoComeco)
        .expect("8 pedras presentes");
    assert_eq!(plano.len(), 8);
    assert_eq!(plano[0].indice, ITENS_QUEST_NOVO_COMECO[0]);
    assert_eq!(plano[7].indice, ITENS_QUEST_NOVO_COMECO[7]);
}
