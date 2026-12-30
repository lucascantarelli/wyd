//! Tradução do personagem novo validado para o DTO do `wyd-db`.
//!
//! Todos os campos vêm da ficha de nível 1 e do `BaseMob` real da classe; o
//! adaptador de banco só persiste o que está aqui.

use wyd_db::adaptador::postgres::core_repository::{PersonagemItemNovo, PersonagemNovo};

use crate::dominio::basemob::SLOT_KILL_MARK;
use crate::dominio::personagem::NovoPersonagem;

pub(super) fn banco_de(novo: &NovoPersonagem) -> PersonagemNovo {
    let ficha = novo.ficha();
    let mob = novo.base_mob();
    let itens = novo
        .itens_iniciais()
        .into_iter()
        .map(|item| PersonagemItemNovo {
            slot: item.slot,
            item_index: i32::from(item.item_index),
            qty: item.qty,
        })
        .collect();
    PersonagemNovo {
        slot: novo.slot,
        nome: novo.nome.clone(),
        classe: novo.codigo_classe(),
        hp_max: novo.hp_max(),
        mp_max: novo.mp_max(),
        forca: i16::try_from(ficha.forca).unwrap_or(0),
        inteligencia: i16::try_from(ficha.inteligencia).unwrap_or(0),
        destreza: i16::try_from(ficha.destreza).unwrap_or(0),
        constituicao: i16::try_from(ficha.constituicao).unwrap_or(0),
        coin: mob.coin,
        magic: mob.magic,
        learned_skill_mask: mob.learned_skill,
        score_bonus: mob.score_bonus,
        special_bonus: mob.special_bonus,
        skill_bonus: mob.skill_bonus,
        critical: mob.critical,
        save_mana: mob.save_mana,
        recall_x: mob.spx,
        recall_y: mob.spy,
        pos_x: mob.spx,
        pos_y: mob.spy,
        regen_hp: mob.regen_hp,
        regen_mp: mob.regen_mp,
        resist: mob.resist,
        ac: mob.current_score.ac,
        damage: mob.current_score.damage,
        attack_run: i16::from(mob.current_score.attack_run),
        direction: i16::from(mob.current_score.direction),
        chaos_rate: i16::from(mob.current_score.chaos_rate),
        special: mob.current_score.special.map(i32::from),
        short_skill: mob.skill_bar.map(i16::from),
        itens,
    }
}

/// Arch nasce com a ficha da classe do Sephirot, mas sem equipamento visível:
/// conserva só o rosto evoluído (slot 0) e o kill mark (slot 79).
pub(super) fn banco_de_arch(novo: &NovoPersonagem) -> PersonagemNovo {
    let mut banco = banco_de(novo);
    banco
        .itens
        .retain(|item| item.slot == 0 || item.slot == SLOT_KILL_MARK);
    if let Some(rosto) = banco.itens.iter_mut().find(|item| item.slot == 0) {
        rosto.item_index += 5;
    }
    banco
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dominio::encodacao::codificar_cp1252;
    use wyd_core::dominio::personagem::Classe;

    fn campo(texto: &str) -> [u8; 16] {
        let mut campo = [0u8; 16];
        let bytes = codificar_cp1252(texto).expect("CP1252");
        campo[..bytes.len()].copy_from_slice(&bytes);
        campo
    }

    #[test]
    fn banco_de_leva_basemob_inventario_e_posicao() {
        let novo = NovoPersonagem::novo(2, &campo("AutoTeste"), 3).expect("válido");
        let banco = banco_de(&novo);
        assert_eq!((banco.hp_max, banco.mp_max), (77, 61));
        assert_eq!(banco.classe, 3);
        assert_eq!(banco.coin, 5_000_000);
        assert_eq!((banco.recall_x, banco.recall_y), (2096, 2096));
        assert_eq!((banco.pos_x, banco.pos_y), (2096, 2096));
        assert_eq!((banco.ac, banco.damage), (4, 5));
        assert_eq!(banco.critical, 255);
        assert_eq!(banco.save_mana, 255);
        assert_eq!(banco.resist, [-11; 4]);
        assert_eq!(banco.short_skill, [255; 4]);
        assert_eq!(banco.itens.len(), 12);
        assert_eq!(banco.itens[0].slot, 0);
        assert_eq!(banco.itens[0].item_index, 31);
        assert_eq!(banco.itens[7].qty, 120);
        assert_eq!(banco.itens[11].slot, 79);
        assert_eq!(banco.itens[11].item_index, 547);
    }

    #[test]
    fn banco_de_arch_conserva_rosto_e_kill_mark() {
        let novo = NovoPersonagem {
            slot: 1,
            nome: "ArchTeste".to_owned(),
            classe: Classe::Foema,
        };
        let banco = banco_de_arch(&novo);
        assert_eq!(banco.itens.len(), 2);
        assert_eq!((banco.itens[0].slot, banco.itens[0].item_index), (0, 16));
        assert_eq!((banco.itens[1].slot, banco.itens[1].item_index), (79, 547));
    }

    #[test]
    fn banco_de_cobre_ficha_kit_e_scores_das_quatro_classes() {
        type Caso = (i16, i32, i32, i32, [i16; 4], [i32; 6]);
        let casos: [Caso; 4] = [
            (
                0,
                1,
                83,
                46,
                [8, 4, 7, 6],
                [1103, 1115, 1127, 1139, 1151, 861],
            ),
            (
                1,
                11,
                61,
                68,
                [5, 8, 5, 5],
                [1251, 1265, 1277, 1289, 1301, 816],
            ),
            (
                2,
                21,
                71,
                57,
                [6, 6, 9, 5],
                [1403, 1406, 1409, 1412, 1415, 861],
            ),
            (
                3,
                31,
                77,
                61,
                [8, 9, 13, 6],
                [1553, 1556, 1559, 1562, 1565, 816],
            ),
        ];
        for (codigo, face, hp, mp, attrs, equip) in casos {
            let novo =
                NovoPersonagem::novo(0, &campo("Aprendiz"), i32::from(codigo)).expect("classe");
            let banco = banco_de(&novo);
            assert_eq!(banco.classe, codigo);
            assert_eq!((banco.hp_max, banco.mp_max), (hp, mp));
            assert_eq!(
                (
                    banco.forca,
                    banco.inteligencia,
                    banco.destreza,
                    banco.constituicao
                ),
                (attrs[0], attrs[1], attrs[2], attrs[3])
            );
            assert_eq!(banco.coin, 5_000_000);
            assert_eq!((banco.ac, banco.damage), (4, 5));
            assert_eq!(
                (banco.attack_run, banco.direction, banco.chaos_rate),
                (82, 204, 75)
            );
            assert_eq!(
                (banco.recall_x, banco.recall_y, banco.pos_x, banco.pos_y),
                (2096, 2096, 2096, 2096)
            );
            assert_eq!((banco.magic, banco.learned_skill_mask), (0, 0));
            assert_eq!(
                (banco.score_bonus, banco.special_bonus, banco.skill_bonus),
                (0, 0, 0)
            );
            assert_eq!((banco.critical, banco.save_mana), (255, 255));
            assert_eq!(banco.resist, [-11; 4]);
            assert_eq!(banco.short_skill, [255; 4]);
            assert_eq!(banco.special, [0; 4]);
            assert_eq!((banco.regen_hp, banco.regen_mp), (0, 0));
            assert_eq!(
                banco
                    .itens
                    .iter()
                    .map(|item| (item.slot, item.item_index, item.qty))
                    .collect::<Vec<_>>(),
                vec![
                    (0, face, 1),
                    (1, equip[0], 1),
                    (2, equip[1], 1),
                    (3, equip[2], 1),
                    (4, equip[3], 1),
                    (5, equip[4], 1),
                    (6, equip[5], 1),
                    (16, 401, 120),
                    (17, 406, 120),
                    (18, 4130, 1),
                    (19, 4144, 1),
                    (79, 547, 1),
                ]
            );
        }
    }
}
