use super::*;

const CHAVE: &str = "chave-de-teste";
const AGORA: i64 = 1_700_000_000;

#[test]
fn monta_verifica_e_limita_token() {
    let token = montar(CHAVE, "Teste01", 1, 2, 3, AGORA).expect("monta");
    assert!(token.starts_with("*3 3 2 "));
    assert!(token.len() < TAMANHO_TOKEN);
    let claims = verificar(CHAVE, "teste01", 1, 3, &token, AGORA).expect("verifica");
    assert_eq!(
        claims,
        Claims {
            grupo: 1,
            canal: 3,
            slot: 2,
            expira_em: AGORA + VALIDADE_SEGUNDOS
        }
    );
    assert_eq!(digest(&token).len(), 32);
}

#[test]
fn recusa_chave_assinatura_canal_grupo_conta_e_expiracao() {
    let token = montar(CHAVE, "teste01", 1, 0, 2, AGORA).expect("monta");
    assert_eq!(
        verificar("", "teste01", 1, 2, &token, AGORA),
        Err(ErroTroca::ChaveAusente)
    );
    assert_eq!(
        verificar("outra", "teste01", 1, 2, &token, AGORA),
        Err(ErroTroca::AssinaturaInvalida)
    );
    assert_eq!(
        verificar(CHAVE, "teste02", 1, 2, &token, AGORA),
        Err(ErroTroca::AssinaturaInvalida)
    );
    assert_eq!(
        verificar(CHAVE, "teste01", 2, 2, &token, AGORA),
        Err(ErroTroca::AssinaturaInvalida)
    );
    assert_eq!(
        verificar(CHAVE, "teste01", 1, 3, &token, AGORA),
        Err(ErroTroca::CanalDivergente)
    );
    assert_eq!(
        verificar(CHAVE, "teste01", 1, 2, &token, AGORA + VALIDADE_SEGUNDOS),
        Err(ErroTroca::Expirado)
    );
}

#[test]
fn recusa_formato_invalido_e_limites_de_montagem() {
    for token in [
        "",
        "abc",
        "*2 2 0 1 2 3 4 5 6",
        "*2 3 0 1 2 3 4 5 6 0",
        "*2 2 0 1 2 3 4 5 6 x",
    ] {
        assert_eq!(ler_token(token), Err(ErroTroca::FormatoInvalido), "{token}");
    }
    assert_eq!(
        montar("", "teste01", 1, 0, 2, AGORA),
        Err(ErroTroca::ChaveAusente)
    );
    assert_eq!(
        montar(CHAVE, "teste01", 1, 4, 2, AGORA),
        Err(ErroTroca::FormatoInvalido)
    );
    assert_eq!(
        montar(CHAVE, "teste01", 1, 0, 0, AGORA),
        Err(ErroTroca::FormatoInvalido)
    );
    assert_eq!(
        verificar(CHAVE, "teste01", 1, 2, "*2 2 4 1 2 3 4 5 6 4", AGORA),
        Err(ErroTroca::SlotInvalido)
    );
}

#[test]
fn campo_zero_reconhece_token_e_ignora_senha() {
    let mut zero = [0u8; TAMANHO_TOKEN];
    zero[..8].copy_from_slice(b"*2 2 0 1");
    assert_eq!(
        token_no_campo_zero(&zero),
        EntradaDeToken::Token("*2 2 0 1")
    );
    zero.fill(0);
    assert_eq!(token_no_campo_zero(&zero), EntradaDeToken::SemToken);
    zero[..4].copy_from_slice(&[b'*', 0xFF, 0, 0]);
    assert_eq!(token_no_campo_zero(&zero), EntradaDeToken::FormatoInvalido);
}

#[test]
fn interpreta_srv_com_nome_texto_e_canal_atual() {
    assert_eq!(interpretar_srv(b"Outro", b"2", 1), ComandoSrv::Ignorar);
    assert_eq!(interpretar_srv(b" srv ", b" 2 ", 1), ComandoSrv::Destino(2));
    assert_eq!(interpretar_srv(b"/srv", b"2", 1), ComandoSrv::Destino(2));
    assert_eq!(interpretar_srv(b"srv", b"1", 1), ComandoSrv::MesmoCanal);
    for texto in [b"".as_slice(), b"abc", b"0", b"11", b"2 3", b"-1"] {
        assert_eq!(interpretar_srv(b"srv", texto, 1), ComandoSrv::AlvoInvalido);
    }
    assert_eq!(interpretar_srv(b"srv", b"3", 1), ComandoSrv::Destino(3));
}
