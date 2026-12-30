//! Decisão de fala, oferta/conclusão das quests e criação do Arch nos NPCs.
//!
//! `H` até a captura 7662: a captura A1 só traz handshake/login. O roteamento
//! usa `merchant` custom (`131` Oráculo, `132` Rei), e os textos vêm do cliente
//! 7662 (`QuestContents2`, `QuestMessage`, `strdef`) e da referência OpenWYD
//! (`_MSG_Quest.cpp`, `kingArch`/`compSephi`). A regra de pré-requisitos é a de
//! `wyd_core::dominio::arch`; aqui só se escolhe a próxima ação e a fala.

use std::sync::OnceLock;

use wyd_core::dominio::arch::{
    validar_abertura_quest_arch, validar_conclusao_quest_arch, validar_criacao_arch, CriacaoDeArch,
    ErroDeArch, EstadoDeArch, QuestArch,
};

use super::dialogo;
use super::npc::{ErroNpc, NpcPronto};

/// `merchant` do Oráculo que oferece/conclui as duas quests oficiais (`H`).
pub const MERCHANT_ORACULO: u8 = 131;
/// `merchant` do Rei que oferece e cria o Arch (`H`).
pub const MERCHANT_REI: u8 = 132;

const TEXTOS_TSV: &str = include_str!("../../assets/npc/arch_dialogo.tsv");
const CHAVES: [&str; 13] = [
    "quest1_oferta",
    "quest1_conclusao",
    "quest2_oferta",
    "quest2_conclusao",
    "quest_finalizada",
    "nivel_insuficiente",
    "nao_mortal",
    "arch_oferta",
    "arch_sucesso",
    "arch_sem_vaga",
    "arch_sem_itens",
    "arch_quest_pendente",
    "quest_sem_itens",
];

type Textos = [&'static str; 13];

fn carregar() -> Result<Textos, String> {
    dialogo::carregar(TEXTOS_TSV, &CHAVES)
}

fn textos() -> Result<&'static Textos, ErroNpc> {
    static TEXTOS: OnceLock<Result<Textos, String>> = OnceLock::new();
    dialogo::obter(&TEXTOS, carregar)
}

fn texto(indice: usize) -> Result<&'static str, ErroNpc> {
    Ok(textos()?[indice])
}

/// Valida o asset de diálogo das quests/Arch no preparo (fail-closed no boot).
pub(super) fn validar() -> Result<(), ErroNpc> {
    textos().map(|_| ())
}

/// Papel do NPC no fluxo Mortal→Arch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcDeArch {
    /// Oráculo: oferece e conclui as duas quests oficiais.
    Oraculo,
    /// Rei: oferece e cria o Arch.
    Rei,
}

/// Identifica o NPC pelo `merchant` custom.
#[must_use]
pub fn funcao_do_npc(npc: &NpcPronto) -> Option<NpcDeArch> {
    match npc.merchant {
        MERCHANT_ORACULO => Some(NpcDeArch::Oraculo),
        MERCHANT_REI => Some(NpcDeArch::Rei),
        _ => None,
    }
}

/// Ação decidida para `_MSG_Quest` (`confirm=0` fala/oferta; `confirm!=0` conclui/cria).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoDeArchNpc {
    /// Responder fala do NPC sem persistir.
    Fala(&'static str),
    /// Concluir a quest oficial pendente.
    Concluir(QuestArch),
    /// Criar o Arch com a Pedra e o Sephirot equipados.
    Criar(CriacaoDeArch),
}

/// Traduz a recusa tipada do fluxo Arch para a fala do NPC.
///
/// # Errors
///
/// Devolve [`ErroNpc::DialogoInvalido`] se o asset de diálogo não carrega.
pub fn fala_de_recusa(erro: ErroDeArch) -> Result<&'static str, ErroNpc> {
    match erro {
        ErroDeArch::NaoMortal => texto(6),
        ErroDeArch::NivelInsuficiente => texto(5),
        ErroDeArch::QuestPendente(_) => texto(11),
        ErroDeArch::QuestJaConcluida(_) => texto(4),
        ErroDeArch::ObjetivoNaoCumprido(_) => texto(12),
        ErroDeArch::VagaOcupada => texto(9),
        ErroDeArch::PedraNaoEquipada | ErroDeArch::SephirotNaoEquipado => texto(10),
    }
}

/// Fala de conclusão da quest oficial.
///
/// # Errors
///
/// Devolve [`ErroNpc::DialogoInvalido`] se o asset de diálogo não carrega.
pub fn fala_conclusao_quest(quest: QuestArch) -> Result<&'static str, ErroNpc> {
    match quest {
        QuestArch::ProcurarVidaEterna => texto(1),
        QuestArch::NovoComeco => texto(3),
    }
}

/// Fala de sucesso da criação do Arch.
///
/// # Errors
///
/// Devolve [`ErroNpc::DialogoInvalido`] se o asset de diálogo não carrega.
pub fn fala_sucesso_arch() -> Result<&'static str, ErroNpc> {
    texto(8)
}

fn fala_de_erro(erro: ErroDeArch) -> Result<AcaoDeArchNpc, ErroNpc> {
    Ok(AcaoDeArchNpc::Fala(fala_de_recusa(erro)?))
}

/// Decide a ação do Oráculo ou do Rei para o estado atual e o `confirm` do pacote.
///
/// # Errors
///
/// Devolve [`ErroNpc::DialogoInvalido`] se o asset de diálogo não carrega.
pub fn decidir_arch_npc(
    funcao: NpcDeArch,
    estado: &EstadoDeArch,
    confirm: i32,
) -> Result<AcaoDeArchNpc, ErroNpc> {
    match funcao {
        NpcDeArch::Oraculo => {
            let pendente = if !estado.quests[0] {
                Some(QuestArch::ProcurarVidaEterna)
            } else if !estado.quests[1] {
                Some(QuestArch::NovoComeco)
            } else {
                None
            };
            let Some(quest) = pendente else {
                return Ok(AcaoDeArchNpc::Fala(texto(4)?));
            };
            if confirm == 0 {
                if let Err(erro) = validar_abertura_quest_arch(estado, quest) {
                    return fala_de_erro(erro);
                }
                let oferta = match quest {
                    QuestArch::ProcurarVidaEterna => 0,
                    QuestArch::NovoComeco => 2,
                };
                Ok(AcaoDeArchNpc::Fala(texto(oferta)?))
            } else {
                if let Err(erro) = validar_conclusao_quest_arch(estado, quest) {
                    return fala_de_erro(erro);
                }
                Ok(AcaoDeArchNpc::Concluir(quest))
            }
        }
        NpcDeArch::Rei => match validar_criacao_arch(estado) {
            Ok(criacao) if confirm != 0 => Ok(AcaoDeArchNpc::Criar(criacao)),
            Ok(_) => Ok(AcaoDeArchNpc::Fala(texto(7)?)),
            Err(erro) => fala_de_erro(erro),
        },
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use wyd_core::dominio::arch::{PEDRA_DA_IMORTALIDADE, SEPHIROT_BASE};
    use wyd_core::modelo::personagem::ItemResumo;

    fn estado_base() -> EstadoDeArch {
        let mut mochila = [ItemResumo::VAZIO; 64];
        for (slot, indice) in [1741, 1740, 1744, 1745, 1746, 1747, 1748, 1749, 1750, 1751]
            .into_iter()
            .enumerate()
        {
            mochila[slot] = ItemResumo {
                index: indice,
                qty: 1,
                ..ItemResumo::VAZIO
            };
        }
        EstadoDeArch {
            nome: "Mortal".to_owned(),
            mortal: true,
            nivel: 300,
            quests: [false, false],
            equip: [ItemResumo::VAZIO; 16],
            mochila,
            vaga_1_livre: true,
        }
    }

    #[test]
    fn asset_carrega_e_valida() {
        validar().expect("asset de diálogo Arch");
    }

    #[test]
    fn oraculo_oferece_conclui_na_ordem_e_recusa_nivel() {
        let mut estado = estado_base();
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Oraculo, &estado, 0).expect("oferta 1"),
            AcaoDeArchNpc::Fala(
                "Junte as Pedras da Imortalidade de Fênix e Unicórnio e entregue-as para o Oráculo."
            )
        );
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Oraculo, &estado, 1).expect("conclusão 1"),
            AcaoDeArchNpc::Concluir(QuestArch::ProcurarVidaEterna)
        );
        estado.quests[0] = true;
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Oraculo, &estado, 0).expect("oferta 2"),
            AcaoDeArchNpc::Fala(
                "Junte os 8 elementos de Sephira mais o GOLD necessário e vá para o Mestre de Skill de Armia."
            )
        );
        estado.quests[1] = true;
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Oraculo, &estado, 1).expect("finalizada"),
            AcaoDeArchNpc::Fala("Quest finalizada.")
        );
        let mut baixo = estado_base();
        baixo.nivel = 299;
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Oraculo, &baixo, 1).expect("nível"),
            AcaoDeArchNpc::Fala(
                "Disposto a seguir o caminho da vida eterna? Evolua antes seu nível."
            )
        );
        let mut sem_itens = estado_base();
        sem_itens.mochila = [ItemResumo::VAZIO; 64];
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Oraculo, &sem_itens, 0).expect("oferta sem itens"),
            AcaoDeArchNpc::Fala(
                "Junte as Pedras da Imortalidade de Fênix e Unicórnio e entregue-as para o Oráculo."
            )
        );
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Oraculo, &sem_itens, 1).expect("recusa sem itens"),
            AcaoDeArchNpc::Fala("Traga os itens exigidos pela quest para concluí-la.")
        );
    }

    #[test]
    fn rei_exige_quests_e_itens_e_cria_com_confirm() {
        let mut estado = estado_base();
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Rei, &estado, 1).expect("quests"),
            AcaoDeArchNpc::Fala("Conclua as quests oficiais para criar o Arch.")
        );
        estado.quests = [true, true];
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Rei, &estado, 1).expect("sem itens"),
            AcaoDeArchNpc::Fala("Equipe a Pedra da Imortalidade e o Sephirot para criar o Arch.")
        );
        estado.equip[2] = ItemResumo {
            index: PEDRA_DA_IMORTALIDADE,
            qty: 1,
            ..ItemResumo::VAZIO
        };
        estado.equip[5] = ItemResumo {
            index: SEPHIROT_BASE,
            qty: 1,
            ..ItemResumo::VAZIO
        };
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Rei, &estado, 0).expect("oferta"),
            AcaoDeArchNpc::Fala("Deseja criar o Arch com a Pedra da Imortalidade e Sephirot?")
        );
        let AcaoDeArchNpc::Criar(criacao) =
            decidir_arch_npc(NpcDeArch::Rei, &estado, 1).expect("criar")
        else {
            panic!("esperada criação");
        };
        assert_eq!((criacao.pedra_slot, criacao.sephirot_slot), (2, 5));
        estado.vaga_1_livre = false;
        assert_eq!(
            decidir_arch_npc(NpcDeArch::Rei, &estado, 1).expect("vaga"),
            AcaoDeArchNpc::Fala("Não há espaço para o Arch. Exclua um personagem.")
        );
    }
}
