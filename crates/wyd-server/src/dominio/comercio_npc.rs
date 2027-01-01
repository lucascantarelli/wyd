//! Regras puras de comércio de NPC (`Buy`/`Sell` da loja, `G-08`).
//!
//! Preços: `content.item_catalog.base_price` com override global de
//! `game.item_price` (linha mais recente por item até a migração `0041`); a
//! venda sem override segue a fórmula do legado (`H` até a captura 7662):
//! `price/4`, metade acima de `10000`, dois terços acima de `5000`. Itens com
//! `ef_volatile` em `effect_names` não podem ser vendidos. O domínio cuida só
//! das decisões e da conversão para [`ItemResumo`]; socket, SQL e sessão ficam
//! nas bordas.

use std::collections::BTreeMap;

use super::npc::ErroNpc;

mod decisoes;
pub use decisoes::{
    decidir_compra, decidir_venda, item_resumo_de_loja, posicao_de_compra_valida, DecisaoDeCompra,
    DecisaoDeVenda, LadoDaVenda,
};

/// Teto do saldo de moeda do personagem (`i32` do fio e do C++ legado).
pub const LIMITE_DE_MOEDA: i64 = 2_000_000_000;
/// Slots de mochila no personagem.
pub const MAX_CARRY: usize = 64;
/// Slots de equipamento no personagem.
pub const MAX_EQUIP: usize = 16;
/// Slots de mochila vendáveis (`Carry[0..59]`; `60..63` ficam fora por `H`).
pub const CARRY_VENDAVEL: usize = 60;
/// Tipo de inventário `EQUIP` no `Sell` (`my_type = 0`).
pub const TIPO_EQUIP: i16 = 0;
/// Tipo de inventário `CARRY` no `Sell` (`my_type = 1`).
pub const TIPO_CARRY: i16 = 1;
/// Itens que o legado recusa silenciosamente na venda (`_MSG_Sell.cpp`).
pub const ITENS_PROIBIDOS: [i16; 3] = [3193, 3194, 747];

/// Linha crua do catálogo combinada com o override de preço (`wyd-db`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinhaDeCatalogo {
    /// `content.item_catalog.item_index`.
    pub item_index: i32,
    /// `content.item_catalog.base_price`.
    pub base_price: i64,
    /// `game.item_price.buy_price` do override global, se houver.
    pub compra_override: Option<i64>,
    /// `game.item_price.sell_price` do override global, se houver.
    pub venda_override: Option<i64>,
    /// `true` quando `effect_names` contém `ef_volatile` (`H`).
    pub volatil: bool,
    /// Grau do item no cliente (`content.item_catalog.grade`, 0–26).
    pub grade: i16,
}

/// Preços e atributos de um item do catálogo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDeCatalogo {
    /// Preço-base de `content.item_catalog`.
    pub base_price: i64,
    /// Override global de compra, se houver.
    pub compra_override: Option<i64>,
    /// Override global de venda, se houver.
    pub venda_override: Option<i64>,
    /// `true` quando o item é volátil (`ef_volatile`).
    pub volatil: bool,
    /// Grau do item no cliente (`content.item_catalog.grade`, 0–26).
    pub grade: i16,
}

impl ItemDeCatalogo {
    /// Preço cobrado na compra: override ou `base_price`.
    #[must_use]
    pub fn preco_compra(&self) -> i64 {
        self.compra_override.unwrap_or(self.base_price)
    }

    /// Preço pago na venda: override ou fórmula do legado sobre `base_price`.
    #[must_use]
    pub fn preco_venda(&self) -> i64 {
        self.venda_override
            .unwrap_or_else(|| preco_de_venda_do_base(self.base_price))
    }
}

/// Fórmula de venda sem override do legado (`price/4`, `/2` se `>10000`,
/// `2/3` se `>5000`), aplicada a `base_price`; sempre não negativa.
#[must_use]
pub fn preco_de_venda_do_base(base_price: i64) -> i64 {
    let preco = (base_price.max(0)) / 4;
    if preco > 10_000 {
        preco / 2
    } else if preco > 5_000 {
        (preco * 2) / 3
    } else {
        preco
    }
}

/// Catálogo de itens habilitados para compra e venda no servidor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogoDeLoja {
    itens: BTreeMap<i16, ItemDeCatalogo>,
}

impl CatalogoDeLoja {
    /// Valida e monta o catálogo; índice fora de `1..=32767`, preço negativo ou
    /// índice duplicado são recusados no boot (fail-closed).
    ///
    /// # Errors
    ///
    /// Devolve [`ErroNpc::CatalogoInvalido`] para a primeira linha inválida.
    pub fn de_linhas(linhas: &[LinhaDeCatalogo]) -> Result<Self, ErroNpc> {
        let mut itens = BTreeMap::new();
        for linha in linhas {
            let item_index = i16::try_from(linha.item_index)
                .ok()
                .filter(|indice| *indice > 0)
                .ok_or_else(|| {
                    catalogo_invalido(linha.item_index, "item_index fora de 1..=32767")
                })?;
            if linha.base_price < 0
                || linha.compra_override.is_some_and(|preco| preco < 0)
                || linha.venda_override.is_some_and(|preco| preco < 0)
            {
                return Err(catalogo_invalido(linha.item_index, "preço negativo"));
            }
            if linha.grade < 0 {
                return Err(catalogo_invalido(linha.item_index, "grau negativo"));
            }
            let item = ItemDeCatalogo {
                base_price: linha.base_price,
                compra_override: linha.compra_override,
                venda_override: linha.venda_override,
                volatil: linha.volatil,
                grade: linha.grade,
            };
            if itens.insert(item_index, item).is_some() {
                return Err(catalogo_invalido(linha.item_index, "item_index duplicado"));
            }
        }
        Ok(Self { itens })
    }

    /// `true` quando o índice existe no catálogo habilitado.
    #[must_use]
    pub fn contem(&self, item_index: i16) -> bool {
        self.itens.contains_key(&item_index)
    }

    /// Preço de compra do índice, se estiver no catálogo.
    #[must_use]
    pub fn preco_compra(&self, item_index: i16) -> Option<i64> {
        self.itens
            .get(&item_index)
            .map(ItemDeCatalogo::preco_compra)
    }

    /// Preço de venda do índice, se estiver no catálogo.
    #[must_use]
    pub fn preco_venda(&self, item_index: i16) -> Option<i64> {
        self.itens.get(&item_index).map(ItemDeCatalogo::preco_venda)
    }

    /// `true` quando o índice está no catálogo e é volátil (`ef_volatile`).
    #[must_use]
    pub fn volatil(&self, item_index: i16) -> bool {
        self.itens.get(&item_index).is_some_and(|item| item.volatil)
    }

    /// Grau do item no catálogo, se existir.
    #[must_use]
    pub fn grade(&self, item_index: i16) -> Option<i16> {
        self.itens.get(&item_index).map(|item| item.grade)
    }

    /// Quantidade de itens habilitados no catálogo.
    #[must_use]
    pub fn total(&self) -> usize {
        self.itens.len()
    }
}

fn catalogo_invalido(item_index: i32, motivo: &str) -> ErroNpc {
    ErroNpc::CatalogoInvalido {
        item_index,
        motivo: String::from(motivo),
    }
}

#[cfg(test)]
mod testes;
