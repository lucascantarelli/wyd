//! Mudanças de item devolvidas ao cliente na criação e nas quests do Arch.
//!
//! As mudanças vêm do consumo efetivado na transação (`ConsumoDeArch`), não do
//! snapshot lido antes dela: o `SendItem` reflete o que foi gravado no slot.

use wyd_core::dominio::arch::{ConsumoDeArch, LugarDoItemArch};

use crate::dominio::quest::{LugarDoItem, MudancaDeItem};

fn mudanca_de_consumo(consumo: ConsumoDeArch) -> MudancaDeItem {
    let lugar = match consumo.lugar {
        LugarDoItemArch::Equipamento => LugarDoItem::Equipamento,
        LugarDoItemArch::Mochila => LugarDoItem::Mochila,
    };
    MudancaDeItem {
        lugar,
        slot: consumo.slot,
        esperado: Some(consumo.esperado),
        resultado: consumo.resultado,
    }
}

pub(super) fn mudancas_do_consumo(consumo: Vec<ConsumoDeArch>) -> Vec<MudancaDeItem> {
    consumo.into_iter().map(mudanca_de_consumo).collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use wyd_core::modelo::personagem::ItemResumo;

    #[test]
    fn consumo_gravado_vira_mudanca_com_o_saldo_do_banco() {
        let esperado = ItemResumo {
            index: 1741,
            qty: 2,
            ..ItemResumo::VAZIO
        };
        let resultado = ItemResumo { qty: 1, ..esperado };
        let mudancas = mudancas_do_consumo(vec![
            ConsumoDeArch {
                lugar: LugarDoItemArch::Mochila,
                slot: 0,
                esperado,
                resultado: Some(resultado),
            },
            ConsumoDeArch {
                lugar: LugarDoItemArch::Equipamento,
                slot: 5,
                esperado: ItemResumo {
                    index: 1742,
                    qty: 1,
                    ..ItemResumo::VAZIO
                },
                resultado: None,
            },
        ]);
        assert_eq!(mudancas.len(), 2);
        assert_eq!(mudancas[0].lugar, LugarDoItem::Mochila);
        assert_eq!(mudancas[0].slot, 0);
        assert_eq!(
            mudancas[0].resultado.map(|item| (item.index, item.qty)),
            Some((1741, 1))
        );
        assert_eq!(mudancas[1].lugar, LugarDoItem::Equipamento);
        assert_eq!(mudancas[1].slot, 5);
        assert!(mudancas[1].resultado.is_none());
    }
}
