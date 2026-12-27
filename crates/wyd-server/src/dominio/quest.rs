//! Quest do Campo de Treinamento (`G-08`, frente 5 do §45).
//!
//! Regras da referência `_MSG_Quest.cpp:1895-2100` e `newbiequest.go`: os
//! treinadores `merchant` 36/40/41 atendem as etapas 1–3 e o chefe
//! `merchant` 100 com `grade` 16 atende a etapa 4. Cada etapa exige personagem
//! `mortal`, nível abaixo de `35` (`FREEEXP`), estágio anterior concluído e a
//! chave correspondente na mochila. As etapas 1–3 preservam a chave; a etapa 4
//! consome o emblema (`524`) e entrega uma recompensa aleatória. O `confirm` do
//! pacote é ignorado.
//!
//! `H` até a captura 7662: o bônus/refino de equipamento das etapas 2–3 usa
//! `SetItemBonus` (efeitos não persistidos no modelo atual; só o refino `+3`
//! da etapa 3 é gravado), `SendScore`/`SendAffect`/`UpdateCarry` não têm
//! payload e o limite de mochila é 60 slots (o legado usa `activeCarryLimit`).
//! O NPC custom `TrainerChief` cai no chefe por fallback de `template_name`
//! porque o template da seed não tem `EF_GRADE0 = 16`.

use super::npc::{ErroNpc, NpcPronto};

mod decisao;
mod dialogo;

pub use decisao::decidir_quest;

/// Código da quest em `content.quest`/`game.character_quest`.
pub const QUEST_CODE: &str = "campo_de_treinamento";
/// Nível em que o legado recusa a quest (`FREEEXP`).
pub const NIVEL_LIMITE: i32 = 35;
/// Slots de mochila considerados (`Carry[0..59]`).
pub const SLOTS_MOCHILA: usize = 60;
/// Chave exigida em cada etapa (`newbieSteps[i].key`).
const CHAVES: [i16; 4] = [451, 452, 453, 524];
const CAIXA_DE_CURA: i16 = 682;
const CAIXA_QUANTIDADE: i32 = 20;
const RECOMPENSAS_CHEFE: [i16; 3] = [CAIXA_DE_CURA, 481, 652];
const REFINO_ETAPA_3: u8 = 3;
const GRUPO_MORTAL: u8 = 36;
const GRUPO_TREINADOR_2: u8 = 40;
const GRUPO_TREINADOR_3: u8 = 41;
const GRUPO_CHEFE: u8 = 100;
const GRADE_CHEFE: u8 = 16;

/// Etapa do Campo de Treinamento (1–4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estagio {
    /// Treinador 1 (`merchant=36`), chave 451.
    Um,
    /// Treinador 2 (`merchant=40`), chave 452.
    Dois,
    /// Treinador 3 (`merchant=41`), chave 453.
    Tres,
    /// Chefe (`merchant=100`, `grade=16`), emblema 524.
    Quatro,
}

impl Estagio {
    /// Número da etapa (`1`–`4`).
    #[must_use]
    pub const fn numero(self) -> u8 {
        match self {
            Self::Um => 1,
            Self::Dois => 2,
            Self::Tres => 3,
            Self::Quatro => 4,
        }
    }
}

/// Estágio concluído do personagem (`0` = nenhum, `4` = quest completa).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progresso(u8);

impl Progresso {
    /// Sem nenhuma etapa concluída.
    pub const INICIAL: Self = Self(0);

    /// Constrói o progresso para `0..=4`.
    #[must_use]
    pub const fn de_etapas(etapas: u8) -> Option<Self> {
        if etapas <= 4 {
            Some(Self(etapas))
        } else {
            None
        }
    }

    /// Quantidade de etapas concluídas (`0`–`4`).
    #[must_use]
    pub const fn etapas(self) -> u8 {
        self.0
    }
}

/// Estado lido para a quest: progresso e se o personagem é `mortal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoDaQuest {
    /// Etapas já concluídas.
    pub progresso: Progresso,
    /// `ClassMaster == MORTAL`.
    pub mortal: bool,
}

impl Default for EstadoDaQuest {
    fn default() -> Self {
        Self {
            progresso: Progresso::INICIAL,
            mortal: true,
        }
    }
}

use wyd_core::modelo::personagem::ItemResumo;

/// Onde a mudança de item acontece no inventário lógico.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LugarDoItem {
    /// `Carry[0..59]`.
    Mochila,
    /// `Equip[1..7]` (a etapa 3 lê a arma em `Equip[6]`).
    Equipamento,
}

/// Mudança de um slot com CAS entre o item esperado e o resultante.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MudancaDeItem {
    /// Lado do inventário.
    pub lugar: LugarDoItem,
    /// Posição no lado informado (mochila `0..59`, equipamento `0..15`).
    pub slot: u8,
    /// Item que deve existir antes (`None` exige vazio).
    pub esperado: Option<ItemResumo>,
    /// Item que fica depois (`None` remove).
    pub resultado: Option<ItemResumo>,
}

impl MudancaDeItem {
    /// Slot em `game.character_item` (`0..15` equip, `16..79` mochila).
    #[must_use]
    pub const fn slot_no_banco(self) -> u8 {
        match self.lugar {
            LugarDoItem::Mochila => 16 + self.slot,
            LugarDoItem::Equipamento => self.slot,
        }
    }
}

/// Resultado da interação de quest com o NPC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcaoDeQuest {
    /// Responder apenas a fala do NPC (`MessageChat`).
    Fala(&'static str),
    /// Concluir a etapa, persistir e responder fala, painel e `SendItem`.
    Concluir {
        /// Etapa concluída.
        estagio: Estagio,
        /// Progresso depois da conclusão.
        progresso_novo: Progresso,
        /// Fala de conclusão (`MessageChat`).
        fala: &'static str,
        /// Painel de recompensa (`MessagePanel`).
        recompensa: &'static str,
        /// `true` quando a recompensa de item não coube na mochila.
        sem_espaco: bool,
        /// Alterações de itens a persistir e refletir no fio.
        mudancas: Vec<MudancaDeItem>,
    },
}

/// Identifica o estágio pelo NPC; `merchant=100` só é chefe com `grade=16` ou
/// pelo fallback do template custom `TrainerChief` (`H`).
#[must_use]
pub fn estagio_do_npc(npc: &NpcPronto) -> Option<Estagio> {
    match npc.merchant {
        GRUPO_MORTAL => Some(Estagio::Um),
        GRUPO_TREINADOR_2 => Some(Estagio::Dois),
        GRUPO_TREINADOR_3 => Some(Estagio::Tres),
        GRUPO_CHEFE if npc.grade == GRADE_CHEFE || npc.template_name == "TrainerChief" => {
            Some(Estagio::Quatro)
        }
        _ => None,
    }
}

/// Valida o asset de diálogo no preparo dos NPCs.
///
/// # Errors
///
/// Devolve [`ErroNpc::DialogoInvalido`] se o asset estiver ausente ou inválido.
pub fn validar_dialogos() -> Result<(), ErroNpc> {
    dialogo::validar()
}

#[cfg(test)]
mod testes;
