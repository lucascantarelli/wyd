use super::*;
use crate::dominio::login::Recusa;

fn fonte(senha: &str) -> Contas {
    let hash = hash_de_senha(senha).expect("hash");
    Contas::de_texto(&format!("# dev\nteste01:{hash}\n")).expect("fonte")
}

fn fonte_com_pin(senha: &str, pin: &str) -> Contas {
    let senha_hash = hash_de_senha(senha).expect("hash");
    let pin_hash = hash_de_pin(pin).expect("hash pin");
    Contas::de_texto(&format!("teste01:{senha_hash}:{pin_hash}\n")).expect("fonte")
}

#[test]
fn senha_certa_aceita_e_senha_errada_recusa() {
    let contas = fonte("teste1234");
    assert!(contas.conferir("teste01", b"teste1234\0\0\0").is_ok());
    assert_eq!(
        contas.conferir("teste01", b"errada00000\0"),
        Err(Recusa::SenhaIncorreta)
    );
    assert_eq!(
        contas.conferir("naoexiste", b"teste1234\0\0\0"),
        Err(Recusa::ContaDesconhecida)
    );
}

#[test]
fn login_ignora_caixa_e_espacos() {
    let contas = fonte("teste1234");
    assert!(contas.conferir("  TESTE01 ", b"teste1234\0\0\0").is_ok());
    assert_eq!(contas.len(), 1);
}

#[test]
fn senha_vazia_e_recusada_sem_consultar_hash() {
    let contas = fonte("teste1234");
    assert_eq!(
        contas.conferir("teste01", b"\0\0\0\0\0\0\0\0\0\0\0\0"),
        Err(Recusa::SenhaIncorreta)
    );
}

#[test]
fn linha_sem_hash_e_erro_de_arquivo() {
    assert!(Contas::de_texto("sem_hash\n").is_err());
    assert!(Contas::de_texto("conta:nao-e-argon2\n").is_err());
    assert!(Contas::de_texto("conta:hash:pin:extra\n").is_err());
}

#[test]
fn arquivo_aceita_pin_e_recusa_hash_de_pin_invalido() {
    let contas = fonte_com_pin("teste1234", "4321");
    assert!(contas.pin_configurado("teste01"));
    assert!(!fonte("teste1234").pin_configurado("teste01"));
    let senha_hash = hash_de_senha("teste1234").expect("hash");
    assert!(Contas::de_texto(&format!("teste01:{senha_hash}:nao-e-argon2\n")).is_err());
    assert!(Contas::de_texto(&format!("teste01:{senha_hash}:\n")).is_err());
}

#[test]
fn confere_pin_certo_e_recusa_errado_e_formato() {
    let contas = fonte_com_pin("teste1234", "4321");
    assert_eq!(
        contas.conferir_pin("teste01", b"4321"),
        Ok(ResultadoPin::Conferido)
    );
    assert_eq!(
        contas.conferir_pin("teste01", b"0000"),
        Err(ErroPin::Incorreto)
    );
    assert_eq!(contas.conferir_pin("teste01", b"12"), Err(ErroPin::Formato));
}

#[test]
fn aceita_pin_duplicado_do_alterar_so_com_cauda_repetida() {
    let contas = fonte_com_pin("teste1234", "8642");
    assert_eq!(
        contas.conferir_pin("teste01", b"864286"),
        Ok(ResultadoPin::Conferido)
    );
    assert_eq!(
        contas.conferir_pin("teste01", b"864285"),
        Err(ErroPin::Incorreto)
    );
}

#[test]
fn primeira_entrada_cadastra_pin_e_proximas_conferem() {
    let contas = fonte("teste1234");
    assert_eq!(
        contas.conferir_pin("teste01", b"9876"),
        Ok(ResultadoPin::Cadastrado)
    );
    assert!(contas.pin_configurado("teste01"));
    assert_eq!(
        contas.conferir_pin("teste01", b"9876"),
        Ok(ResultadoPin::Conferido)
    );
    assert_eq!(
        contas.conferir_pin("teste01", b"0000"),
        Err(ErroPin::Incorreto)
    );
}

#[test]
fn cinco_falhas_bloqueiam_e_pin_certo_nao_fura_bloqueio() {
    let contas = fonte_com_pin("teste1234", "4321");
    for _ in 0..4 {
        assert_eq!(
            contas.conferir_pin("teste01", b"0000"),
            Err(ErroPin::Incorreto)
        );
    }
    assert_eq!(
        contas.conferir_pin("teste01", b"0000"),
        Err(ErroPin::Bloqueado)
    );
    assert_eq!(
        contas.conferir_pin("teste01", b"4321"),
        Err(ErroPin::Bloqueado)
    );
}

#[test]
fn pin_certo_zera_tentativas_antes_do_limite() {
    let contas = fonte_com_pin("teste1234", "4321");
    for _ in 0..4 {
        assert_eq!(
            contas.conferir_pin("teste01", b"0000"),
            Err(ErroPin::Incorreto)
        );
    }
    assert_eq!(
        contas.conferir_pin("teste01", b"4321"),
        Ok(ResultadoPin::Conferido)
    );
    assert_eq!(
        contas.conferir_pin("teste01", b"0000"),
        Err(ErroPin::Incorreto)
    );
}

#[test]
fn altera_pin_e_novo_passa_a_conferir() {
    let contas = fonte_com_pin("teste1234", "4321");
    assert_eq!(
        contas.alterar_pin("teste01", b"567890"),
        Ok(ResultadoPin::Alterado)
    );
    assert_eq!(
        contas.conferir_pin("teste01", b"4321"),
        Err(ErroPin::Incorreto)
    );
    assert_eq!(
        contas.conferir_pin("teste01", b"567890"),
        Ok(ResultadoPin::Conferido)
    );
}

#[test]
fn alterar_pin_invalido_nao_troca_e_conta_ausente_recusa() {
    let contas = fonte_com_pin("teste1234", "4321");
    assert_eq!(contas.alterar_pin("teste01", b"12"), Err(ErroPin::Formato));
    assert_eq!(
        contas.conferir_pin("teste01", b"4321"),
        Ok(ResultadoPin::Conferido)
    );
    assert_eq!(
        contas.alterar_pin("naoexiste", b"5678"),
        Err(ErroPin::Incorreto)
    );
}
