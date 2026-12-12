#![cfg(feature = "pg")]

//! Integração de imposto e preço (ADM-07) contra PostgreSQL 17.
//!
//! Exige `WYD_ADMIN_TEST_URL` (superusuário, prepara fixtures) e
//! `WYD_DB_URL_ADMIN` (runtime `wyd_admin`). A série de migrations é aplicada
//! externamente pelo CI/ambiente local; o teste não pula por falta de DSN.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::sync::Mutex;
use wyd_admin::adaptadores::entrada::http::autenticacao::ConfigAuth;
use wyd_admin::adaptadores::entrada::http::despacho::avaliar_com_banco;
use wyd_admin::bootstrap::banco::{Banco, PedidoImposto, PedidoPreco, ResultadoAcao};
use wyd_admin::dominio::economia::imposto::CorpoImposto;
use wyd_admin::dominio::economia::preco::CorpoPreco;
use wyd_admin::dominio::economia::ErroEconomia;
use wyd_admin::dominio::papel::Papel;

static SERIAL: Mutex<()> = Mutex::const_new(());
const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ";
const CORPO_IMPOSTO: &str = r#"{"tax_rate_bps":500,"expected_tax_rate_bps":1000}"#;
const CORPO_PRECO: &str =
    r#"{"buy_price":1200,"sell_price":800,"expected_buy_price":1000,"expected_sell_price":700}"#;
const ROTA_IMPOSTO: &str = "/cities/{code}/tax";
const ROTA_PRECO: &str = "/items/{item_index}/prices/{npc_id}";

struct Cenario {
    setup: PgPool,
    banco: Banco,
    staff: i64,
}

fn url_setup() -> String {
    std::env::var("WYD_ADMIN_TEST_URL")
        .expect("WYD_ADMIN_TEST_URL (superusuario) precisa estar definida para o alvo pg")
}

fn url_runtime() -> String {
    std::env::var("WYD_DB_URL_ADMIN")
        .expect("WYD_DB_URL_ADMIN (wyd_admin) precisa estar definida para o alvo pg")
}

async fn preparar() -> Cenario {
    let setup = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url_setup())
        .await
        .expect("conectar como superusuario");
    sqlx::query(
        "TRUNCATE game.city, game.item_price, ops.audit_log,
                  ops.idempotency_record, game.account, portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(&setup)
    .await
    .expect("limpar fixtures");
    let staff: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('staff-economia@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar staff");
    sqlx::query(
        "INSERT INTO game.city (code, name, tax_rate_bps)
         VALUES ('armia', 'Armia', 1000),
                ('azran', 'Azran', 1000)",
    )
    .execute(&setup)
    .await
    .expect("criar cidades");
    sqlx::query(
        "INSERT INTO game.item_price (item_index, npc_id, buy_price, sell_price)
         VALUES (100, 7, 1000, 700),
                (101, 7, 500, 250)",
    )
    .execute(&setup)
    .await
    .expect("criar precos");

    let banco = Banco::conectar(&url_runtime())
        .await
        .expect("conectar como wyd_admin");
    Cenario {
        setup,
        banco,
        staff,
    }
}

fn pedido_imposto(code: &str, staff: i64, chave: &str, corpo: &str) -> PedidoImposto {
    PedidoImposto {
        code: code.to_string(),
        staff_person_id: staff,
        trace_id: "trace-imposto".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoImposto::de_json(corpo).expect("corpo de imposto"),
    }
}

fn pedido_preco(item_index: i32, npc_id: i32, staff: i64, chave: &str, corpo: &str) -> PedidoPreco {
    PedidoPreco {
        item_index,
        npc_id,
        staff_person_id: staff,
        trace_id: "trace-preco".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoPreco::de_json(corpo).expect("corpo de preco"),
    }
}

async fn alterar_imposto(
    banco: &Banco,
    code: &str,
    staff: i64,
    chave: &str,
    corpo: &str,
) -> Result<ResultadoAcao<wyd_admin::dominio::economia::imposto::RespostaImposto>, ErroEconomia> {
    banco
        .alterar_imposto(&pedido_imposto(code, staff, chave, corpo))
        .await
}

async fn alterar_preco(
    banco: &Banco,
    item_index: i32,
    npc_id: i32,
    staff: i64,
    chave: &str,
    corpo: &str,
) -> Result<ResultadoAcao<wyd_admin::dominio::economia::preco::RespostaPreco>, ErroEconomia> {
    banco
        .alterar_preco(&pedido_preco(item_index, npc_id, staff, chave, corpo))
        .await
}

async fn contar(pool: &PgPool, consulta: &'static str) -> i64 {
    sqlx::query_scalar(consulta)
        .fetch_one(pool)
        .await
        .expect("contar linhas")
}

async fn estado_idempotencia(pool: &PgPool, rota: &str, chave: &str) -> Option<String> {
    sqlx::query_scalar(
        "SELECT state FROM ops.idempotency_record
         WHERE caller = 'portal' AND method = 'PUT' AND route = $1 AND key = $2",
    )
    .bind(rota)
    .bind(chave)
    .fetch_optional(pool)
    .await
    .expect("estado da chave")
}

#[tokio::test]
async fn atualiza_imposto_e_audita_sem_criar_linha() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let antes = contar(&c.setup, "SELECT count(*) FROM game.city").await;

    let resposta = alterar_imposto(
        &c.banco,
        "armia",
        c.staff,
        "chave-imposto-0001",
        CORPO_IMPOSTO,
    )
    .await
    .expect("atualizar imposto");
    let ResultadoAcao::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert_eq!(resposta.code, "armia");
    assert_eq!(resposta.tax_rate_bps, 500);
    assert!(!resposta.updated_at.is_empty());
    assert_eq!(resposta.audit_id, 1);

    let tax: i32 = sqlx::query_scalar("SELECT tax_rate_bps FROM game.city WHERE code = 'armia'")
        .fetch_one(&c.setup)
        .await
        .unwrap();
    assert_eq!(tax, 500);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.city").await,
        antes,
        "a rota não pode criar cidade"
    );

    let (actor_kind, actor_id, action, target, detail): (
        String,
        Option<i64>,
        String,
        String,
        String,
    ) = sqlx::query_as(
        "SELECT actor_kind, actor_id, action, target, detail
           FROM ops.audit_log ORDER BY id",
    )
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!(actor_kind, "person");
    assert_eq!(actor_id, Some(c.staff));
    assert_eq!(action, "admin.city.tax");
    assert_eq!(target, "city:armia");
    let detalhe: serde_json::Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(detalhe["before"]["tax_rate_bps"], 1000);
    assert_eq!(detalhe["after"]["tax_rate_bps"], 500);
}

#[tokio::test]
async fn imposto_fora_da_faixa_nao_toca_o_banco() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    for (corpo, chave) in [
        (
            r#"{"tax_rate_bps":-1,"expected_tax_rate_bps":1000}"#,
            "chave-imposto-0002",
        ),
        (
            r#"{"tax_rate_bps":10001,"expected_tax_rate_bps":1000}"#,
            "chave-imposto-0003",
        ),
    ] {
        let erro = alterar_imposto(&c.banco, "armia", c.staff, chave, corpo)
            .await
            .unwrap_err();
        assert_eq!(erro, ErroEconomia::RegraViolacao);
        assert_eq!(
            estado_idempotencia(&c.setup, ROTA_IMPOSTO, chave).await,
            None
        );
    }
    let tax: i32 = sqlx::query_scalar("SELECT tax_rate_bps FROM game.city WHERE code = 'armia'")
        .fetch_one(&c.setup)
        .await
        .unwrap();
    assert_eq!(tax, 1000);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn cidade_ausente_e_404_com_chave_falha() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = alterar_imposto(
        &c.banco,
        "noatun",
        c.staff,
        "chave-imposto-0004",
        CORPO_IMPOSTO,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroEconomia::CidadeNaoEncontrada);
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_IMPOSTO, "chave-imposto-0004")
            .await
            .as_deref(),
        Some("failed")
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn imposto_esperado_divergente_e_409_sem_escrever() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = alterar_imposto(
        &c.banco,
        "armia",
        c.staff,
        "chave-imposto-0005",
        r#"{"tax_rate_bps":500,"expected_tax_rate_bps":999}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroEconomia::EstadoDivergente);
    let tax: i32 = sqlx::query_scalar("SELECT tax_rate_bps FROM game.city WHERE code = 'armia'")
        .fetch_one(&c.setup)
        .await
        .unwrap();
    assert_eq!(tax, 1000);
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_IMPOSTO, "chave-imposto-0005")
            .await
            .as_deref(),
        Some("failed")
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn replay_do_imposto_nao_duplica_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let pedido = pedido_imposto("armia", c.staff, "chave-imposto-0006", CORPO_IMPOSTO);

    let primeira = c.banco.alterar_imposto(&pedido).await.expect("primeira");
    let ResultadoAcao::Executada(original) = primeira else {
        panic!("primeira deve executar");
    };
    let replay = c.banco.alterar_imposto(&pedido).await.expect("replay");
    let ResultadoAcao::Replay { status, corpo } = replay else {
        panic!("segunda deve ser replay");
    };
    assert_eq!(status, 200);
    let esperado: serde_json::Value = serde_json::from_str(&original.para_json()).unwrap();
    let devolvido: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    assert_eq!(devolvido, esperado);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_IMPOSTO, "chave-imposto-0006")
            .await
            .as_deref(),
        Some("completed")
    );
}

#[tokio::test]
async fn concorrencia_do_imposto_com_mesmo_expected_produz_um_200_e_um_409() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let a = alterar_imposto(
        &c.banco,
        "armia",
        c.staff,
        "chave-imposto-0007",
        CORPO_IMPOSTO,
    );
    let b = alterar_imposto(
        &c.banco,
        "armia",
        c.staff,
        "chave-imposto-0008",
        CORPO_IMPOSTO,
    );
    let (ra, rb) = tokio::join!(a, b);

    let mut erros = Vec::new();
    if let Err(erro) = &ra {
        erros.push(*erro);
    }
    if let Err(erro) = &rb {
        erros.push(*erro);
    }
    assert_eq!(erros, vec![ErroEconomia::EstadoDivergente]);
    assert!(matches!(
        (&ra, &rb),
        (Ok(ResultadoAcao::Executada(_)), Err(_)) | (Err(_), Ok(ResultadoAcao::Executada(_)))
    ));
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    let tax: i32 = sqlx::query_scalar("SELECT tax_rate_bps FROM game.city WHERE code = 'armia'")
        .fetch_one(&c.setup)
        .await
        .unwrap();
    assert_eq!(tax, 500);
}

#[tokio::test]
async fn falha_de_auditoria_desfaz_o_imposto() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query("REVOKE INSERT ON ops.audit_log FROM wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();
    let resultado = alterar_imposto(
        &c.banco,
        "armia",
        c.staff,
        "chave-imposto-0009",
        CORPO_IMPOSTO,
    )
    .await;
    sqlx::query("GRANT INSERT ON ops.audit_log TO wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();

    assert_eq!(resultado.unwrap_err(), ErroEconomia::BancoIndisponivel);
    let tax: i32 = sqlx::query_scalar("SELECT tax_rate_bps FROM game.city WHERE code = 'armia'")
        .fetch_one(&c.setup)
        .await
        .unwrap();
    assert_eq!(tax, 1000);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_IMPOSTO, "chave-imposto-0009").await,
        None
    );
}

#[tokio::test]
async fn atualiza_preco_e_audita_sem_criar_linha() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let antes = contar(&c.setup, "SELECT count(*) FROM game.item_price").await;

    let resposta = alterar_preco(&c.banco, 100, 7, c.staff, "chave-preco-0001", CORPO_PRECO)
        .await
        .expect("atualizar preco");
    let ResultadoAcao::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert_eq!(resposta.item_index, 100);
    assert_eq!(resposta.npc_id, 7);
    assert_eq!(resposta.buy_price, 1200);
    assert_eq!(resposta.sell_price, 800);
    assert!(!resposta.updated_at.is_empty());
    assert_eq!(resposta.audit_id, 1);

    let (buy, sell): (i64, i64) = sqlx::query_as(
        "SELECT buy_price, sell_price FROM game.item_price WHERE item_index = 100 AND npc_id = 7",
    )
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!((buy, sell), (1200, 800));
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.item_price").await,
        antes,
        "a rota não pode criar preço"
    );

    let (action, target, detail): (String, String, String) =
        sqlx::query_as("SELECT action, target, detail FROM ops.audit_log ORDER BY id")
            .fetch_one(&c.setup)
            .await
            .unwrap();
    assert_eq!(action, "admin.item.price");
    assert_eq!(target, "item:100:7");
    let detalhe: serde_json::Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(detalhe["before"]["buy_price"], 1000);
    assert_eq!(detalhe["after"]["buy_price"], 1200);
    assert_eq!(detalhe["before"]["sell_price"], 700);
    assert_eq!(detalhe["after"]["sell_price"], 800);
}

#[tokio::test]
async fn preco_negativo_nao_toca_o_banco() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    for (corpo, chave) in [
        (
            r#"{"buy_price":-1,"sell_price":700,"expected_buy_price":1000,"expected_sell_price":700}"#,
            "chave-preco-0002",
        ),
        (
            r#"{"buy_price":1000,"sell_price":-1,"expected_buy_price":1000,"expected_sell_price":700}"#,
            "chave-preco-0003",
        ),
    ] {
        let erro = alterar_preco(&c.banco, 100, 7, c.staff, chave, corpo)
            .await
            .unwrap_err();
        assert_eq!(erro, ErroEconomia::RegraViolacao);
        assert_eq!(estado_idempotencia(&c.setup, ROTA_PRECO, chave).await, None);
    }
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn par_de_preco_ausente_e_404_com_chave_falha() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = alterar_preco(&c.banco, 999, 7, c.staff, "chave-preco-0004", CORPO_PRECO)
        .await
        .unwrap_err();
    assert_eq!(erro, ErroEconomia::ItemNaoEncontrado);
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_PRECO, "chave-preco-0004")
            .await
            .as_deref(),
        Some("failed")
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn preco_esperado_divergente_e_409_sem_escrever() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = alterar_preco(
        &c.banco,
        100,
        7,
        c.staff,
        "chave-preco-0005",
        r#"{"buy_price":1200,"sell_price":800,"expected_buy_price":999,"expected_sell_price":700}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroEconomia::EstadoDivergente);
    let (buy, sell): (i64, i64) = sqlx::query_as(
        "SELECT buy_price, sell_price FROM game.item_price WHERE item_index = 100 AND npc_id = 7",
    )
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!((buy, sell), (1000, 700));
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_PRECO, "chave-preco-0005")
            .await
            .as_deref(),
        Some("failed")
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn replay_do_preco_nao_duplica_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let pedido = pedido_preco(100, 7, c.staff, "chave-preco-0006", CORPO_PRECO);

    let primeira = c.banco.alterar_preco(&pedido).await.expect("primeira");
    let ResultadoAcao::Executada(original) = primeira else {
        panic!("primeira deve executar");
    };
    let replay = c.banco.alterar_preco(&pedido).await.expect("replay");
    let ResultadoAcao::Replay { status, corpo } = replay else {
        panic!("segunda deve ser replay");
    };
    assert_eq!(status, 200);
    let esperado: serde_json::Value = serde_json::from_str(&original.para_json()).unwrap();
    let devolvido: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    assert_eq!(devolvido, esperado);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_PRECO, "chave-preco-0006")
            .await
            .as_deref(),
        Some("completed")
    );
}

#[tokio::test]
async fn concorrencia_do_preco_com_mesmo_expected_produz_um_200_e_um_409() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let a = alterar_preco(&c.banco, 100, 7, c.staff, "chave-preco-0007", CORPO_PRECO);
    let b = alterar_preco(
        &c.banco,
        100,
        7,
        c.staff,
        "chave-preco-0008",
        r#"{"buy_price":1300,"sell_price":900,"expected_buy_price":1000,"expected_sell_price":700}"#,
    );
    let (ra, rb) = tokio::join!(a, b);

    let mut erros = Vec::new();
    if let Err(erro) = &ra {
        erros.push(*erro);
    }
    if let Err(erro) = &rb {
        erros.push(*erro);
    }
    assert_eq!(erros, vec![ErroEconomia::EstadoDivergente]);
    assert!(matches!(
        (&ra, &rb),
        (Ok(ResultadoAcao::Executada(_)), Err(_)) | (Err(_), Ok(ResultadoAcao::Executada(_)))
    ));
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn falha_de_auditoria_desfaz_o_preco() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query("REVOKE INSERT ON ops.audit_log FROM wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();
    let resultado = alterar_preco(&c.banco, 100, 7, c.staff, "chave-preco-0009", CORPO_PRECO).await;
    sqlx::query("GRANT INSERT ON ops.audit_log TO wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();

    assert_eq!(resultado.unwrap_err(), ErroEconomia::BancoIndisponivel);
    let (buy, sell): (i64, i64) = sqlx::query_as(
        "SELECT buy_price, sell_price FROM game.item_price WHERE item_index = 100 AND npc_id = 7",
    )
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!((buy, sell), (1000, 700));
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn http_exige_admin_e_devolve_replay_do_imposto() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let req = format!(
        "PUT /cities/armia/tax HTTP/1.1\r\n\
         Authorization: Bearer admin-token\r\n\
         X-Trace-Id: trace-imposto-http\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-imposto-0010\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.staff,
        CORPO_IMPOSTO.len(),
        CORPO_IMPOSTO
    );
    let config = ConfigAuth::com_token("admin-token", Papel::Admin);
    let primeira = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(primeira.status, 200);
    let corpo: serde_json::Value = serde_json::from_str(&primeira.corpo).unwrap();
    assert_eq!(corpo["code"], "armia");
    assert_eq!(corpo["tax_rate_bps"], 500);

    let segunda = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(segunda.status, 200);
    assert_eq!(
        segunda
            .cabecalhos
            .iter()
            .find(|(nome, _)| nome == "Idempotency-Replayed"),
        Some(&("Idempotency-Replayed".to_string(), "true".to_string()))
    );

    let moderador = req
        .replace("chave-imposto-0010", "chave-imposto-0011")
        .replace("Bearer admin-token", "Bearer moderator-token");
    let negado = avaliar_com_banco(
        &moderador,
        &c.banco,
        &ConfigAuth::com_token("moderator-token", Papel::Moderator),
    )
    .await;
    assert_eq!(negado.status, 403);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn http_de_preco_reconhece_rota_e_audita() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let req = format!(
        "PUT /items/100/prices/7 HTTP/1.1\r\n\
         Authorization: Bearer admin-token\r\n\
         X-Trace-Id: trace-preco-http\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-preco-0010\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.staff,
        CORPO_PRECO.len(),
        CORPO_PRECO
    );
    let config = ConfigAuth::com_token("admin-token", Papel::Admin);
    let resposta = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(resposta.status, 200);
    let corpo: serde_json::Value = serde_json::from_str(&resposta.corpo).unwrap();
    assert_eq!(corpo["item_index"], 100);
    assert_eq!(corpo["npc_id"], 7);
    assert_eq!(corpo["buy_price"], 1200);
    assert_eq!(corpo["sell_price"], 800);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );

    let ausente = req
        .replace("/items/100/prices/7", "/items/999/prices/7")
        .replace("chave-preco-0010", "chave-preco-0011");
    let resposta = avaliar_com_banco(&ausente, &c.banco, &config).await;
    assert_eq!(resposta.status, 404);
}
