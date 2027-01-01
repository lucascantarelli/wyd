use super::*;

#[test]
fn sussurro_gm_exige_somente_o_alvo_gm() {
    assert!(eh_sussurro_gm(b"gm", b"move 1,2"));
    assert!(eh_sussurro_gm(b"GM", b"heal"));
    assert!(eh_sussurro_gm(b" gm ", b"save"));
    assert!(!eh_sussurro_gm(b"/gm", b"heal"));
    assert!(!eh_sussurro_gm(b"/GM", b"move 1,2"));
    assert!(!eh_sussurro_gm(b"jogador", b"heal"));
    assert!(!eh_sussurro_gm(b"gm2", b"heal"));
}

#[test]
fn move_aceita_somente_coordenadas_com_virgula() {
    assert_eq!(
        interpretar(b"move 2135,2147"),
        Ok(ComandoGm::Teleport { x: 2135, y: 2147 })
    );
    assert_eq!(
        interpretar(b"MOVE 0,0"),
        Ok(ComandoGm::Teleport { x: 0, y: 0 })
    );
    assert_eq!(
        interpretar(b"+move 2135,2147"),
        Err(RecusaGm::Desconhecido("+move".to_owned()))
    );
    assert_eq!(
        interpretar(b"teleport 2135,2147"),
        Err(RecusaGm::Desconhecido("teleport".to_owned()))
    );
    assert_eq!(interpretar(b"move 2135 2147"), Err(RecusaGm::UsoInvalido));
    assert_eq!(interpretar(b"move -1,2"), Err(RecusaGm::UsoInvalido));
    assert_eq!(interpretar(b"move 1"), Err(RecusaGm::UsoInvalido));
    assert_eq!(interpretar(b"move 1,2,3"), Err(RecusaGm::UsoInvalido));
}

#[test]
fn set_mapeia_somente_campos_canonicos() {
    assert_eq!(
        interpretar(b"set level 400"),
        Ok(ComandoGm::Set {
            alvo: None,
            campo: CampoGm::Level,
            valor: 400
        })
    );
    assert_eq!(
        interpretar(b"set attackrun 82"),
        Ok(ComandoGm::Set {
            alvo: None,
            campo: CampoGm::AttackRun,
            valor: 82
        })
    );
    assert_eq!(
        interpretar(b"set coin 100"),
        Ok(ComandoGm::Set {
            alvo: None,
            campo: CampoGm::Coin,
            valor: 100
        })
    );
    assert_eq!(interpretar(b"set gold 100"), Err(RecusaGm::UsoInvalido));
    assert_eq!(interpretar(b"set nivel 400"), Err(RecusaGm::UsoInvalido));
    assert_eq!(
        interpretar(b"set attack_run 82"),
        Err(RecusaGm::UsoInvalido)
    );
    assert_eq!(interpretar(b"set hp -1"), Err(RecusaGm::UsoInvalido));
    assert_eq!(
        interpretar(b"set desconhecido 1"),
        Err(RecusaGm::UsoInvalido)
    );
}

#[test]
fn item_heal_notice_save_e_recusas_sem_aliases() {
    assert_eq!(
        interpretar(b"item 401 120"),
        Ok(ComandoGm::Item {
            index: 401,
            qty: 120
        })
    );
    assert_eq!(
        interpretar(b"item 401"),
        Ok(ComandoGm::Item { index: 401, qty: 1 })
    );
    assert_eq!(
        interpretar(b"give 401"),
        Err(RecusaGm::Desconhecido("give".to_owned()))
    );
    assert_eq!(interpretar(b"heal"), Ok(ComandoGm::Heal));
    assert_eq!(
        interpretar(b"curar"),
        Err(RecusaGm::Desconhecido("curar".to_owned()))
    );
    assert_eq!(interpretar(b"heal extra"), Err(RecusaGm::UsoInvalido));
    assert_eq!(
        interpretar(b"notice servidor em teste"),
        Ok(ComandoGm::Notice {
            texto: "servidor em teste".to_owned()
        })
    );
    assert_eq!(
        interpretar(b"aviso servidor em teste"),
        Err(RecusaGm::Desconhecido("aviso".to_owned()))
    );
    assert_eq!(interpretar(b"save"), Ok(ComandoGm::Save));
    assert_eq!(
        interpretar(b"salvar"),
        Err(RecusaGm::Desconhecido("salvar".to_owned()))
    );
    assert_eq!(
        interpretar(b"/gm heal"),
        Err(RecusaGm::Desconhecido("/gm".to_owned()))
    );
    assert_eq!(
        interpretar(b"+heal"),
        Err(RecusaGm::Desconhecido("+heal".to_owned()))
    );
    assert_eq!(
        interpretar(b"inventado"),
        Err(RecusaGm::Desconhecido("inventado".to_owned()))
    );
    assert_eq!(interpretar(b""), Err(RecusaGm::Vazio));
    assert_eq!(interpretar(b"   "), Err(RecusaGm::Vazio));
}

#[test]
fn extras_de_gm_e_set_com_alvo() {
    assert_eq!(
        interpretar(b"set Bob magic 9"),
        Ok(ComandoGm::Set {
            alvo: Some("Bob".to_owned()),
            campo: CampoGm::Magic,
            valor: 9
        })
    );
    assert_eq!(
        interpretar(b"kick Bob"),
        Ok(ComandoGm::Kick {
            alvo: "Bob".to_owned()
        })
    );
    assert_eq!(interpretar(b"kick Bob extra"), Err(RecusaGm::UsoInvalido));
    assert_eq!(
        interpretar(b"mute Bob"),
        Ok(ComandoGm::Mute {
            alvo: "Bob".to_owned(),
            ativo: true
        })
    );
    assert_eq!(
        interpretar(b"mute Bob off"),
        Ok(ComandoGm::Mute {
            alvo: "Bob".to_owned(),
            ativo: false
        })
    );
    assert_eq!(interpretar(b"mute Bob talvez"), Err(RecusaGm::UsoInvalido));
    assert_eq!(
        interpretar(b"snoop Bob"),
        Ok(ComandoGm::Snoop {
            alvo: "Bob".to_owned()
        })
    );
    assert_eq!(interpretar(b"allsummon"), Ok(ComandoGm::AllSummon));
    assert_eq!(interpretar(b"allsummon 1"), Err(RecusaGm::UsoInvalido));
    assert_eq!(
        interpretar(b"create 2001"),
        Ok(ComandoGm::Create { mob_id: 2001 })
    );
    assert_eq!(interpretar(b"create 0"), Err(RecusaGm::UsoInvalido));
    assert_eq!(
        interpretar(b"create 2001 extra"),
        Err(RecusaGm::UsoInvalido)
    );
}
