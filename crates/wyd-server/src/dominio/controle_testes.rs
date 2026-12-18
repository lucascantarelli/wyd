//! Testes unitários do domínio de controle.

use super::*;

#[test]
fn interpreta_kick_e_broadcast_com_escopo_objeto_e_legado() {
    assert_eq!(
        Comando::de_json("{\"action\":\"kick\",\"session_id\":88}"),
        Ok(Comando::Kick { session_id: 88 })
    );
    let todos =
        Comando::de_json("{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":{\"all\":true}}");
    assert_eq!(
        todos,
        Ok(Comando::Broadcast {
            message: String::from("oi"),
            escopo: EscopoBroadcast::Todos,
        })
    );
    let canal = Comando::de_json(
        "{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":{\"group_id\":1,\"channel\":2}}",
    );
    assert_eq!(
        canal,
        Ok(Comando::Broadcast {
            message: String::from("oi"),
            escopo: EscopoBroadcast::Canal { grupo: 1, canal: 2 },
        })
    );
    assert_eq!(
        Comando::de_json("{\"action\":\"broadcast\",\"message\":\"oi\"}"),
        Ok(Comando::Broadcast {
            message: String::from("oi"),
            escopo: EscopoBroadcast::Todos,
        })
    );
    assert_eq!(
        Comando::de_json("{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":\"1:2\"}"),
        Ok(Comando::Broadcast {
            message: String::from("oi"),
            escopo: EscopoBroadcast::Canal { grupo: 1, canal: 2 },
        })
    );
    assert_eq!(
        Comando::de_json("{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":\"all\"}"),
        Ok(Comando::Broadcast {
            message: String::from("oi"),
            escopo: EscopoBroadcast::Todos,
        })
    );
}

#[test]
fn recusa_campos_e_valores_invalidos_com_motivo_tipado() {
    assert_eq!(Comando::de_json("{}"), Err(ErroComando::CampoAusente));
    assert_eq!(
        Comando::de_json("{\"action\":\"nada\"}"),
        Err(ErroComando::AcaoDesconhecida)
    );
    assert_eq!(
        Comando::de_json("{\"action\":\"kick\"}"),
        Err(ErroComando::CampoAusente)
    );
    assert_eq!(
        Comando::de_json("{\"action\":\"kick\",\"session_id\":0}"),
        Err(ErroComando::SessaoInvalida)
    );
    assert_eq!(
        Comando::de_json("{\"action\":\"kick\",\"session_id\":\"x\"}"),
        Err(ErroComando::SessaoInvalida)
    );
    assert_eq!(
        Comando::de_json("{\"action\":\"broadcast\"}"),
        Err(ErroComando::CampoAusente)
    );
    assert_eq!(
        Comando::de_json("{\"action\":\"broadcast\",\"message\":\"\"}"),
        Err(ErroComando::MensagemVazia)
    );
    assert_eq!(
        Comando::de_json(&format!(
            "{{\"action\":\"broadcast\",\"message\":\"{}\"}}",
            "a".repeat(MENSAGEM_MAX + 1)
        )),
        Err(ErroComando::MensagemLonga)
    );
    assert_eq!(
        Comando::de_json("não é json"),
        Err(ErroComando::CorpoInvalido)
    );
    for escopo in [
        "{}",
        "{\"all\":true,\"group_id\":1,\"channel\":2}",
        "{\"group_id\":1}",
        "{\"group_id\":10,\"channel\":2}",
        "{\"group_id\":1,\"channel\":11}",
        "\"1\"",
        "\"10:1\"",
    ] {
        let corpo = format!("{{\"action\":\"broadcast\",\"message\":\"oi\",\"scope\":{escopo}}}");
        assert_eq!(
            Comando::de_json(&corpo),
            Err(ErroComando::EscopoInvalido),
            "{escopo}"
        );
    }
}

#[test]
fn escopo_alcanca_todos_ou_apenas_o_canal_exato() {
    let todos = EscopoBroadcast::Todos;
    assert!(todos.alcanca(1, 1));
    assert!(todos.alcanca(2, 10));
    let canal = EscopoBroadcast::Canal { grupo: 1, canal: 2 };
    assert!(canal.alcanca(1, 2));
    assert!(!canal.alcanca(1, 1));
    assert!(!canal.alcanca(2, 2));
    assert!(EscopoBroadcast::Canal { grupo: 1, canal: 2 }.valido());
    assert!(!EscopoBroadcast::Canal {
        grupo: 10,
        canal: 2
    }
    .valido());
    assert!(!EscopoBroadcast::Canal { grupo: 1, canal: 0 }.valido());
}

#[test]
fn token_vazio_fecha_e_token_certo_autoriza() {
    assert!(!autorizar_token("", ""));
    assert!(!autorizar_token("segredo", ""));
    assert!(!autorizar_token("outro", "segredo"));
    assert!(!autorizar_token("segredx", "segredo"));
    assert!(autorizar_token(" segredo ", "segredo"));
}

#[test]
fn papel_member_e_negado_e_ausente_ou_admin_e_permitido() {
    assert!(!papel_permitido(Some("member")));
    assert!(!papel_permitido(Some("MEMBER")));
    assert!(papel_permitido(None));
    assert!(papel_permitido(Some("admin")));
}
