use wyd_core::modelo::personagem::ItemResumo;

use super::super::npc::{Aviso, ItemLoja};
use super::*;

fn linha(
    item_index: i32,
    base_price: i64,
    compra_override: Option<i64>,
    venda_override: Option<i64>,
    volatil: bool,
) -> LinhaDeCatalogo {
    LinhaDeCatalogo {
        item_index,
        base_price,
        compra_override,
        venda_override,
        volatil,
        grade: 0,
    }
}

fn item_loja(item_index: i16, efeitos: [[u8; 2]; 3], quantity: u8) -> ItemLoja {
    ItemLoja {
        slot: 0,
        item_index,
        efeitos,
        quantity,
    }
}

fn item(index: i16, qty: i32) -> ItemResumo {
    ItemResumo {
        index,
        qty,
        refine: 0,
        ancient: false,
        gem_effect: 0,
        gem_value: 0,
        flags: 0,
    }
}

#[test]
fn catalogo_valida_linhas_e_calcula_compra_e_venda() {
    let linhas = vec![
        linha(591, 125_000, None, None, false),
        linha(400, 400, None, None, true),
        linha(2000, 50_000, Some(1_000), Some(700), false),
        linha(10, 20_000, None, None, false),
        linha(11, 20_004, None, None, false),
        linha(12, 40_000, None, None, false),
        linha(13, 40_004, None, None, false),
    ];
    let catalogo = CatalogoDeLoja::de_linhas(&linhas).expect("catálogo");
    assert_eq!(catalogo.total(), 7);
    assert!(catalogo.contem(591));
    assert_eq!(catalogo.preco_compra(591), Some(125_000));
    assert_eq!(catalogo.preco_venda(591), Some(15_625));
    assert_eq!(catalogo.preco_compra(2000), Some(1_000));
    assert_eq!(catalogo.preco_venda(2000), Some(700));
    assert_eq!(
        catalogo.preco_venda(10),
        Some(5_000),
        "5000 não entra em 2/3"
    );
    assert_eq!(catalogo.preco_venda(11), Some(3_334), "5001 vira 2/3");
    assert_eq!(catalogo.preco_venda(12), Some(6_666), "10000 ainda é 2/3");
    assert_eq!(catalogo.preco_venda(13), Some(5_000), "10001 vira /2");
    assert!(catalogo.volatil(400));
    assert!(!catalogo.volatil(591));
    assert_eq!(catalogo.preco_compra(999), None);
    let com_grau = LinhaDeCatalogo {
        grade: 7,
        ..linha(100, 0, None, None, false)
    };
    let catalogo = CatalogoDeLoja::de_linhas(&[com_grau]).expect("catálogo com grau");
    assert_eq!(catalogo.grade(100), Some(7));
    assert_eq!(catalogo.grade(591), None);
    assert_eq!(preco_de_venda_do_base(-10), 0);

    let invalidos = [
        linha(0, 1, None, None, false),
        linha(32_768, 1, None, None, false),
        linha(1, -1, None, None, false),
        linha(1, 0, Some(-1), None, false),
        linha(1, 0, None, Some(-1), false),
        LinhaDeCatalogo {
            grade: -1,
            ..linha(1, 0, None, None, false)
        },
    ];
    for caso in invalidos {
        assert!(
            matches!(
                CatalogoDeLoja::de_linhas(std::slice::from_ref(&caso)),
                Err(ErroNpc::CatalogoInvalido { .. })
            ),
            "{caso:?}"
        );
    }
    let duplicado = [
        linha(1, 0, None, None, false),
        linha(1, 0, None, None, false),
    ];
    assert!(matches!(
        CatalogoDeLoja::de_linhas(&duplicado),
        Err(ErroNpc::CatalogoInvalido { item_index: 1, .. })
    ));
}

#[test]
fn compra_decide_slot_catalogo_e_saldo() {
    let catalogo = CatalogoDeLoja::de_linhas(&[
        linha(591, 100, None, None, false),
        linha(2000, 50_000, Some(1_000), Some(700), false),
    ])
    .expect("catálogo");
    let loja = item_loja(591, [[43, 4], [0, 0], [0, 0]], 5);
    assert_eq!(
        decidir_compra(None, &loja, 1_000, &catalogo),
        DecisaoDeCompra::Comprar {
            item: ItemResumo {
                index: 591,
                qty: 5,
                refine: 4,
                ..ItemResumo::VAZIO
            },
            preco: 100,
            moeda_depois: 900,
        }
    );
    assert_eq!(
        decidir_compra(None, &loja, 100, &catalogo),
        DecisaoDeCompra::Comprar {
            item: ItemResumo {
                index: 591,
                qty: 5,
                refine: 4,
                ..ItemResumo::VAZIO
            },
            preco: 100,
            moeda_depois: 0,
        },
        "saldo igual ao preço permite compra"
    );
    assert_eq!(
        decidir_compra(None, &loja, 99, &catalogo),
        DecisaoDeCompra::Painel(Aviso::SemDinheiro)
    );
    let ocupado = item(31, 1);
    assert_eq!(
        decidir_compra(Some(ocupado), &loja, 1_000, &catalogo),
        DecisaoDeCompra::ReenviarSlot(ocupado)
    );
    let fora = item_loja(999, [[0, 0]; 3], 1);
    assert_eq!(
        decidir_compra(None, &fora, 1_000, &catalogo),
        DecisaoDeCompra::RecusaSilenciosa
    );
    assert_eq!(
        decidir_compra(Some(ocupado), &fora, 1_000, &catalogo),
        DecisaoDeCompra::RecusaSilenciosa,
        "catálogo é conferido antes do slot ocupado"
    );
    let override_item = item_loja(2000, [[0, 0]; 3], 1);
    assert_eq!(
        decidir_compra(None, &override_item, 1_000, &catalogo),
        DecisaoDeCompra::Comprar {
            item: item(2000, 1),
            preco: 1_000,
            moeda_depois: 0,
        }
    );
}

#[test]
fn venda_aplica_formula_restricoes_e_saturacao() {
    let catalogo = CatalogoDeLoja::de_linhas(&[
        linha(591, 125_000, None, None, false),
        linha(400, 150, None, None, true),
        linha(2000, 50_000, Some(1_000), Some(700), false),
        linha(7, 0, None, None, false),
    ])
    .expect("catálogo");
    assert_eq!(
        decidir_venda(item(591, 1), 1_000, &catalogo),
        DecisaoDeVenda::Vender {
            preco: 15_625,
            moeda_depois: 16_625,
        }
    );
    assert_eq!(
        decidir_venda(item(2000, 1), 1_000, &catalogo),
        DecisaoDeVenda::Vender {
            preco: 700,
            moeda_depois: 1_700,
        }
    );
    assert_eq!(
        decidir_venda(item(7, 1), 10, &catalogo),
        DecisaoDeVenda::Vender {
            preco: 0,
            moeda_depois: 10,
        }
    );
    assert_eq!(
        decidir_venda(item(400, 1), 1_000, &catalogo),
        DecisaoDeVenda::Painel(Aviso::PocaoNaoVendavel)
    );
    assert_eq!(
        decidir_venda(item(591, 1), LIMITE_DE_MOEDA - 10, &catalogo),
        DecisaoDeVenda::Vender {
            preco: 15_625,
            moeda_depois: LIMITE_DE_MOEDA,
        }
    );
    for proibido in ITENS_PROIBIDOS {
        assert_eq!(
            decidir_venda(item(proibido, 1), 0, &catalogo),
            DecisaoDeVenda::RecusaSilenciosa
        );
    }
    assert_eq!(
        decidir_venda(item(0, 1), 0, &catalogo),
        DecisaoDeVenda::RecusaSilenciosa
    );
    assert_eq!(
        decidir_venda(item(999, 1), 0, &catalogo),
        DecisaoDeVenda::RecusaSilenciosa
    );
}

#[test]
fn posicoes_e_lado_da_venda_respeitam_limites() {
    assert!(posicao_de_compra_valida(0, 0));
    assert!(posicao_de_compra_valida(26, 63));
    assert!(!posicao_de_compra_valida(27, 0));
    assert!(!posicao_de_compra_valida(0, 64));
    assert!(!posicao_de_compra_valida(-1, 0));
    assert!(!posicao_de_compra_valida(0, -1));
    assert_eq!(
        LadoDaVenda::de(TIPO_EQUIP, 1),
        Some(LadoDaVenda::Equipamento)
    );
    assert_eq!(
        LadoDaVenda::de(TIPO_EQUIP, 15),
        Some(LadoDaVenda::Equipamento)
    );
    assert_eq!(LadoDaVenda::de(TIPO_EQUIP, 0), None);
    assert_eq!(LadoDaVenda::de(TIPO_EQUIP, 16), None);
    assert_eq!(LadoDaVenda::de(TIPO_CARRY, 0), Some(LadoDaVenda::Mochila));
    assert_eq!(LadoDaVenda::de(TIPO_CARRY, 59), Some(LadoDaVenda::Mochila));
    assert_eq!(LadoDaVenda::de(TIPO_CARRY, 60), None);
    assert_eq!(LadoDaVenda::de(2, 0), None);
    assert_eq!(LadoDaVenda::de(3, 0), None);
    assert_eq!(LadoDaVenda::Equipamento.slot_no_banco(15), 15);
    assert_eq!(LadoDaVenda::Mochila.slot_no_banco(3), 19);
}

#[test]
fn item_de_loja_converte_quantidade_e_refino() {
    let com_refino = item_loja(591, [[43, 4], [61, 10], [0, 0]], 10);
    assert_eq!(
        item_resumo_de_loja(&com_refino),
        ItemResumo {
            index: 591,
            qty: 10,
            refine: 4,
            ..ItemResumo::VAZIO
        }
    );
    let refino_alto = item_loja(591, [[43, 250], [0, 0], [0, 0]], 1);
    assert_eq!(item_resumo_de_loja(&refino_alto), item(591, 1));
    let sem_efeito = item_loja(591, [[0, 0]; 3], 1);
    assert_eq!(item_resumo_de_loja(&sem_efeito), item(591, 1));
}
