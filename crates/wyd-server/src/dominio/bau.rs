//! Regras puras da movimentação do baú da conta (`G-08`): depósito/saque e troca de itens.
//!
//! `H` até a captura 7662: a semântica segue o OpenWYD/Go (`handler/cargo.go` e
//! `handler/item.go::tradingItem`; C++ `_MSG_Deposit.cpp`, `_MSG_Withdraw.cpp` e
//! `_MSG_TradingItem.cpp`). Moeda do personagem e moeda do baú são pools distintos,
//! ambos limitados a 2 bilhões (`int32`); o baú é acessível só na vista de um NPC
//! `merchant=2` ou por HT (`class == 3` e skill `0x2000`). Movimento de item é troca
//! (swap) de dois slots entre equipamento (`0..=15`), mochila (`0..=59`) e baú
//! (`0..=127`); pilhas não fundem em movimento com cargo e requisitos de
//! equipamento ficam `H` nesta frente.

use wyd_core::modelo::personagem::{ItemBau, ItemResumo, PersonagemResumo};

use super::comercio_npc::LIMITE_DE_MOEDA;
use super::npc::Aviso;

/// Lugar de equipamento no fio (`ITEM_PLACE_EQUIP`).
pub const LUGAR_EQUIP: u8 = 0;
/// Lugar de mochila no fio (`ITEM_PLACE_CARRY`).
pub const LUGAR_CARRY: u8 = 1;
/// Lugar do baú da conta no fio (`ITEM_PLACE_CARGO`).
pub const LUGAR_CARGO: u8 = 2;
/// Maior slot de equipamento aceito (`0..=15`).
pub const MAX_SLOT_EQUIP: u8 = 15;
/// Maior slot de mochila aceito (`0..=59`; `MAX_CARRY - 4` no C++).
pub const MAX_SLOT_CARRY: u8 = 59;
/// Maior slot do baú aceito (`0..=127`).
pub const MAX_SLOT_CARGO: u8 = 127;
/// Bit de `LearnedSkill` que libera o baú longe do guarda (`HT`).
pub const SKILL_CARGO_REMOTO: i64 = 0x2000;

/// Direção de uma transferência de moeda com o baú.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirecaoDaMoeda {
    /// Personagem → baú (`_MSG_Deposit`).
    Depositar,
    /// Baú → personagem (`_MSG_Withdraw`).
    Sacar,
}

/// Decisão de `_MSG_Deposit`/`_MSG_Withdraw`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisaoDeMoeda {
    /// Quantia zero: sem resposta (comportamento do Go/`H`).
    Silenciosa,
    /// Responder `MessagePanel` com o aviso e não mover nada.
    Painel(Aviso),
    /// Persistir e responder o eco, `UpdateCargoCoin` e `UpdateEtc`.
    Transferir {
        /// Quantia transferida (`> 0`).
        valor: i64,
        /// Moeda do personagem depois da transferência.
        moeda_personagem_depois: i64,
        /// Moeda do baú depois da transferência.
        moeda_bau_depois: i64,
    },
}

/// Validação da transferência de moeda que não depende do saldo do baú.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidacaoDeMoeda {
    /// Quantia zero: sem resposta (comportamento do Go/`H`).
    Silenciosa,
    /// Responder `MessagePanel` com o aviso e não mover nada.
    Painel(Aviso),
    /// Pedido válido até aqui; falta consultar a moeda do baú.
    ConsultarBau,
}

/// Valida direção, quantia e saldo do personagem antes de consultar o baú.
#[must_use]
pub fn validar_moeda(
    direcao: DirecaoDaMoeda,
    parm: i32,
    moeda_personagem: i64,
) -> ValidacaoDeMoeda {
    let valor = i64::from(parm);
    if valor == 0 {
        return ValidacaoDeMoeda::Silenciosa;
    }
    match direcao {
        DirecaoDaMoeda::Depositar => {
            if !(0..=LIMITE_DE_MOEDA).contains(&valor) || valor > moeda_personagem {
                return ValidacaoDeMoeda::Painel(Aviso::DepositoInvalido);
            }
        }
        DirecaoDaMoeda::Sacar => {
            if !(0..=LIMITE_DE_MOEDA).contains(&valor) {
                return ValidacaoDeMoeda::Painel(Aviso::SaqueInvalido);
            }
            if moeda_personagem.saturating_add(valor) > LIMITE_DE_MOEDA {
                return ValidacaoDeMoeda::Painel(Aviso::LimiteDeDoisBilhoes);
            }
        }
    }
    ValidacaoDeMoeda::ConsultarBau
}

/// Decide a transferência de moeda entre personagem e baú.
///
/// Reaplica a validação sem baú; o saldo do baú só é usado depois de
/// [`ValidacaoDeMoeda::ConsultarBau`].
#[must_use]
pub fn decidir_moeda(
    direcao: DirecaoDaMoeda,
    parm: i32,
    moeda_personagem: i64,
    moeda_bau: i64,
) -> DecisaoDeMoeda {
    match validar_moeda(direcao, parm, moeda_personagem) {
        ValidacaoDeMoeda::Silenciosa => return DecisaoDeMoeda::Silenciosa,
        ValidacaoDeMoeda::Painel(aviso) => return DecisaoDeMoeda::Painel(aviso),
        ValidacaoDeMoeda::ConsultarBau => {}
    }
    let valor = i64::from(parm);
    match direcao {
        DirecaoDaMoeda::Depositar => {
            if moeda_bau.saturating_add(valor) > LIMITE_DE_MOEDA {
                return DecisaoDeMoeda::Painel(Aviso::LimiteDeDoisBilhoes);
            }
            DecisaoDeMoeda::Transferir {
                valor,
                moeda_personagem_depois: moeda_personagem - valor,
                moeda_bau_depois: moeda_bau + valor,
            }
        }
        DirecaoDaMoeda::Sacar => {
            if valor > moeda_bau {
                return DecisaoDeMoeda::Painel(Aviso::SaqueInvalido);
            }
            DecisaoDeMoeda::Transferir {
                valor,
                moeda_personagem_depois: moeda_personagem + valor,
                moeda_bau_depois: moeda_bau - valor,
            }
        }
    }
}

/// Lugar lógico validado de um slot no movimento de item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LugarDoItem {
    /// Equipamento do personagem (`inv_type = 0`).
    Equipamento,
    /// Mochila do personagem (`inv_type = 1`).
    Mochila,
    /// Baú da conta (`inv_type = 2`).
    Bau,
}

/// Lugar e slot validados de um movimento de item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDeMovimento {
    /// Lugar lógico.
    pub lugar: LugarDoItem,
    /// Slot relativo ao lugar.
    pub slot: u8,
}

impl LocalDeMovimento {
    /// `inv_type` do `SendItem`/`TradingItem` (`0` equip, `1` mochila, `2` baú).
    #[must_use]
    pub fn inv_type(self) -> u16 {
        match self.lugar {
            LugarDoItem::Equipamento => 0,
            LugarDoItem::Mochila => 1,
            LugarDoItem::Bau => 2,
        }
    }
}

/// Valida lugar e slot do `TradingItem`; fora da faixa devolve `None` (silencioso).
#[must_use]
pub fn local_de(place: u8, slot: u8) -> Option<LocalDeMovimento> {
    let lugar = match place {
        LUGAR_EQUIP if slot <= MAX_SLOT_EQUIP => LugarDoItem::Equipamento,
        LUGAR_CARRY if slot <= MAX_SLOT_CARRY => LugarDoItem::Mochila,
        LUGAR_CARGO if slot <= MAX_SLOT_CARGO => LugarDoItem::Bau,
        _ => return None,
    };
    Some(LocalDeMovimento { lugar, slot })
}

/// Decisão de `_MSG_TradingItem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecisaoDeMovimento {
    /// Slot inválido, mesmo slot ou dois slots vazios: sem resposta.
    Silenciosa,
    /// Persistir a troca e responder o eco + os dois `SendItem`.
    Mover {
        /// Origem da troca.
        origem: LocalDeMovimento,
        /// Destino da troca.
        destino: LocalDeMovimento,
        /// Item que deve existir na origem antes.
        origem_esperada: Option<ItemResumo>,
        /// Item que fica na origem depois.
        origem_resultante: Option<ItemResumo>,
        /// Item que deve existir no destino antes.
        destino_esperado: Option<ItemResumo>,
        /// Item que fica no destino depois.
        destino_resultante: Option<ItemResumo>,
    },
}

fn item_em(
    local: LocalDeMovimento,
    personagem: &PersonagemResumo,
    itens_do_bau: &[ItemBau],
) -> Option<ItemResumo> {
    let item = match local.lugar {
        LugarDoItem::Equipamento => personagem.equip[usize::from(local.slot)],
        LugarDoItem::Mochila => personagem.carry[usize::from(local.slot)],
        LugarDoItem::Bau => itens_do_bau
            .iter()
            .find(|item_bau| item_bau.slot == local.slot)
            .map_or(ItemResumo::VAZIO, |item_bau| item_bau.item),
    };
    (item.index > 0).then_some(item)
}

/// Valida lugares e slots distintos do `TradingItem` antes de consultar o baú.
#[must_use]
pub fn validar_movimento(
    dest_place: u8,
    dest_slot: u8,
    src_place: u8,
    src_slot: u8,
) -> Option<(LocalDeMovimento, LocalDeMovimento)> {
    let origem = local_de(src_place, src_slot)?;
    let destino = local_de(dest_place, dest_slot)?;
    (origem != destino).then_some((origem, destino))
}

/// Decide a troca de dois slots do `TradingItem`.
#[must_use]
pub fn decidir_movimento(
    dest_place: u8,
    dest_slot: u8,
    src_place: u8,
    src_slot: u8,
    personagem: &PersonagemResumo,
    itens_do_bau: &[ItemBau],
) -> DecisaoDeMovimento {
    let Some((origem, destino)) = validar_movimento(dest_place, dest_slot, src_place, src_slot)
    else {
        return DecisaoDeMovimento::Silenciosa;
    };
    let origem_esperada = item_em(origem, personagem, itens_do_bau);
    let destino_esperado = item_em(destino, personagem, itens_do_bau);
    if origem_esperada.is_none() && destino_esperado.is_none() {
        return DecisaoDeMovimento::Silenciosa;
    }
    DecisaoDeMovimento::Mover {
        origem,
        destino,
        origem_resultante: destino_esperado,
        destino_resultante: origem_esperada,
        origem_esperada,
        destino_esperado,
    }
}

/// `true` quando o `TradingItem` envolve o baú (`place = 2`).
#[must_use]
pub fn usa_cargo(dest_place: u8, src_place: u8) -> bool {
    dest_place == LUGAR_CARGO || src_place == LUGAR_CARGO
}

/// `true` quando o HT alcança o baú longe do guarda (`class == 3` e skill `0x2000`).
#[must_use]
pub fn acesso_remoto_ao_cargo(classe: i16, learned_skill_mask: i64) -> bool {
    classe == 3 && learned_skill_mask & SKILL_CARGO_REMOTO != 0
}

/// `true` quando o NPC é o guarda do baú (`merchant = 2`).
#[must_use]
pub fn eh_guarda_do_cargo(merchant: u8) -> bool {
    merchant == 2
}

#[cfg(test)]
mod testes;
