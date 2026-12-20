#![cfg(feature = "pg")]

//! Processo real do `wyd-server` com PIN persistido no PostgreSQL: cadastro na primeira entrada,
//! 5 falhas, auditoria, bloqueio que sobrevive ao reinício do processo e recusa do PIN correto
//! enquanto bloqueado.

use std::io::Write;

use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::autenticacao::AccountSecure;
use wyd_protocol::payload::{CNFAccountLogin, WirePayload};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::login_comum::{ler_resposta, runtime, trocar_e_manter, url_setup, url_wyd_game, SENHA};
use super::sessao_pg::{limpar, semear, Cenario};
use super::sessao_processo_pg::{preparar_contas, Processo};

fn frame_pin(digitos: &[u8], change: i32) -> Vec<u8> {
    let mut token = [0u8; 6];
    let n = digitos.len().min(6);
    token[..n].copy_from_slice(&digitos[..n]);
    let secure = AccountSecure {
        numeric_token: token,
        unknown: [0u8; 10],
        change_numeric: change,
    };
    let mut frame = vec![0u8; AccountSecure::WIRE_LEN];
    secure.encode_into(&mut frame).expect("corpo AccountSecure");
    Header {
        size: AccountSecure::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::AccountSecure.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

fn alvo(cenario: &Cenario) -> String {
    format!("account:{}", cenario.account_id)
}

fn ler_estado(
    runtime: &tokio::runtime::Runtime,
    setup: &sqlx::PgPool,
    conta_id: i64,
) -> (bool, bool) {
    runtime.block_on(async {
        sqlx::query_as(
            "SELECT pin_hash IS NOT NULL, pin_locked_until IS NOT NULL
               FROM game.account WHERE id = $1",
        )
        .bind(conta_id)
        .fetch_one(setup)
        .await
        .expect("estado do PIN")
    })
}

fn contar_auditoria(
    runtime: &tokio::runtime::Runtime,
    setup: &sqlx::PgPool,
    cenario: &Cenario,
    action: &str,
) -> i64 {
    runtime.block_on(async {
        sqlx::query_scalar("SELECT count(*) FROM ops.audit_log WHERE action = $1 AND target = $2")
            .bind(action)
            .bind(alvo(cenario))
            .fetch_one(setup)
            .await
            .expect("contar auditoria do PIN")
    })
}

#[test]
fn processo_real_persiste_pin_bloqueio_e_auditoria_entre_reinicios() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: pin_processo_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = super::login_comum::abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let dsn = url_wyd_game(&base);
    let features = "login,game,metrics,-control,-delivery";
    let processo = Processo::subir_com(&contas, &dsn, 1, None, features);

    let (aceito, mut stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    stream
        .write_all(&frame_pin(b"4321", 0))
        .expect("cadastro do PIN");
    let resposta = ler_resposta(&mut stream);
    assert_eq!(resposta.opcode, Opcode::AccountSecure.wire());
    assert_eq!(resposta.pacote.len(), HEADER_SIZE);
    processo.esperar_linha("mode=cadastrado");
    drop(stream);
    processo.esperar_linha(&format!("result=aceito account={}", cenario.login));
    assert_eq!(
        ler_estado(&runtime, &setup, cenario.account_id),
        (true, false)
    );
    assert_eq!(
        contar_auditoria(&runtime, &setup, &cenario, "account.pin.register"),
        1
    );

    for tentativa in 1..=5 {
        let (aceito, mut stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
        assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
        stream
            .write_all(&frame_pin(b"0000", 0))
            .expect("PIN errado");
        let resposta = ler_resposta(&mut stream);
        assert_eq!(resposta.opcode, Opcode::AccountSecureFail.wire());
        assert_eq!(resposta.pacote.len(), HEADER_SIZE + 1);
        let (codigo, reason) = if tentativa == 5 {
            (3, "pin_bloqueado")
        } else {
            (2, "pin_incorreto")
        };
        assert_eq!(
            resposta.pacote[HEADER_SIZE], codigo,
            "tentativa {tentativa}"
        );
        drop(stream);
        processo.esperar_linha(&format!(
            "result=recusado account={} reason={reason}",
            cenario.login
        ));
    }
    assert_eq!(
        ler_estado(&runtime, &setup, cenario.account_id),
        (true, true)
    );
    assert_eq!(
        contar_auditoria(&runtime, &setup, &cenario, "account.pin.lockout"),
        1
    );
    drop(processo);

    // Reinício do processo: o bloqueio gravado em game.account continua valendo.
    let reiniciado = Processo::subir_com(&contas, &dsn, 1, None, features);
    let (aceito, mut stream) = trocar_e_manter(&reiniciado.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    stream
        .write_all(&frame_pin(b"4321", 0))
        .expect("PIN correto durante bloqueio");
    let resposta = ler_resposta(&mut stream);
    assert_eq!(resposta.opcode, Opcode::AccountSecureFail.wire());
    assert_eq!(resposta.pacote.len(), HEADER_SIZE + 1);
    assert_eq!(
        resposta.pacote[HEADER_SIZE], 3,
        "PinBloqueado após reinício"
    );
    drop(stream);
    reiniciado.esperar_linha(&format!(
        "result=recusado account={} reason=pin_bloqueado",
        cenario.login
    ));
    drop(reiniciado);

    runtime.block_on(async {
        sqlx::query("DELETE FROM ops.audit_log WHERE target = $1")
            .bind(alvo(&cenario))
            .execute(&setup)
            .await
            .expect("limpar auditoria do PIN");
        limpar(&setup, &cenario).await;
    });
}
