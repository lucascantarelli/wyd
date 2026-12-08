//! Tipos de identidade do cliente 7662 (`GameLogin`, `GamePassword`, `NumericPin`).
//!
//! A página dona é `planejamento-0.1.0/wyd-db/docs/roadmap/WYDDB-004.md`. Os
//! testes inline do módulo não entram no recorte do job `coverage-db`, que roda
//! os alvos de integração: aqui os mesmos contratos são provados pelo API
//! pública, e é esta a cobertura que o piso de 85% enxerga.

use wyd_db::identidade::{GameLogin, GamePassword, IdentidadeError, NumericPin};

#[test]
fn login_do_jogo_tem_exatamente_16_bytes() {
    let bytes = [1u8; 16];
    let login = GameLogin::try_from(&bytes[..]).expect("16 bytes");
    assert_eq!(login.as_bytes(), &bytes);
    assert_eq!(login, login.clone());

    for tamanho in [0_usize, 15, 17, 32] {
        let erro = GameLogin::try_from(vec![0u8; tamanho].as_slice()).expect_err("tamanho errado");
        assert_eq!(
            erro,
            IdentidadeError::TamanhoInvalido {
                tipo: "GameLogin",
                esperado: 16,
                obtido: tamanho,
            }
        );
    }
}

#[test]
fn senha_do_jogo_tem_exatamente_12_bytes() {
    let bytes = [2u8; 12];
    let senha = GamePassword::try_from(&bytes[..]).expect("12 bytes");
    assert_eq!(senha.as_bytes(), &bytes);

    for tamanho in [11_usize, 13] {
        let erro =
            GamePassword::try_from(vec![0u8; tamanho].as_slice()).expect_err("tamanho errado");
        assert_eq!(
            erro,
            IdentidadeError::TamanhoInvalido {
                tipo: "GamePassword",
                esperado: 12,
                obtido: tamanho,
            }
        );
    }
}

#[test]
fn pin_numerico_tem_exatamente_6_bytes() {
    let bytes = [3u8; 6];
    let pin = NumericPin::try_from(&bytes[..]).expect("6 bytes");
    assert_eq!(pin.as_bytes(), &bytes);

    for tamanho in [5_usize, 7] {
        let erro = NumericPin::try_from(vec![0u8; tamanho].as_slice()).expect_err("tamanho errado");
        assert_eq!(
            erro,
            IdentidadeError::TamanhoInvalido {
                tipo: "NumericPin",
                esperado: 6,
                obtido: tamanho,
            }
        );
    }
}

#[test]
fn debug_dos_tres_tipos_nao_imprime_o_valor() {
    let login = GameLogin::try_from(&[0xAB; 16][..]).expect("16 bytes");
    let senha = GamePassword::try_from(&[0xCD; 12][..]).expect("12 bytes");
    let pin = NumericPin::try_from(&[0xEF; 6][..]).expect("6 bytes");

    for (texto, nome) in [
        (format!("{login:?}"), "GameLogin"),
        (format!("{senha:?}"), "GamePassword"),
        (format!("{pin:?}"), "NumericPin"),
    ] {
        assert!(texto.starts_with(nome), "{texto}");
        assert!(texto.contains("<redacted>"), "{texto}");
        for valor in ["ab", "AB", "171", "cd", "CD", "205", "ef", "EF", "239"] {
            assert!(!texto.contains(valor), "{texto} não pode conter {valor}");
        }
    }
}

#[test]
fn erro_de_tamanho_nomeia_tipo_esperado_e_obtido() {
    let erro = NumericPin::try_from(&[0u8; 5][..]).expect_err("5 bytes");
    assert_eq!(erro.to_string(), "NumericPin: esperado 6 bytes, recebido 5");
    assert!(std::error::Error::source(&erro).is_none());
    assert_eq!(
        format!("{erro:?}"),
        "TamanhoInvalido { tipo: \"NumericPin\", esperado: 6, obtido: 5 }"
    );
}
