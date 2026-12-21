//! Testes do kit e da ficha das quatro classes.

use super::*;

fn campo(texto: &str) -> [u8; NOME_CAMPO_BYTES] {
    let mut campo = [0u8; NOME_CAMPO_BYTES];
    let bytes = codificar_cp1252(texto).expect("CP1252");
    campo[..bytes.len()].copy_from_slice(&bytes);
    campo
}

#[test]
fn monta_ficha_e_kit_inicial_das_quatro_classes() {
    let casos = [
        (
            0,
            1,
            83,
            46,
            [1103, 1115, 1127, 1139, 1151, 861],
            [8, 4, 7, 6],
        ),
        (
            1,
            11,
            61,
            68,
            [1251, 1265, 1277, 1289, 1301, 816],
            [5, 8, 5, 5],
        ),
        (
            2,
            21,
            71,
            57,
            [1403, 1406, 1409, 1412, 1415, 861],
            [6, 6, 9, 5],
        ),
        (
            3,
            31,
            77,
            61,
            [1553, 1556, 1559, 1562, 1565, 816],
            [8, 9, 13, 6],
        ),
    ];
    for (codigo, face, hp, mp, equip, attrs) in casos {
        let novo = NovoPersonagem::novo(0, &campo("Aprendiz"), codigo).expect("classe");
        assert_eq!(novo.face(), face);
        assert_eq!((novo.hp_max(), novo.mp_max()), (hp, mp));
        let ficha = novo.ficha();
        let atributos = [
            ficha.forca,
            ficha.inteligencia,
            ficha.destreza,
            ficha.constituicao,
        ];
        assert_eq!(atributos, attrs);
        assert_eq!(novo.base_mob().current_score.attack_run, 82);
        let itens = novo.itens_iniciais();
        assert_eq!(itens.len(), 12);
        assert!(itens.iter().any(|i| i.slot == 0 && i.item_index == face));
        for (indice, item) in equip.iter().enumerate() {
            let slot = i16::try_from(indice + 1).expect("slot");
            assert!(itens
                .iter()
                .any(|i| i.slot == slot && i.item_index == *item));
        }
        let base = [
            (16, 401, 120),
            (17, 406, 120),
            (18, 4130, 1),
            (19, 4144, 1),
            (79, 547, 1),
        ];
        for (slot, item, qty) in base {
            assert!(itens
                .iter()
                .any(|i| (i.slot, i.item_index, i.qty) == (slot, item, qty)));
        }
    }
}
