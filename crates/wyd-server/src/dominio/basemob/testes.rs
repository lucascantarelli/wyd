use super::*;

#[test]
fn templates_reais_tem_valores_de_classes_md() {
    for (classe, face, equip, carry, merchant) in [
        (
            Classe::TransKnight,
            1,
            [1103, 1115, 1127, 1139, 1151, 861],
            [401, 406, 4130, 4144],
            0,
        ),
        (
            Classe::Foema,
            11,
            [1251, 1265, 1277, 1289, 1301, 816],
            [401, 406, 4130, 4144],
            16,
        ),
        (
            Classe::BeastMaster,
            21,
            [1403, 1406, 1409, 1412, 1415, 861],
            [401, 406, 4130, 4144],
            16,
        ),
        (
            Classe::Huntress,
            31,
            [1553, 1556, 1559, 1562, 1565, 816],
            [401, 406, 4130, 4144],
            0,
        ),
    ] {
        let mob = BaseMob::da_classe(classe);
        assert_eq!(mob.coin, 5_000_000);
        assert_eq!((mob.spx, mob.spy), (2096, 2096));
        assert_eq!(mob.equip[0].index, face);
        for (slot, esperado) in equip.iter().enumerate() {
            assert_eq!(mob.equip[slot + 1].index, *esperado, "{classe:?} equip");
        }
        for (slot, esperado) in carry.iter().enumerate() {
            assert_eq!(mob.carry[slot].index, *esperado, "{classe:?} carry");
        }
        assert_eq!(mob.base_score.merchant, merchant);
        assert_eq!(mob.current_score.merchant, merchant);
        for score in [&mob.base_score, &mob.current_score] {
            assert_eq!(score.ac, 4);
            assert_eq!(score.damage, 5);
            assert_eq!(score.attack_run, 82);
            assert_eq!(score.direction, 204);
            assert_eq!(score.chaos_rate, 75);
        }
        assert_eq!((mob.learned_skill, mob.magic), (0, 0));
        assert_eq!(
            (mob.score_bonus, mob.special_bonus, mob.skill_bonus),
            (0, 0, 0)
        );
        assert_eq!((mob.critical, mob.save_mana), (255, 255));
        assert_eq!(mob.skill_bar, [255; 4]);
        assert_eq!(mob.resist, [-11; 4]);
        assert_eq!((mob.regen_hp, mob.regen_mp), (0, 0));
        let itens = mob.itens_iniciais();
        assert_eq!(itens.len(), 12);
        assert_eq!(
            itens[0],
            ItemInicial {
                slot: 0,
                item_index: face,
                qty: 1
            }
        );
        assert_eq!(
            itens[7],
            ItemInicial {
                slot: 16,
                item_index: 401,
                qty: 120
            }
        );
        assert_eq!(
            itens[8],
            ItemInicial {
                slot: 17,
                item_index: 406,
                qty: 120
            }
        );
        assert_eq!(
            itens[11],
            ItemInicial {
                slot: 79,
                item_index: 547,
                qty: 1
            }
        );
    }
}

#[test]
fn rosto_do_beastmaster_vem_do_template_e_cp_e_neutro() {
    assert_eq!(
        BaseMob::rosto_da_classe(Classe::BeastMaster).effects,
        [[43, 0], [99, 1], [98, 21]]
    );
    assert_eq!(
        BaseMob::rosto_da_classe_evoluida(Classe::TransKnight).index,
        6
    );
    assert_eq!(BaseMob::rosto_da_classe_evoluida(Classe::Foema).index, 16);
    assert_eq!(
        BaseMob::rosto_da_classe_evoluida(Classe::BeastMaster).index,
        26
    );
    assert_eq!(
        BaseMob::rosto_da_classe_evoluida(Classe::Huntress).index,
        36
    );
    assert_eq!(BaseMob::decodificar(&[0u8; 815]), None);
    assert_eq!(merchant_da_classe(Classe::Foema), 16);
    assert_eq!(classe_do_codigo(3), Some(Classe::Huntress));
    assert_eq!(classe_do_codigo(4), None);
}
