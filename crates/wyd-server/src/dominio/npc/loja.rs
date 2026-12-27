//! Loja de NPC (`G-08`): tipo da lista, itens do `ShopList` e diálogo mínimo.
//!
//! O tipo vem de `_MSG_REQShopList.cpp` (referência, `V`): `merchant=1` abre lista
//! `ShopType=1`; `merchant=19` abre lista `ShopType=3`; `merchant=2` abre o baú da conta
//! (`UpdateCargoCoin` + `SendItem`, `H` até a captura 7662); `merchant=0` recebe `MessagePanel`
//! "não é um mercante"; os demais códigos (treinadores, quest e chefe) ficam sem resposta
//! nesta frente. Os itens vêm de `content.npc_shop_item`: `slot` é o índice posicional de
//! `MSG_ShopList` (0..26, sem remapeamento para o `Carry[]` do template). `quantity > 1`
//! vira `EF_AMOUNT` (61) no primeiro par livre de efeito, como no OpenWYD; `H` até a
//! captura 7662. O texto do diálogo vive no asset versionado `assets/npc/loja_dialogo.tsv`.

use super::super::basemob::EF_AMOUNT;
use super::dialogo::{self, Aviso};
use super::ErroNpc;

/// Quantidade de slots de `MSG_ShopList` (`MAX_SHOPLIST`).
pub const SLOTS_DE_LOJA: usize = 27;
/// Imposto da cidade em `ShopList.Tax` (0: não há zona de guilda neste servidor; `H`).
pub const TAXA_DE_LOJA: i32 = 0;
/// Tamanho de um `STRUCT_ITEM` no fio.
const TAMANHO_DO_ITEM: usize = 8;

/// Item de loja pronto (slot posicional 0..26, item do catálogo, efeitos e quantidade).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemLoja {
    /// Índice posicional em `MSG_ShopList` (`0..SLOTS_DE_LOJA`).
    pub slot: u8,
    /// `sIndex` do item no catálogo (`> 0`, cabe em `i16`).
    pub item_index: i16,
    /// Três pares `(efeito, valor)` de `content.npc_shop_item`.
    pub efeitos: [[u8; 2]; 3],
    /// Quantidade da pilha (`1..=255`).
    pub quantity: u8,
}

/// Linha crua de `content.npc_shop_item` no conteúdo da fonte (validada no preparo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinhaDeLoja {
    /// `npc_id` dono do item.
    pub npc_id: i32,
    /// `slot` cru.
    pub slot: i16,
    /// `item_index` cru.
    pub item_index: i32,
    /// Três pares `(efeito, valor)` crus.
    pub efeitos: [[i16; 2]; 3],
    /// `quantity` crua.
    pub quantity: i16,
}

/// Ação decidida para `_MSG_REQShopList` de um NPC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcaoDeLoja {
    /// Enviar a fala mínima do NPC e a `ShopList` (comum ou especial).
    AbrirLista {
        /// `ShopType` do fio: 1 para `merchant=1`, 3 para `merchant=19`.
        shop_type: i32,
        /// 27 slots posicionais da lista; slot vazio fica zerado.
        itens: Box<[[u8; TAMANHO_DO_ITEM]; SLOTS_DE_LOJA]>,
        /// Fala mínima do NPC (`MessageChat` com o `MobID` do NPC).
        saudacao: &'static str,
    },
    /// Abrir o baú da conta (`merchant=2`): moeda e itens ocupados.
    AbrirBau,
    /// Responder `MessagePanel` com o texto (NPC que não é mercante).
    Painel(&'static str),
    /// Sem resposta desta frente (`merchant` de quest/treinador etc.).
    Silenciosa,
}

fn loja_invalida(npc_id: i32, motivo: String) -> ErroNpc {
    ErroNpc::LojaInvalida { npc_id, motivo }
}

/// Valida o asset de diálogo no preparo (fail-closed no boot).
pub(super) fn validar_dialogos() -> Result<(), ErroNpc> {
    dialogo::validar()
}

fn preparar_item(npc_id: i32, linha: &LinhaDeLoja) -> Result<ItemLoja, ErroNpc> {
    let slot = u8::try_from(linha.slot)
        .ok()
        .filter(|slot| usize::from(*slot) < SLOTS_DE_LOJA)
        .ok_or_else(|| {
            loja_invalida(
                npc_id,
                format!("slot {} fora de 0..{}", linha.slot, SLOTS_DE_LOJA - 1),
            )
        })?;
    let item_index = i16::try_from(linha.item_index)
        .ok()
        .filter(|indice| *indice > 0)
        .ok_or_else(|| {
            loja_invalida(
                npc_id,
                format!("item_index {} fora de 1..=32767", linha.item_index),
            )
        })?;
    let quantity = u8::try_from(linha.quantity)
        .ok()
        .filter(|quantidade| *quantidade >= 1)
        .ok_or_else(|| {
            loja_invalida(
                npc_id,
                format!("quantity {} fora de 1..=255", linha.quantity),
            )
        })?;
    let mut efeitos = [[0u8; 2]; 3];
    for (destino, origem) in efeitos.iter_mut().zip(linha.efeitos) {
        let codigo = u8::try_from(origem[0])
            .map_err(|_| loja_invalida(npc_id, format!("efeito {} fora de 0..=255", origem[0])))?;
        let valor = u8::try_from(origem[1]).map_err(|_| {
            loja_invalida(
                npc_id,
                format!("valor de efeito {} fora de 0..=255", origem[1]),
            )
        })?;
        *destino = [codigo, valor];
    }
    Ok(ItemLoja {
        slot,
        item_index,
        efeitos,
        quantity,
    })
}

/// Valida, converte e ordena por slot os itens de loja de um NPC.
pub(super) fn preparar_loja(
    npc_id: i32,
    linhas: &[&LinhaDeLoja],
) -> Result<Vec<ItemLoja>, ErroNpc> {
    let mut itens = Vec::with_capacity(linhas.len());
    for linha in linhas {
        itens.push(preparar_item(npc_id, linha)?);
    }
    itens.sort_by_key(|item| item.slot);
    if itens.windows(2).any(|par| par[0].slot == par[1].slot) {
        return Err(loja_invalida(npc_id, String::from("slot duplicado")));
    }
    Ok(itens)
}

fn item_para_wire(item: &ItemLoja) -> [u8; TAMANHO_DO_ITEM] {
    let mut efeitos = item.efeitos;
    if item.quantity > 1 {
        if let Some(par) = efeitos.iter_mut().find(|par| par[0] == 0) {
            *par = [EF_AMOUNT, item.quantity];
        }
    }
    let mut wire = [0u8; TAMANHO_DO_ITEM];
    wire[..2].copy_from_slice(&item.item_index.to_le_bytes());
    for (indice, par) in efeitos.iter().enumerate() {
        let base = 2 + indice * 2;
        wire[base] = par[0];
        wire[base + 1] = par[1];
    }
    wire
}

/// Monta os 27 slots da `ShopList`; slot sem item fica zerado (`sIndex = 0`).
#[must_use]
pub fn montar_itens(itens: &[ItemLoja]) -> [[u8; TAMANHO_DO_ITEM]; SLOTS_DE_LOJA] {
    let mut lista = [[0u8; TAMANHO_DO_ITEM]; SLOTS_DE_LOJA];
    for item in itens {
        if let Some(slot) = lista.get_mut(usize::from(item.slot)) {
            *slot = item_para_wire(item);
        }
    }
    lista
}

/// Decide a resposta de `_MSG_REQShopList` pelo `merchant` e pelos itens do NPC.
///
/// # Errors
///
/// Devolve [`ErroNpc::DialogoInvalido`] quando o asset de diálogo não carrega.
pub fn atender(merchant: u8, itens: &[ItemLoja]) -> Result<AcaoDeLoja, ErroNpc> {
    Ok(match merchant {
        1 | 19 => AcaoDeLoja::AbrirLista {
            shop_type: if merchant == 1 { 1 } else { 3 },
            itens: Box::new(montar_itens(itens)),
            saudacao: dialogo::texto(Aviso::Saudacao)?,
        },
        2 => AcaoDeLoja::AbrirBau,
        0 => AcaoDeLoja::Painel(dialogo::texto(Aviso::NaoMercante)?),
        _ => AcaoDeLoja::Silenciosa,
    })
}
