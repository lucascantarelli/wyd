#![cfg(feature = "pg")]

//! Integração da configuração de canal (ADM-06) contra PostgreSQL 17.
//!
//! Exige `WYD_ADMIN_TEST_URL` (superusuário, prepara fixtures) e
//! `WYD_DB_URL_ADMIN` (runtime `wyd_admin`). A série de migrations é aplicada
//! externamente pelo CI/ambiente local; o teste não pula por falta de DSN.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::sync::Mutex;
use wyd_admin::adaptadores::entrada::http::autenticacao::ConfigAuth;
use wyd_admin::adaptadores::entrada::http::despacho::avaliar_com_banco;
use wyd_admin::bootstrap::banco::{Banco, PedidoCanal, ResultadoAcao};
use wyd_admin::dominio::canal::configuracao::{CorpoCanal, ErroCanal};
use wyd_admin::dominio::papel::Papel;

static SERIAL: Mutex<()> = Mutex::const_new(());
const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ";
const CORPO: &str = r#"{"max_players":1500,"maintenance":true,"role":"verde","enabled":false}"#;
const ROTA: &str = "/channels/{group_id}/{channel}";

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
        "TRUNCATE game.session, game.server_channel, ops.audit_log,
                  ops.idempotency_record, game.account, portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(&setup)
    .await
    .expect("limpar fixtures");
    let staff: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('staff-canal@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar staff");
    // A série não semeia canal: topologia é dado de instalação. O fixture
    // reproduz a linha de status e um canal jogável.
    sqlx::query(
        "INSERT INTO game.server_channel
               (group_id, channel, host, status_url, max_players, maintenance, role)
         VALUES (1, 0, '127.0.0.1', 'http://127.0.0.1/serv00.htm', NULL, NULL, NULL),
                (1, 1, '127.0.0.1', '', 1000, false, 'normal')",
    )
    .execute(&setup)
    .await
    .expect("criar canais");

    let banco = Banco::conectar(&url_runtime())
        .await
        .expect("conectar como wyd_admin");
    Cenario {
        setup,
        banco,
        staff,
    }
}

fn pedido(group_id: i16, channel: i16, staff: i64, chave: &str, corpo: &str) -> PedidoCanal {
    PedidoCanal {
        group_id,
        channel,
        staff_person_id: staff,
        trace_id: "trace-canal".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoCanal::de_json(corpo).expect("corpo de canal"),
    }
}

async fn alterar(
    banco: &Banco,
    group_id: i16,
    channel: i16,
    staff: i64,
    chave: &str,
    corpo: &str,
) -> Result<ResultadoAcao<wyd_admin::dominio::canal::configuracao::RespostaCanal>, ErroCanal> {
    banco
        .alterar_canal(&pedido(group_id, channel, staff, chave, corpo))
        .await
}

async fn contar(pool: &PgPool, consulta: &'static str) -> i64 {
    sqlx::query_scalar(consulta)
        .fetch_one(pool)
        .await
        .expect("contar linhas")
}

async fn estado_idempotencia(pool: &PgPool, chave: &str) -> Option<String> {
    sqlx::query_scalar(
        "SELECT state FROM ops.idempotency_record
         WHERE caller = 'portal' AND method = 'PUT' AND route = $1 AND key = $2",
    )
    .bind(ROTA)
    .bind(chave)
    .fetch_optional(pool)
    .await
    .expect("estado da chave")
}

#[tokio::test]
async fn atualiza_canal_e_audita_sem_criar_linha() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let antes = contar(&c.setup, "SELECT count(*) FROM game.server_channel").await;

    let resposta = alterar(&c.banco, 1, 1, c.staff, "chave-canal-0001", CORPO)
        .await
        .expect("atualizar canal");
    let ResultadoAcao::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert_eq!(resposta.group_id, 1);
    assert_eq!(resposta.channel, 1);
    assert_eq!(resposta.host, "127.0.0.1");
    assert_eq!(resposta.status_url, "");
    assert_eq!(resposta.note, "");
    assert_eq!(resposta.max_players, 1500);
    assert!(resposta.maintenance);
    assert_eq!(resposta.role, "verde");
    assert!(!resposta.enabled);
    assert!(!resposta.updated_at.is_empty());
    assert_eq!(resposta.audit_id, 1);

    let (max_players, maintenance, role, enabled): (i32, bool, String, bool) = sqlx::query_as(
        "SELECT max_players, maintenance, role, enabled
           FROM game.server_channel WHERE group_id = 1 AND channel = 1",
    )
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!(max_players, 1500);
    assert!(maintenance);
    assert_eq!(role, "verde");
    assert!(!enabled);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.server_channel").await,
        antes,
        "a rota não pode criar canal"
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
    assert_eq!(action, "admin.channel.update");
    assert_eq!(target, "channel:1:1");
    let detalhe: serde_json::Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(detalhe["before"]["max_players"], 1000);
    assert_eq!(detalhe["after"]["max_players"], 1500);
    assert_eq!(detalhe["before"]["role"], "normal");
    assert_eq!(detalhe["after"]["role"], "verde");
    assert_eq!(detalhe["after"]["enabled"], false);
}

#[tokio::test]
async fn canal_zero_e_422_antes_de_abrir_transacao() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = alterar(&c.banco, 1, 0, c.staff, "chave-canal-0002", CORPO)
        .await
        .unwrap_err();
    assert_eq!(erro, ErroCanal::RegraViolacao);
    assert_eq!(
        estado_idempotencia(&c.setup, "chave-canal-0002").await,
        None
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        contar(
            &c.setup,
            "SELECT count(*) FROM game.server_channel WHERE group_id = 1 AND channel = 0"
        )
        .await,
        1
    );
}

#[tokio::test]
async fn grupo_e_canal_fora_da_faixa_sao_422() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    for (group_id, channel, chave) in [
        (1, 11, "chave-canal-0003"),
        (10, 1, "chave-canal-0004"),
        (-1, 1, "chave-canal-0005"),
    ] {
        let erro = alterar(&c.banco, group_id, channel, c.staff, chave, CORPO)
            .await
            .unwrap_err();
        assert_eq!(erro, ErroCanal::RegraViolacao);
        assert_eq!(estado_idempotencia(&c.setup, chave).await, None);
    }
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.server_channel").await,
        2
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn canal_ausente_e_404_com_chave_falha() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = alterar(&c.banco, 1, 2, c.staff, "chave-canal-0006", CORPO)
        .await
        .unwrap_err();
    assert_eq!(erro, ErroCanal::CanalNaoEncontrado);
    assert_eq!(
        estado_idempotencia(&c.setup, "chave-canal-0006")
            .await
            .as_deref(),
        Some("failed")
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.server_channel").await,
        2
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn capacidade_negativa_e_papel_invalido_nao_tocam_o_banco() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    for (corpo, chave) in [
        (
            r#"{"max_players":-1,"maintenance":false,"role":"normal","enabled":true}"#,
            "chave-canal-0007",
        ),
        (
            r#"{"max_players":1000,"maintenance":false,"role":"staff","enabled":true}"#,
            "chave-canal-0008",
        ),
        (
            r#"{"max_players":2147483648,"maintenance":false,"role":"normal","enabled":true}"#,
            "chave-canal-0009",
        ),
    ] {
        let erro = alterar(&c.banco, 1, 1, c.staff, chave, corpo)
            .await
            .unwrap_err();
        assert_eq!(erro, ErroCanal::RegraViolacao);
        assert_eq!(estado_idempotencia(&c.setup, chave).await, None);
    }
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn replay_da_mesma_chave_nao_duplica_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let pedido = pedido(1, 1, c.staff, "chave-canal-0010", CORPO);

    let primeira = c.banco.alterar_canal(&pedido).await.expect("primeira");
    let ResultadoAcao::Executada(original) = primeira else {
        panic!("primeira deve executar");
    };
    let replay = c.banco.alterar_canal(&pedido).await.expect("replay");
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
        estado_idempotencia(&c.setup, "chave-canal-0010")
            .await
            .as_deref(),
        Some("completed")
    );
}

#[tokio::test]
async fn mesma_chave_com_corpo_diferente_e_409_sem_reescrever() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    alterar(&c.banco, 1, 1, c.staff, "chave-canal-0011", CORPO)
        .await
        .expect("primeira");

    let erro = alterar(
        &c.banco,
        1,
        1,
        c.staff,
        "chave-canal-0011",
        r#"{"max_players":1600,"maintenance":false,"role":"normal","enabled":true}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCanal::IdempotenciaReusada);
    let max_players: i32 = sqlx::query_scalar(
        "SELECT max_players FROM game.server_channel WHERE group_id = 1 AND channel = 1",
    )
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!(max_players, 1500);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn falha_de_auditoria_desfaz_o_update() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query("REVOKE INSERT ON ops.audit_log FROM wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();
    let resultado = alterar(&c.banco, 1, 1, c.staff, "chave-canal-0012", CORPO).await;
    sqlx::query("GRANT INSERT ON ops.audit_log TO wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();

    assert_eq!(resultado.unwrap_err(), ErroCanal::BancoIndisponivel);
    let (max_players, role): (i32, String) = sqlx::query_as(
        "SELECT max_players, role FROM game.server_channel WHERE group_id = 1 AND channel = 1",
    )
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!(max_players, 1000);
    assert_eq!(role, "normal");
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, "chave-canal-0012").await,
        None
    );
}

#[tokio::test]
async fn http_exige_admin_e_devolve_replay() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let req = format!(
        "PUT /channels/1/1 HTTP/1.1\r\n\
         Authorization: Bearer admin-token\r\n\
         X-Trace-Id: trace-canal-http\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-canal-0013\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.staff,
        CORPO.len(),
        CORPO
    );
    let config = ConfigAuth::com_token("admin-token", Papel::Admin);
    let primeira = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(primeira.status, 200);
    let corpo: serde_json::Value = serde_json::from_str(&primeira.corpo).unwrap();
    assert_eq!(corpo["group_id"], 1);
    assert_eq!(corpo["channel"], 1);
    assert_eq!(corpo["max_players"], 1500);

    let segunda = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(segunda.status, 200);
    assert_eq!(
        segunda
            .cabecalhos
            .iter()
            .find(|(nome, _)| nome == "Idempotency-Replayed"),
        Some(&("Idempotency-Replayed".to_string(), "true".to_string()))
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );

    let moderador = req
        .replace("chave-canal-0013", "chave-canal-0014")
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

    let sem_staff = req
        .replace("chave-canal-0013", "chave-canal-0015")
        .replace(&format!("X-Staff-Person-Id: {}\r\n", c.staff), "");
    let invalido = avaliar_com_banco(&sem_staff, &c.banco, &config).await;
    assert_eq!(invalido.status, 400);
}

#[tokio::test]
async fn http_canal_zero_e_422_sem_idempotencia() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let req = format!(
        "PUT /channels/1/0 HTTP/1.1\r\n\
         Authorization: Bearer admin-token\r\n\
         X-Trace-Id: trace-canal-zero\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-canal-0016\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.staff,
        CORPO.len(),
        CORPO
    );
    let config = ConfigAuth::com_token("admin-token", Papel::Admin);
    let resposta = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(resposta.status, 422);
    assert_eq!(
        estado_idempotencia(&c.setup, "chave-canal-0016").await,
        None
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}
