use super::*;

#[test]
fn sussurro_gm_exige_alvo_gm_e_prefixo() {
    assert!(eh_sussurro_gm(b"gm", b"+teleport 1 2"));
    assert!(eh_sussurro_gm(b"/GM", b" +heal"));
    assert!(!eh_sussurro_gm(b"gm", b"teleport 1 2"));
    assert!(!eh_sussurro_gm(b"jogador", b"+heal"));
}

#[test]
fn teleport_aceita_coordenadas_validas() {
    assert_eq!(
        interpretar(b"+teleport 2135 2147"),
        Ok(ComandoGm::Teleport { x: 2135, y: 2147 })
    );
    assert_eq!(
        interpretar(b"+trn 0 0"),
        Ok(ComandoGm::Teleport { x: 0, y: 0 })
    );
    assert_eq!(interpretar(b"+teleport -1 2"), Err(RecusaGm::UsoInvalido));
    assert_eq!(interpretar(b"+teleport 1"), Err(RecusaGm::UsoInvalido));
}

#[test]
fn set_mapeia_campos_e_recusa_valores_invalidos() {
    assert_eq!(
        interpretar(b"+set level 400"),
        Ok(ComandoGm::Set {
            campo: CampoGm::Level,
            valor: 400
        })
    );
    assert_eq!(
        interpretar(b"+set attack_run 82"),
        Ok(ComandoGm::Set {
            campo: CampoGm::AttackRun,
            valor: 82
        })
    );
    assert_eq!(interpretar(b"+set hp -1"), Err(RecusaGm::UsoInvalido));
    assert_eq!(
        interpretar(b"+set desconhecido 1"),
        Err(RecusaGm::UsoInvalido)
    );
}

#[test]
fn item_heal_notice_save_e_desconhecido() {
    assert_eq!(
        interpretar(b"+item 401 120"),
        Ok(ComandoGm::Item {
            index: 401,
            qty: 120
        })
    );
    assert_eq!(interpretar(b"+heal"), Ok(ComandoGm::Heal));
    assert_eq!(
        interpretar(b"+notice servidor em teste"),
        Ok(ComandoGm::Notice {
            texto: "servidor em teste".to_owned()
        })
    );
    assert_eq!(
        interpretar(b"+NOTICE Caixa alta"),
        Ok(ComandoGm::Notice {
            texto: "Caixa alta".to_owned()
        })
    );
    assert_eq!(interpretar(b"+save"), Ok(ComandoGm::Save));
    assert_eq!(
        interpretar(b"+inventado"),
        Err(RecusaGm::Desconhecido("inventado".to_owned()))
    );
    assert_eq!(interpretar(b"+"), Err(RecusaGm::Vazio));
}
