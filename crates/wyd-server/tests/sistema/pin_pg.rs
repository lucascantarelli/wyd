#![cfg(feature = "pg")]

//! PIN persistido em `game.account`, bloqueio por tentativas e auditoria em `ops.audit_log` contra
//! PostgreSQL 17 real, pelo adaptador de produção `ContasComPin`.
//!
//! Prova o que só o banco pode provar: hash Argon2id gravado, contador e bloqueio que sobrevivem a
//! uma nova instância do adaptador, reset no PIN correto ou na expiração, troca de PIN, auditoria
//! sem PIN/hash no detalhe, recusa de conta ausente, cadastro concorrente com um único hash e uma
//! única auditoria e hash inválido no banco que permanece intacto. Sem
//! `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, retorna sem rodar.

use std::sync::{Arc, Barrier};

use sqlx::PgPool;
use tokio::runtime::Runtime;
use wyd_server::adaptador::saida::arquivo::{hash_de_senha, Contas};
use wyd_server::adaptador::saida::postgres::contas::ContasComPin;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::dominio::pin::{ErroPin, ResultadoPin};
use wyd_server::porta::contas::FonteContas;

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};
use super::sessao_pg::{limpar, semear, Cenario};

fn montar_fonte(base: &str, login: &str) -> ContasComPin {
    let hash = hash_de_senha("senha-de-teste").expect("hash de senha");
    let arquivo: Arc<dyn FonteContas> =
        Arc::new(Contas::de_texto(&format!("{login}:{hash}\n")).expect("fonte"));
    ContasComPin::nova(
        arquivo,
        Arc::new(SessaoPostgres::abrir(&url_wyd_game(base)).expect("abrir adapter como wyd_game")),
    )
}

fn alvo(cenario: &Cenario) -> String {
    format!("account:{}", cenario.account_id)
}

fn estado(runtime: &Runtime, pool: &PgPool, conta_id: i64) -> (Option<String>, i16, bool) {
    runtime.block_on(async {
        sqlx::query_as(
            "SELECT pin_hash, pin_failure_count, pin_locked_until IS NOT NULL
               FROM game.account WHERE id = $1",
        )
        .bind(conta_id)
        .fetch_one(pool)
        .await
        .expect("estado do PIN")
    })
}

fn auditoria(
    runtime: &Runtime,
    pool: &PgPool,
    cenario: &Cenario,
    action: &str,
) -> (String, i64, String, String) {
    runtime.block_on(async {
        sqlx::query_as(
            "SELECT actor_kind, actor_id, detail, target
               FROM ops.audit_log
              WHERE action = $1 AND target = $2
              ORDER BY id DESC LIMIT 1",
        )
        .bind(action)
        .bind(alvo(cenario))
        .fetch_one(pool)
        .await
        .unwrap_or_else(|erro| panic!("auditoria {action}: {erro}"))
    })
}

fn contar_auditoria(runtime: &Runtime, pool: &PgPool, cenario: &Cenario, action: &str) -> i64 {
    runtime.block_on(async {
        sqlx::query_scalar("SELECT count(*) FROM ops.audit_log WHERE action = $1 AND target = $2")
            .bind(action)
            .bind(alvo(cenario))
            .fetch_one(pool)
            .await
            .expect("contar auditoria")
    })
}

fn expirar_bloqueio(runtime: &Runtime, pool: &PgPool, conta_id: i64) {
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.account SET pin_locked_until = now() - interval '1 second' WHERE id = $1",
        )
        .bind(conta_id)
        .execute(pool)
        .await
        .expect("expirar bloqueio");
    });
}

fn encerrar(runtime: &Runtime, pool: &PgPool, cenario: &Cenario) {
    runtime.block_on(async {
        sqlx::query("DELETE FROM ops.audit_log WHERE target = $1")
            .bind(alvo(cenario))
            .execute(pool)
            .await
            .expect("limpar auditoria do PIN");
        limpar(pool, cenario).await;
    });
}

#[test]
fn pin_persiste_bloqueia_reseta_troca_e_audita_sem_segredo() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: pin_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    let fonte = montar_fonte(&base, &cenario.login);
    assert!(!fonte.pin_configurado(&cenario.login));
    assert_eq!(
        fonte.conferir_pin(&cenario.login, b"4321"),
        Ok(ResultadoPin::Cadastrado)
    );
    let (hash_inicial, falhas, bloqueado) = estado(&runtime, &setup, cenario.account_id);
    let hash_inicial = hash_inicial.expect("pin_hash gravado");
    assert!(hash_inicial.starts_with("$argon2id$"), "{hash_inicial}");
    assert_eq!(falhas, 0);
    assert!(!bloqueado);
    assert!(fonte.pin_configurado(&cenario.login));

    let (actor_kind, actor_id, detail, target) =
        auditoria(&runtime, &setup, &cenario, "account.pin.register");
    assert_eq!(actor_kind, "account");
    assert_eq!(actor_id, cenario.account_id);
    assert_eq!(target, alvo(&cenario));
    assert!(!detail.contains("4321"), "{detail}");
    assert!(!detail.contains(&hash_inicial), "{detail}");

    assert_eq!(
        fonte.conferir_pin(&cenario.login, b"0000"),
        Err(ErroPin::Incorreto)
    );
    assert_eq!(estado(&runtime, &setup, cenario.account_id).1, 1);
    assert_eq!(
        fonte.conferir_pin(&cenario.login, b"4321"),
        Ok(ResultadoPin::Conferido)
    );
    let (hash_apos_conferencia, falhas, bloqueado) = estado(&runtime, &setup, cenario.account_id);
    assert_eq!(
        hash_apos_conferencia.as_deref(),
        Some(hash_inicial.as_str())
    );
    assert_eq!((falhas, bloqueado), (0, false));
    assert_eq!(
        contar_auditoria(&runtime, &setup, &cenario, "account.pin.register"),
        1,
        "conferir PIN existente não repete o cadastro"
    );

    for tentativa in 1..=5 {
        let esperado = if tentativa == 5 {
            Err(ErroPin::Bloqueado)
        } else {
            Err(ErroPin::Incorreto)
        };
        assert_eq!(
            fonte.conferir_pin(&cenario.login, b"0000"),
            esperado,
            "tentativa {tentativa}"
        );
    }
    let (_, falhas, bloqueado) = estado(&runtime, &setup, cenario.account_id);
    assert_eq!((falhas, bloqueado), (5, true));
    let (actor_kind, actor_id, detail, _) =
        auditoria(&runtime, &setup, &cenario, "account.pin.lockout");
    assert_eq!(actor_kind, "account");
    assert_eq!(actor_id, cenario.account_id);
    assert!(detail.contains("\"failure_count\":5"), "{detail}");
    assert!(detail.contains("\"lock_seconds\":600"), "{detail}");
    assert!(!detail.contains("0000"), "{detail}");

    // Nova instância do adaptador (equivalente a reiniciar o processo): o bloqueio persiste.
    let reiniciado = montar_fonte(&base, &cenario.login);
    assert_eq!(
        reiniciado.conferir_pin(&cenario.login, b"4321"),
        Err(ErroPin::Bloqueado)
    );
    assert_eq!(estado(&runtime, &setup, cenario.account_id).1, 5);

    // Bloqueio expirado: o PIN correto zera as falhas e o bloqueio.
    expirar_bloqueio(&runtime, &setup, cenario.account_id);
    assert_eq!(
        reiniciado.conferir_pin(&cenario.login, b"4321"),
        Ok(ResultadoPin::Conferido)
    );
    let (_, falhas, bloqueado) = estado(&runtime, &setup, cenario.account_id);
    assert_eq!((falhas, bloqueado), (0, false));

    assert_eq!(
        reiniciado.alterar_pin(&cenario.login, b"5678"),
        Ok(ResultadoPin::Alterado)
    );
    let (hash_novo, falhas, bloqueado) = estado(&runtime, &setup, cenario.account_id);
    let hash_novo = hash_novo.expect("hash novo");
    assert_ne!(hash_novo, hash_inicial);
    assert_eq!((falhas, bloqueado), (0, false));
    let (actor_kind, actor_id, detail, _) =
        auditoria(&runtime, &setup, &cenario, "account.pin.change");
    assert_eq!(actor_kind, "account");
    assert_eq!(actor_id, cenario.account_id);
    assert!(!detail.contains("5678"), "{detail}");
    assert!(!detail.contains(&hash_novo), "{detail}");

    assert_eq!(
        reiniciado.conferir_pin(&cenario.login, b"4321"),
        Err(ErroPin::Incorreto),
        "PIN antigo recusado após a troca"
    );
    assert_eq!(
        reiniciado.conferir_pin(&cenario.login, b"5678"),
        Ok(ResultadoPin::Conferido)
    );

    let ausente = format!("a{}", &cenario.login[1..]);
    assert!(
        reiniciado.pin_configurado(&ausente),
        "conta ausente fecha a entrada"
    );
    assert_eq!(
        reiniciado.conferir_pin(&ausente, b"4321"),
        Err(ErroPin::Incorreto)
    );
    assert_eq!(
        reiniciado.alterar_pin(&ausente, b"4321"),
        Err(ErroPin::Incorreto)
    );

    encerrar(&runtime, &setup, &cenario);
}

#[test]
fn primeiro_cadastro_concorrente_gera_um_hash_e_uma_auditoria() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: pin_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    let fontes = [
        montar_fonte(&base, &cenario.login),
        montar_fonte(&base, &cenario.login),
    ];
    let barreira = Arc::new(Barrier::new(fontes.len()));
    let threads: Vec<_> = fontes
        .into_iter()
        .map(|fonte| {
            let login = cenario.login.clone();
            let barreira = Arc::clone(&barreira);
            std::thread::spawn(move || {
                barreira.wait();
                fonte.conferir_pin(&login, b"4321")
            })
        })
        .collect();
    let resultados: Vec<_> = threads
        .into_iter()
        .map(|thread| thread.join().expect("thread do PIN"))
        .collect();
    assert_eq!(
        resultados
            .iter()
            .filter(|resultado| **resultado == Ok(ResultadoPin::Cadastrado))
            .count(),
        1,
        "{resultados:?}"
    );
    assert_eq!(
        resultados
            .iter()
            .filter(|resultado| **resultado == Ok(ResultadoPin::Conferido))
            .count(),
        1,
        "{resultados:?}"
    );
    let (hash, falhas, bloqueado) = estado(&runtime, &setup, cenario.account_id);
    let hash = hash.expect("pin_hash gravado");
    assert!(hash.starts_with("$argon2id$"), "{hash}");
    assert_eq!((falhas, bloqueado), (0, false));
    assert_eq!(
        contar_auditoria(&runtime, &setup, &cenario, "account.pin.register"),
        1
    );
    encerrar(&runtime, &setup, &cenario);
}

#[test]
fn pin_hash_invalido_no_banco_recusa_sem_sobrescrever() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: pin_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(async {
        sqlx::query("UPDATE game.account SET pin_hash = $2 WHERE id = $1")
            .bind(cenario.account_id)
            .bind("$argon2id$invalido")
            .execute(&setup)
            .await
            .expect("gravar hash inválido");
    });
    let fonte = montar_fonte(&base, &cenario.login);
    assert_eq!(
        fonte.conferir_pin(&cenario.login, b"4321"),
        Err(ErroPin::Incorreto)
    );
    let (hash, falhas, _) = estado(&runtime, &setup, cenario.account_id);
    assert_eq!(hash.as_deref(), Some("$argon2id$invalido"));
    assert_eq!(falhas, 0);
    assert_eq!(
        contar_auditoria(&runtime, &setup, &cenario, "account.pin.register"),
        0
    );
    encerrar(&runtime, &setup, &cenario);
}
