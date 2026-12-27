//! Decisões puras de compra e venda de loja de NPC (`G-08`).

use wyd_core::modelo::personagem::ItemResumo;

use super::super::basemob::EF_SANC;
use super::super::npc::{Aviso, ItemLoja, SLOTS_DE_LOJA};
use super::{
    CatalogoDeLoja, CARRY_VENDAVEL, ITENS_PROIBIDOS, LIMITE_DE_MOEDA, MAX_CARRY, MAX_EQUIP,
    TIPO_CARRY, TIPO_EQUIP,
};

/// Lado do inventário informado por `Sell.my_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LadoDaVenda {
    /// Equipamento (`my_type = 0`, `my_pos` em `1..15`).
    Equipamento,
    /// Mochila (`my_type = 1`, `my_pos` em `0..59`).
    Mochila,
}

impl LadoDaVenda {
    /// Valida `my_type`/`my_pos` do `Sell`; `my_type = 2` (cargo) e demais
    /// valores ficam silenciosos (`H`).
    #[must_use]
    pub fn de(my_type: i16, my_pos: i16) -> Option<Self> {
        match my_type {
            TIPO_EQUIP if (1..MAX_EQUIP as i16).contains(&my_pos) => Some(Self::Equipamento),
            TIPO_CARRY if (0..CARRY_VENDAVEL as i16).contains(&my_pos) => Some(Self::Mochila),
            _ => None,
        }
    }

    /// Slot correspondente em `game.character_item` (`0..15` equip, `16..79` carry).
    #[must_use]
    pub fn slot_no_banco(self, my_pos: i16) -> u8 {
        match self {
            Self::Equipamento => my_pos as u8,
            Self::Mochila => 16 + my_pos as u8,
        }
    }
}

/// Valida as posições de `Buy`: `target_inven_pos` é o slot da lista (`0..26`)
/// e `my_inven_pos` é o slot da mochila (`0..63`); `H` até a captura 7662
/// (o legado pode enviar o slot do template; a decisão desta frente é o
/// índice posicional da lista).
#[must_use]
pub fn posicao_de_compra_valida(target_inven_pos: i16, my_inven_pos: i16) -> bool {
    (0..SLOTS_DE_LOJA as i16).contains(&target_inven_pos)
        && (0..MAX_CARRY as i16).contains(&my_inven_pos)
}

/// Converte o item de loja em item persistível: `qty` vem de `quantity` e o
/// refino, do par `EF_SANC` (`43`) com valor `0..=15`; os demais efeitos não
/// têm coluna em `game.character_item` e ficam `H` até a captura 7662.
#[must_use]
pub fn item_resumo_de_loja(item: &ItemLoja) -> ItemResumo {
    let refine = item
        .efeitos
        .iter()
        .find(|par| par[0] == EF_SANC && par[1] <= 15)
        .map_or(0, |par| par[1]);
    ItemResumo {
        index: item.item_index,
        qty: i32::from(item.quantity),
        refine,
        ancient: false,
        gem_effect: 0,
        gem_value: 0,
        flags: 0,
    }
}

/// Decisão de `Buy` depois da validação de mercador e vista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecisaoDeCompra {
    /// Item fora do catálogo: sem resposta.
    RecusaSilenciosa,
    /// Responder `MessagePanel` com o aviso.
    Painel(Aviso),
    /// Slot ocupado: reenviar o item real via `SendItem` sem debitar.
    ReenviarSlot(ItemResumo),
    /// Debita `preco` e grava `item` no slot de mochila.
    Comprar {
        /// Item novo no formato persistível.
        item: ItemResumo,
        /// Preço debitado da moeda.
        preco: i64,
        /// Saldo depois da compra.
        moeda_depois: i64,
    },
}

/// Decide a compra de um slot de loja para o saldo e o slot de destino atuais.
#[must_use]
pub fn decidir_compra(
    destino: Option<ItemResumo>,
    item_loja: &ItemLoja,
    moeda: i64,
    catalogo: &CatalogoDeLoja,
) -> DecisaoDeCompra {
    if !catalogo.contem(item_loja.item_index) {
        return DecisaoDeCompra::RecusaSilenciosa;
    }
    if let Some(atual) = destino.filter(|item| item.index > 0) {
        return DecisaoDeCompra::ReenviarSlot(atual);
    }
    let Some(preco) = catalogo.preco_compra(item_loja.item_index) else {
        return DecisaoDeCompra::RecusaSilenciosa;
    };
    if preco > moeda {
        return DecisaoDeCompra::Painel(Aviso::SemDinheiro);
    }
    DecisaoDeCompra::Comprar {
        item: item_resumo_de_loja(item_loja),
        preco,
        moeda_depois: moeda - preco,
    }
}

/// Decisão de `Sell` depois da validação de tipo/posição e mercador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecisaoDeVenda {
    /// Item vazio, proibido ou fora do catálogo: sem resposta.
    RecusaSilenciosa,
    /// Responder `MessagePanel` com o aviso.
    Painel(Aviso),
    /// Limpa o slot e credita `preco` (saldo saturado em [`LIMITE_DE_MOEDA`]).
    Vender {
        /// Preço creditado.
        preco: i64,
        /// Saldo depois da venda.
        moeda_depois: i64,
    },
}

/// Decide a venda de um item do inventário para o saldo atual.
#[must_use]
pub fn decidir_venda(item: ItemResumo, moeda: i64, catalogo: &CatalogoDeLoja) -> DecisaoDeVenda {
    if item.index <= 0 || ITENS_PROIBIDOS.contains(&item.index) {
        return DecisaoDeVenda::RecusaSilenciosa;
    }
    if !catalogo.contem(item.index) {
        return DecisaoDeVenda::RecusaSilenciosa;
    }
    if catalogo.volatil(item.index) {
        return DecisaoDeVenda::Painel(Aviso::PocaoNaoVendavel);
    }
    let Some(preco) = catalogo.preco_venda(item.index) else {
        return DecisaoDeVenda::RecusaSilenciosa;
    };
    DecisaoDeVenda::Vender {
        preco,
        moeda_depois: moeda.saturating_add(preco).min(LIMITE_DE_MOEDA),
    }
}
