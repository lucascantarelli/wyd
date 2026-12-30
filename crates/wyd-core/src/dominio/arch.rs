//! Regra pura de criação do Arch a partir do Mortal.
//!
//! Fonte: `planejamento-0.1.0/wyd/sistemas/quests.md` §5,
//! `planejamento-0.1.0/wyd/classes.md` §4 e `planejamento-0.1.0/wyd/progressao.md` §1.
//! Exige Mortal nível 300+, as duas quests de transformação concluídas e os itens
//! Pedra da Imortalidade e Sephirot equipados; o Sephirot escolhe a classe do
//! Arch. A vaga 1 precisa estar livre. O Arch nasce nível 1, sem equipamento
//! além do rosto e do kill mark, e os dois itens são consumidos no sucesso.

pub use crate::dominio::arch_consumo::{ConsumoDeArch, CriacaoDeArchGravada};
use crate::dominio::personagem::Classe;
use crate::modelo::personagem::ItemResumo;

/// Nível mínimo do Mortal para as quests e para criar o Arch (`classes.md` §4).
pub const NIVEL_MINIMO_ARCH: i32 = 300;
/// Vaga fixa do Arch na conta.
pub const VAGA_ARCH: i16 = 1;
/// Item da Pedra da Imortalidade no catálogo.
pub const PEDRA_DA_IMORTALIDADE: i16 = 1742;
/// Primeiro item do catálogo da família Sephirot (TransKnight).
pub const SEPHIROT_BASE: i16 = 1760;
/// Código da primeira quest de transformação.
pub const QUEST_A_PROCURA_DA_VIDA_ETERNA: &str = "a_procura_da_vida_eterna";
/// Código da segunda quest de transformação.
pub const QUEST_UM_NOVO_COMECO: &str = "um_novo_comeco";
/// Almas exigidas por "A procura da vida eterna": Fênix e Unicórnio.
pub const ITENS_QUEST_VIDA_ETERNA: [i16; 2] = [1741, 1740];
/// Pedras exigidas por "Um novo começo": os 8 elementos de Sephira (`1744..=1751`).
pub const ITENS_QUEST_NOVO_COMECO: [i16; 8] = [1744, 1745, 1746, 1747, 1748, 1749, 1750, 1751];

/// Quest da cadeia oficial de criação do Arch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestArch {
    /// "A procura da vida eterna".
    ProcurarVidaEterna,
    /// "Um novo começo".
    NovoComeco,
}

impl QuestArch {
    /// As duas quests, na ordem obrigatória.
    pub const TODAS: [Self; 2] = [Self::ProcurarVidaEterna, Self::NovoComeco];

    /// Código estável em `content.quest`/`game.character_quest`.
    #[must_use]
    pub const fn codigo(self) -> &'static str {
        match self {
            Self::ProcurarVidaEterna => QUEST_A_PROCURA_DA_VIDA_ETERNA,
            Self::NovoComeco => QUEST_UM_NOVO_COMECO,
        }
    }

    /// Nome exibido na referência documental.
    #[must_use]
    pub const fn nome(self) -> &'static str {
        match self {
            Self::ProcurarVidaEterna => "A procura da vida eterna",
            Self::NovoComeco => "Um novo começo",
        }
    }

    /// Posição na ordem fixa (`0` ou `1`).
    #[must_use]
    pub const fn indice(self) -> usize {
        match self {
            Self::ProcurarVidaEterna => 0,
            Self::NovoComeco => 1,
        }
    }

    /// Itens que precisam estar no Mortal (equipamento ou mochila) para concluir.
    #[must_use]
    pub const fn itens(self) -> &'static [i16] {
        match self {
            Self::ProcurarVidaEterna => &ITENS_QUEST_VIDA_ETERNA,
            Self::NovoComeco => &ITENS_QUEST_NOVO_COMECO,
        }
    }
}

/// Onde o item consumido pela quest estava no Mortal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LugarDoItemArch {
    /// Equipamento (`slot` 1..=15).
    Equipamento,
    /// Mochila (`slot` 0..=63 no `Carry`).
    Mochila,
}

/// Item a consumir na conclusão de uma quest oficial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemConsumido {
    /// Lugar de origem.
    pub lugar: LugarDoItemArch,
    /// Slot local no lugar de origem (`Equip[slot]` ou `Carry[slot]`).
    pub slot: u8,
    /// Índice do item no catálogo.
    pub indice: i16,
}

impl ItemConsumido {
    /// Slot persistido em `game.character_item` (`1..=15` equipamento, `16..=79` mochila).
    #[must_use]
    pub const fn slot_no_banco(self) -> i16 {
        match self.lugar {
            LugarDoItemArch::Equipamento => self.slot as i16,
            LugarDoItemArch::Mochila => 16 + self.slot as i16,
        }
    }
}

/// Recusa tipada do fluxo Mortal→Arch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroDeArch {
    /// O personagem não é Mortal.
    NaoMortal,
    /// Nível abaixo de 300.
    NivelInsuficiente,
    /// Quest obrigatória ainda não concluída.
    QuestPendente(QuestArch),
    /// Quest já concluída uma vez (transformação é irrepetível).
    QuestJaConcluida(QuestArch),
    /// Pedra da Imortalidade não está equipada.
    PedraNaoEquipada,
    /// Sephirot válido não está equipado.
    SephirotNaoEquipado,
    /// A vaga 1 da conta já está ocupada.
    VagaOcupada,
    /// Faltam itens exigidos para concluir a quest.
    ObjetivoNaoCumprido(QuestArch),
}

/// Estado lido para decidir quests e criação do Arch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstadoDeArch {
    /// Nome do Mortal, repetido no Arch.
    pub nome: String,
    /// `tier == mortal`.
    pub mortal: bool,
    /// Nível atual do Mortal.
    pub nivel: i32,
    /// Quests concluídas na ordem [`QuestArch::TODAS`].
    pub quests: [bool; 2],
    /// Equipamento do Mortal (`Equip[16]`).
    pub equip: [ItemResumo; 16],
    /// Mochila do Mortal (`Carry[64]`, slots persistidos `16..=79`).
    pub mochila: [ItemResumo; 64],
    /// `true` quando a conta não tem personagem vivo na vaga 1.
    pub vaga_1_livre: bool,
}

/// Plano validado de criação do Arch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CriacaoDeArch {
    /// Classe do Arch, escolhida pelo Sephirot equipado.
    pub classe: Classe,
    /// Slot de equipamento da Pedra da Imortalidade a consumir.
    pub pedra_slot: u8,
    /// Slot de equipamento do Sephirot a consumir.
    pub sephirot_slot: u8,
}

fn validar_mortal_nivel(estado: &EstadoDeArch) -> Result<(), ErroDeArch> {
    if !estado.mortal {
        return Err(ErroDeArch::NaoMortal);
    }
    if estado.nivel < NIVEL_MINIMO_ARCH {
        return Err(ErroDeArch::NivelInsuficiente);
    }
    Ok(())
}

/// Valida os pré-requisitos da quest sem olhar os itens de objetivo (oferta).
///
/// # Errors
///
/// Devolve [`ErroDeArch`] quando o personagem não é Mortal, está abaixo do
/// nível mínimo, tenta a segunda quest antes da primeira ou repete uma quest.
pub fn validar_abertura_quest_arch(
    estado: &EstadoDeArch,
    quest: QuestArch,
) -> Result<(), ErroDeArch> {
    validar_mortal_nivel(estado)?;
    if quest == QuestArch::NovoComeco && !estado.quests[0] {
        return Err(ErroDeArch::QuestPendente(QuestArch::ProcurarVidaEterna));
    }
    if estado.quests[quest.indice()] {
        return Err(ErroDeArch::QuestJaConcluida(quest));
    }
    Ok(())
}

/// Planeja o consumo dos itens de objetivo da quest, se todos estiverem presentes.
///
/// O GOLD de "Um novo começo" fica fora da regra (`H` em `lacunas.md` §48).
///
/// # Errors
///
/// Devolve [`ErroDeArch`] pelos pré-requisitos de [`validar_abertura_quest_arch`]
/// ou [`ErroDeArch::ObjetivoNaoCumprido`] quando falta algum item.
pub fn planejar_conclusao_quest_arch(
    estado: &EstadoDeArch,
    quest: QuestArch,
) -> Result<Vec<ItemConsumido>, ErroDeArch> {
    validar_abertura_quest_arch(estado, quest)?;
    quest
        .itens()
        .iter()
        .map(|&indice| {
            localizar_item(estado, indice)
                .map(|(lugar, slot)| ItemConsumido {
                    lugar,
                    slot,
                    indice,
                })
                .ok_or(ErroDeArch::ObjetivoNaoCumprido(quest))
        })
        .collect()
}

/// Valida a conclusão de uma das quests de transformação, exigindo os itens de objetivo.
///
/// # Errors
///
/// Devolve [`ErroDeArch`] quando o personagem não é Mortal, está abaixo do
/// nível mínimo, tenta a segunda quest antes da primeira, repete uma quest
/// ou não traz os itens exigidos.
pub fn validar_conclusao_quest_arch(
    estado: &EstadoDeArch,
    quest: QuestArch,
) -> Result<(), ErroDeArch> {
    planejar_conclusao_quest_arch(estado, quest).map(|_| ())
}

fn localizar_item(estado: &EstadoDeArch, indice: i16) -> Option<(LugarDoItemArch, u8)> {
    if let Some(slot) = slot_equipado(&estado.equip, indice) {
        return Some((LugarDoItemArch::Equipamento, slot));
    }
    estado
        .mochila
        .iter()
        .enumerate()
        .find(|(_, item)| item.index == indice && item.qty > 0)
        .and_then(|(slot, _)| {
            u8::try_from(slot)
                .ok()
                .map(|slot| (LugarDoItemArch::Mochila, slot))
        })
}

fn slot_equipado(equip: &[ItemResumo; 16], indice: i16) -> Option<u8> {
    equip
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, item)| item.index == indice && item.qty > 0)
        .and_then(|(slot, _)| u8::try_from(slot).ok())
}

fn classe_do_sephirot(indice: i16) -> Option<Classe> {
    let posicao = usize::try_from(indice - SEPHIROT_BASE).ok()?;
    Classe::TODAS.get(posicao).copied()
}

/// Valida os pré-requisitos oficiais e monta o plano de criação do Arch.
///
/// # Errors
///
/// Devolve [`ErroDeArch`] quando o Mortal, o nível, as quests, a vaga 1 ou os
/// itens equipados não atendem aos requisitos.
pub fn validar_criacao_arch(estado: &EstadoDeArch) -> Result<CriacaoDeArch, ErroDeArch> {
    validar_mortal_nivel(estado)?;
    for quest in QuestArch::TODAS {
        if !estado.quests[quest.indice()] {
            return Err(ErroDeArch::QuestPendente(quest));
        }
    }
    if !estado.vaga_1_livre {
        return Err(ErroDeArch::VagaOcupada);
    }
    let pedra_slot =
        slot_equipado(&estado.equip, PEDRA_DA_IMORTALIDADE).ok_or(ErroDeArch::PedraNaoEquipada)?;
    let (sephirot_slot, classe) = estado
        .equip
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, item)| item.qty > 0)
        .find_map(|(slot, item)| {
            classe_do_sephirot(item.index)
                .and_then(|classe| u8::try_from(slot).ok().map(|slot| (slot, classe)))
        })
        .ok_or(ErroDeArch::SephirotNaoEquipado)?;
    Ok(CriacaoDeArch {
        classe,
        pedra_slot,
        sephirot_slot,
    })
}
