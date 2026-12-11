//! Contrato do catálogo de classes (`WYDCORE-F3`): quatro classes, ficha e estilo.

use wyd_core::classes::{Classe, Estilo};

#[test]
fn catalogo_fechado_tem_as_quatro_classes_do_cliente() {
    assert_eq!(Classe::TODAS.len(), 4);
    let nomes: Vec<_> = Classe::TODAS.iter().map(|c| c.nome()).collect();
    assert_eq!(
        nomes,
        vec!["TransKnight", "Foema", "BeastMaster", "Huntress"]
    );
}

#[test]
fn cada_classe_tem_ficha_e_estilo_proprios() {
    let estilos: Vec<_> = Classe::TODAS.iter().map(|c| c.estilo()).collect();
    assert_eq!(
        estilos,
        vec![
            Estilo::CorpoACorpo,
            Estilo::Magia,
            Estilo::Hibrido,
            Estilo::Distancia
        ]
    );
    for classe in Classe::TODAS {
        let ficha = classe.ficha();
        assert!(ficha.hp_base > 0);
        assert!(ficha.mp_base > 0);
        assert!(classe.max_hp(1, ficha.constituicao) >= ficha.hp_base);
        assert!(classe.max_mp(1, ficha.inteligencia) >= ficha.mp_base);
    }
}

#[test]
fn hp_e_mp_crescem_com_nivel_e_atributo() {
    let ficha = Classe::TransKnight.ficha();
    let nivel_1 = Classe::TransKnight.max_hp(1, ficha.constituicao);
    let nivel_10 = Classe::TransKnight.max_hp(10, ficha.constituicao);
    assert_eq!(nivel_10, nivel_1 + 9 * ficha.hp_por_nivel);

    let com_con = Classe::TransKnight.max_hp(1, ficha.constituicao + 3);
    assert_eq!(com_con, nivel_1 + 6);
}
