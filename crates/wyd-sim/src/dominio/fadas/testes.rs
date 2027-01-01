use super::*;

#[test]
fn bonus_de_drop_e_exp_segue_a_tabela_oficial() {
    assert_eq!(
        bonus(3901),
        BonusDeFada {
            drop: 32,
            exp: 0,
            auto_agrupa: false
        }
    );
    assert_eq!(bonus(3902).drop, 32);
    assert_eq!(bonus(3902).exp, 16);
    assert_eq!(bonus(3900).exp, 16);
    assert!(bonus(3913).auto_agrupa);
    assert_eq!(bonus(3914).drop, 32);
    assert!(bonus(3914).auto_agrupa);
    assert_eq!(bonus(3915).drop, 50);
    assert_eq!(bonus(3915).exp, 18);
    assert!(bonus(3915).auto_agrupa);
    assert_eq!(bonus(3916), BonusDeFada::default());
    assert_eq!(bonus(769), BonusDeFada::default());
}

#[test]
fn auto_agrupa_apenas_a_lista_do_7662_nas_fadas_corretas() {
    for item in ITENS_AUTO_AGRUPADOS {
        assert!(auto_agrupa(3913, item));
        assert!(auto_agrupa(3914, item));
        assert!(auto_agrupa(3915, item));
        assert!(!auto_agrupa(3901, item));
        assert!(!auto_agrupa(0, item));
    }
    assert!(!auto_agrupa(3915, 591));
    assert!(!auto_agrupa(3914, 400));
    assert_eq!(PILHA_MAXIMA, 120);
}
