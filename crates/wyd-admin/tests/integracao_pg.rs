//! Integração do `wyd-admin` contra PostgreSQL 17 com a série real.
//!
//! O alvo exige a feature `pg` e dois DSNs:
//! - `WYD_ADMIN_TEST_URL`: superusuário para preparar o cenário;
//! - `WYD_DB_URL_ADMIN`: runtime no papel `wyd_admin`.
//!
//! A série de migrations é aplicada pelo `apply-series.sh` do CI (ou à mão no
//! ambiente local). O teste não usa o runner do `wyd-db`, que exige
//! `wyd_migrator`; aqui o setup precisa de superusuário para truncar fixtures.

#![cfg(feature = "pg")]

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres, Transaction};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tokio::sync::{oneshot, Mutex};
use wyd_admin::acoes::carteira::{CorpoAjuste, ErroCarteira};
use wyd_admin::acoes::moderacao::{CorpoModeracao, ErroModeracao, RepositorioModeracao};
use wyd_admin::auth::{ConfigAuth, Papel};
use wyd_admin::banco::{
    Banco, ErroBanco, EstadoAcao, PedidoAjuste, PedidoModeracao, ResultadoAjuste,
    ResultadoModeracao,
};
use wyd_admin::http::avaliar_com_banco;
use wyd_admin::idempotencia::hash_canonico;

static SERIAL: Mutex<()> = Mutex::const_new(());
const ROTA: &str = "/accounts/{id}/moderation";
const ROTA_CARTEIRA: &str = "/accounts/{id}/wallet-adjustments";
const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA$Zml4dHVyZQ";
const CORPO_BLOQUEIA: &str = r#"{"blocked":true,"reason":"multibox","expected_blocked":false}"#;
const CORPO_DESBLOQUEIA: &str = r#"{"blocked":false,"expected_blocked":true}"#;
const CORPO_AJUSTE: &str = r#"{"delta":-1500,"reason":"estorno manual","expected_coin":4000}"#;
struct Cenario {
    setup: PgPool,
    banco: Banco,
    conta: i64,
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
        "TRUNCATE game.account_ledger, game.account_wallet, game.account_moderation,
                  ops.audit_log, ops.idempotency_record, game.account, portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(&setup)
    .await
    .expect("limpar fixtures");
    let staff: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('staff@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar staff");
    let conta: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, 'conta-teste', $2) RETURNING id",
    )
    .bind(staff)
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar conta");
    sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 4000)")
        .bind(conta)
        .execute(&setup)
        .await
        .expect("criar carteira");
    let banco = Banco::conectar(&url_runtime())
        .await
        .expect("conectar como wyd_admin");
    Cenario {
        setup,
        banco,
        conta,
        staff,
    }
}

fn pedido(conta: i64, staff: i64, chave: &str, corpo: &str) -> PedidoModeracao {
    PedidoModeracao {
        conta_id: conta,
        staff_person_id: staff,
        trace_id: "trace-pg".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoModeracao::de_json(corpo).expect("corpo do teste"),
    }
}

async fn executar(
    banco: &Banco,
    conta: i64,
    staff: i64,
    chave: &str,
    corpo: &str,
) -> Result<ResultadoModeracao, ErroModeracao> {
    banco.moderar(&pedido(conta, staff, chave, corpo)).await
}

fn pedido_ajuste(conta: i64, staff: i64, chave: &str, corpo: &str) -> PedidoAjuste {
    PedidoAjuste {
        conta_id: conta,
        staff_person_id: staff,
        trace_id: "trace-carteira".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoAjuste::de_json(corpo).expect("corpo do teste"),
    }
}

async fn ajustar(
    banco: &Banco,
    conta: i64,
    staff: i64,
    chave: &str,
    corpo: &str,
) -> Result<ResultadoAjuste, ErroCarteira> {
    banco
        .ajustar_carteira(&pedido_ajuste(conta, staff, chave, corpo))
        .await
}

async fn contar(pool: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql)
        .fetch_one(pool)
        .await
        .expect("contar")
}

async fn estado_idempotencia_carteira(pool: &PgPool, chave: &str) -> String {
    sqlx::query_scalar(
        "SELECT state FROM ops.idempotency_record
         WHERE caller = 'portal' AND method = 'POST' AND route = $1 AND key = $2",
    )
    .bind(ROTA_CARTEIRA)
    .bind(chave)
    .fetch_one(pool)
    .await
    .expect("estado da chave da carteira")
}

async fn estado_idempotencia(pool: &PgPool, chave: &str) -> String {
    sqlx::query_scalar(
        "SELECT state FROM ops.idempotency_record
         WHERE caller = 'portal' AND method = 'POST' AND route = $1 AND key = $2",
    )
    .bind(ROTA)
    .bind(chave)
    .fetch_one(pool)
    .await
    .expect("estado da chave")
}

#[tokio::test]
async fn bloqueia_desbloqueia_e_audita_na_mesma_transacao() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let resposta = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000001",
        CORPO_BLOQUEIA,
    )
    .await
    .expect("bloquear");
    let ResultadoModeracao::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert!(resposta.blocked);
    assert!(resposta.blocked_at.is_some());
    assert_eq!(resposta.audit_id, 1);

    let (blocked, reason, autor): (bool, String, Option<i64>) = sqlx::query_as(
        "SELECT blocked, reason, blocked_by FROM game.account_moderation WHERE account_id = $1",
    )
    .bind(c.conta)
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert!(blocked);
    assert_eq!(reason, "multibox");
    assert_eq!(autor, Some(c.staff));
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    let (audit_id, action, target): (i64, String, String) =
        sqlx::query_as("SELECT id, action, target FROM ops.audit_log ORDER BY id LIMIT 1")
            .fetch_one(&c.setup)
            .await
            .unwrap();
    assert_eq!(audit_id, resposta.audit_id as i64);
    assert_eq!(action, "admin.account.moderate");
    assert_eq!(target, format!("account:{}", c.conta));

    let resposta = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000002",
        CORPO_DESBLOQUEIA,
    )
    .await
    .expect("desbloquear");
    let ResultadoModeracao::Executada(resposta) = resposta else {
        panic!("desbloqueio deve executar");
    };
    assert!(!resposta.blocked);
    assert_eq!(resposta.blocked_at, None);

    let (blocked, blocked_at, autor, reason): (bool, Option<String>, Option<i64>, String) =
        sqlx::query_as(
            "SELECT blocked,
                    to_char(blocked_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                    blocked_by, reason
               FROM game.account_moderation WHERE account_id = $1",
        )
        .bind(c.conta)
        .fetch_one(&c.setup)
        .await
        .unwrap();
    assert!(!blocked);
    assert_eq!(blocked_at, None);
    assert_eq!(autor, Some(c.staff));
    assert_eq!(reason, "multibox");
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        2
    );
}

#[tokio::test]
async fn estado_divergente_nao_grava_moderacao_nem_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let erro = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000003",
        r#"{"blocked":true,"reason":"x","expected_blocked":true}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroModeracao::EstadoDivergente);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_moderation").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, "chave-pg-00000003").await,
        "failed"
    );
}

#[tokio::test]
async fn conta_inexistente_e_404_pela_fk() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let erro = executar(
        &c.banco,
        999_999,
        c.staff,
        "chave-pg-00000004",
        CORPO_BLOQUEIA,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroModeracao::ContaNaoEncontrada);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_moderation").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, "chave-pg-00000004").await,
        "failed"
    );
}

#[tokio::test]
async fn conta_inexistente_com_expected_true_tambem_e_404() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let erro = executar(
        &c.banco,
        999_999,
        c.staff,
        "chave-pg-00000005",
        r#"{"blocked":true,"reason":"x","expected_blocked":true}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroModeracao::ContaNaoEncontrada);
}

#[tokio::test]
async fn replay_apos_nova_conexao_devolve_o_corpo_sem_reexecutar() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let primeira = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000006",
        CORPO_BLOQUEIA,
    )
    .await
    .expect("primeira");
    let ResultadoModeracao::Executada(original) = primeira else {
        panic!("primeira deve executar");
    };

    let banco_novo = Banco::conectar(&url_runtime())
        .await
        .expect("nova conexão simula reinício");
    let replay = executar(
        &banco_novo,
        c.conta,
        c.staff,
        "chave-pg-00000006",
        CORPO_BLOQUEIA,
    )
    .await
    .expect("replay");
    let ResultadoModeracao::Replay { status, corpo } = replay else {
        panic!("segunda conexão deve devolver replay");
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
        estado_idempotencia(&c.setup, "chave-pg-00000006").await,
        "completed"
    );
    let consultada = c
        .banco
        .consultar_acao("chave-pg-00000006")
        .await
        .unwrap()
        .expect("ação gravada");
    match consultada {
        EstadoAcao::Concluida { status, corpo } => {
            assert_eq!(status, 200);
            let consultado: serde_json::Value = serde_json::from_str(&corpo).unwrap();
            assert_eq!(consultado, esperado);
        }
        EstadoAcao::Falha => panic!("ação concluída, não falha"),
    }
}

#[tokio::test]
async fn mesma_chave_com_corpo_diferente_e_409_sem_reexecutar() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000007",
        CORPO_BLOQUEIA,
    )
    .await
    .unwrap();
    let erro = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000007",
        r#"{"blocked":true,"reason":"outro","expected_blocked":false}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroModeracao::IdempotenciaReusada);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn concorrencia_na_mesma_chave_recebe_409() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let chave = "chave-pg-00000008";
    let hash = hash_canonico(CORPO_BLOQUEIA);
    let setup = c.setup.clone();
    let (pronto_tx, pronto_rx) = oneshot::channel();
    let (liberar_tx, liberar_rx) = oneshot::channel();
    let detentor = tokio::spawn(async move {
        let mut tx: Transaction<'_, Postgres> = setup.begin().await.unwrap();
        sqlx::query(
            "INSERT INTO ops.idempotency_record
                   (caller, method, route, key, body_sha256, state)
             VALUES ('portal', 'POST', $1, $2, $3, 'in_progress')",
        )
        .bind(ROTA)
        .bind(chave)
        .bind(hash)
        .execute(&mut *tx)
        .await
        .unwrap();
        pronto_tx.send(()).unwrap();
        let _ = liberar_rx.await;
        tx.rollback().await.unwrap();
    });
    pronto_rx.await.unwrap();

    let inicio = Instant::now();
    let erro = executar(&c.banco, c.conta, c.staff, chave, CORPO_BLOQUEIA)
        .await
        .unwrap_err();
    assert_eq!(erro, ErroModeracao::IdempotenciaEmExecucao);
    assert!(inicio.elapsed() < Duration::from_secs(4));
    let _ = liberar_tx.send(());
    detentor.await.unwrap();

    let resposta = executar(&c.banco, c.conta, c.staff, chave, CORPO_BLOQUEIA)
        .await
        .expect("após liberar, a mesma chave executa");
    assert!(matches!(resposta, ResultadoModeracao::Executada(_)));
}

#[tokio::test]
async fn falha_de_auditoria_desfaz_a_moderacao() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query("REVOKE INSERT ON ops.audit_log FROM wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();
    let resultado = executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000009",
        CORPO_BLOQUEIA,
    )
    .await;
    sqlx::query("GRANT INSERT ON ops.audit_log TO wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();
    assert_eq!(resultado.unwrap_err(), ErroModeracao::BancoIndisponivel);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_moderation").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        contar(
            &c.setup,
            "SELECT count(*) FROM ops.idempotency_record WHERE key = 'chave-pg-00000009'"
        )
        .await,
        0
    );
}

#[tokio::test]
async fn privilegio_negado_e_papel_sao_conferidos() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    assert!(c.banco.pronto().await);

    let erro = sqlx::query("DELETE FROM game.account_moderation")
        .execute(c.banco.pool())
        .await
        .unwrap_err();
    let db = erro.as_database_error().expect("erro do banco");
    assert_eq!(db.code().as_deref(), Some("42501"));

    let erro = Banco::conectar(&url_setup()).await.unwrap_err();
    assert!(matches!(erro, ErroBanco::PapelInesperado(papel) if papel == "postgres"));
}

#[tokio::test]
async fn paridade_entre_memoria_e_sql() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let corpo = CorpoModeracao::de_json(CORPO_BLOQUEIA).unwrap();
    let mut memoria = RepositorioModeracao::novo();
    memoria.abrir_conta(1);

    let mem = memoria
        .moderar(1, c.staff, &corpo, "trace-memoria", "2026-12-01T00:00:00Z")
        .unwrap();
    let sql = match executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000010",
        CORPO_BLOQUEIA,
    )
    .await
    .unwrap()
    {
        ResultadoModeracao::Executada(resposta) => resposta,
        ResultadoModeracao::Replay { .. } => panic!("primeira chamada não é replay"),
    };
    assert_eq!(mem.blocked, sql.blocked);
    assert_eq!(mem.blocked_at.is_some(), sql.blocked_at.is_some());
    assert_eq!(mem.audit_id, sql.audit_id);

    let corpo_desbloqueia = CorpoModeracao::de_json(CORPO_DESBLOQUEIA).unwrap();
    let mem = memoria
        .moderar(
            1,
            c.staff,
            &corpo_desbloqueia,
            "trace-memoria",
            "2026-12-01T00:00:00Z",
        )
        .unwrap();
    let sql = match executar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-pg-00000011",
        CORPO_DESBLOQUEIA,
    )
    .await
    .unwrap()
    {
        ResultadoModeracao::Executada(resposta) => resposta,
        ResultadoModeracao::Replay { .. } => panic!("desbloqueio executa"),
    };
    assert_eq!(mem.blocked, sql.blocked);
    assert_eq!(mem.blocked_at, sql.blocked_at);
    assert_eq!(mem.audit_id, sql.audit_id);
}

#[tokio::test]
async fn retry_de_falha_reusa_a_linha_e_executa() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let chave = "chave-pg-00000012";
    let hash = hash_canonico(CORPO_BLOQUEIA);
    sqlx::query(
        "INSERT INTO ops.idempotency_record
               (caller, method, route, key, body_sha256, state, closed_at)
         VALUES ('portal', 'POST', $1, $2, $3, 'failed', now())",
    )
    .bind(ROTA)
    .bind(chave)
    .bind(hash)
    .execute(&c.setup)
    .await
    .unwrap();
    let resposta = executar(&c.banco, c.conta, c.staff, chave, CORPO_BLOQUEIA)
        .await
        .expect("retry de failed");
    assert!(matches!(resposta, ResultadoModeracao::Executada(_)));
    assert_eq!(estado_idempotencia(&c.setup, chave).await, "completed");
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn http_devolve_replay_com_cabecalho() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let req = format!(
        "POST /accounts/{}/moderation HTTP/1.1\r\n\
         Authorization: Bearer staff-token\r\n\
         X-Trace-Id: trace-http\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-pg-00000013\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.conta,
        c.staff,
        CORPO_BLOQUEIA.len(),
        CORPO_BLOQUEIA
    );
    let config = ConfigAuth::com_token("staff-token", Papel::Moderator);
    let primeira = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(primeira.status, 200);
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
}

struct Processo(Child);

impl Drop for Processo {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn porta_livre() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

fn subir(endereco: &str) -> Processo {
    let filho = Command::new(env!("CARGO_BIN_EXE_wyd-admin"))
        .env("WYD_GATEWAY_BIND", endereco)
        .env("WYD_DB_URL_ADMIN", url_runtime())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("subir o binário");
    let processo = Processo(filho);
    let limite = Instant::now() + Duration::from_secs(10);
    while Instant::now() < limite {
        if std::net::TcpStream::connect(endereco).is_ok() {
            return processo;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("processo não abriu {endereco}");
}

fn requisitar(endereco: &str, requisicao: &str) -> String {
    use std::io::{Read, Write};
    let mut conexao = std::net::TcpStream::connect(endereco).expect("conectar");
    conexao
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    conexao.write_all(requisicao.as_bytes()).unwrap();
    let mut resposta = String::new();
    conexao.read_to_string(&mut resposta).unwrap();
    resposta
}

fn corpo_http(resposta: &str) -> serde_json::Value {
    let corpo = resposta.split("\r\n\r\n").nth(1).expect("corpo HTTP");
    serde_json::from_str(corpo).expect("JSON da resposta")
}

#[tokio::test]
async fn reinicio_do_processo_devolve_o_replay_gravado() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let endereco = format!("127.0.0.1:{}", porta_livre());
    let req = format!(
        "POST /accounts/{}/moderation HTTP/1.1\r\n\
         Authorization: Bearer moderator-token\r\n\
         X-Trace-Id: trace-processo\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-pg-00000014\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.conta,
        c.staff,
        CORPO_BLOQUEIA.len(),
        CORPO_BLOQUEIA
    );

    let primeiro = subir(&endereco);
    let resposta = requisitar(&endereco, &req);
    assert!(resposta.starts_with("HTTP/1.1 200"));
    let original = corpo_http(&resposta);
    drop(primeiro);

    let segundo = subir(&endereco);
    let resposta = requisitar(&endereco, &req);
    assert!(resposta.starts_with("HTTP/1.1 200"));
    assert!(resposta.contains("Idempotency-Replayed: true"));
    assert_eq!(corpo_http(&resposta), original);
    drop(segundo);

    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn carteira_grava_saldo_ledger_e_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    aplica_primeiro_ajuste(&c).await;
    confere_saldo_ledger_e_auditoria(&c).await;
    aplica_segundo_ajuste(&c).await;
}

/// Primeiro ajuste (-1500): resposta com saldo, lançamento e auditoria próprios.
async fn aplica_primeiro_ajuste(c: &Cenario) {
    let resposta = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0001",
        CORPO_AJUSTE,
    )
    .await
    .expect("ajustar");
    let ResultadoAjuste::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert_eq!(resposta.account_id, c.conta);
    assert_eq!(resposta.coin, 2500);
    assert_eq!(resposta.ledger_id, 1);
    assert_eq!(resposta.audit_id, 1);
}

/// Prova de persistência: carteira, ledger e `ops.audit_log` batem com a resposta.
async fn confere_saldo_ledger_e_auditoria(c: &Cenario) {
    let saldo: i64 =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(c.conta)
            .fetch_one(&c.setup)
            .await
            .unwrap();
    assert_eq!(saldo, 2500);

    let (delta, balance_after, reason): (i64, i64, String) = sqlx::query_as(
        "SELECT delta, balance_after, reason
           FROM game.account_ledger WHERE account_id = $1 ORDER BY id",
    )
    .bind(c.conta)
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!(delta, -1500);
    assert_eq!(balance_after, 2500);
    assert_eq!(reason, "estorno manual");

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
    assert_eq!(action, "admin.wallet.adjust");
    assert_eq!(target, format!("account:{}", c.conta));
    let detalhe: serde_json::Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(detalhe["before"]["coin"], 4000);
    assert_eq!(detalhe["after"]["coin"], 2500);
    assert_eq!(detalhe["delta"], -1500);
    assert_eq!(detalhe["ledger_id"], 1);
    assert!(
        !detail.contains("estorno manual"),
        "motivo não entra na auditoria"
    );
}

/// Segundo ajuste (+500) com chave nova e as contagens finais.
async fn aplica_segundo_ajuste(c: &Cenario) {
    let resposta = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0002",
        r#"{"delta":500,"reason":"bonus","expected_coin":2500}"#,
    )
    .await
    .expect("segundo ajuste");
    let ResultadoAjuste::Executada(resposta) = resposta else {
        panic!("segunda chave deve executar");
    };
    assert_eq!(resposta.coin, 3000);
    assert_eq!(resposta.ledger_id, 2);
    assert_eq!(resposta.audit_id, 2);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        2
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        2
    );
    assert_eq!(
        estado_idempotencia_carteira(&c.setup, "chave-carteira-0002").await,
        "completed"
    );
}

#[tokio::test]
async fn expected_divergente_nao_grava_carteira_ledger_nem_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0003",
        r#"{"delta":-100,"reason":"estorno","expected_coin":3999}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::EstadoDivergente);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(c.conta)
            .fetch_one(&c.setup)
            .await
            .unwrap(),
        4000
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia_carteira(&c.setup, "chave-carteira-0003").await,
        "failed"
    );
}

#[tokio::test]
async fn saldo_fora_da_faixa_e_422_sem_escrita() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0004",
        r#"{"delta":-4001,"reason":"estorno","expected_coin":4000}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::RegraViolacao);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );

    sqlx::query("UPDATE game.account_wallet SET coin = 2147483647 WHERE account_id = $1")
        .bind(c.conta)
        .execute(&c.setup)
        .await
        .unwrap();
    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0005",
        r#"{"delta":1,"reason":"bonus","expected_coin":2147483647}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::RegraViolacao);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn carteira_ausente_e_404() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query("DELETE FROM game.account_wallet WHERE account_id = $1")
        .bind(c.conta)
        .execute(&c.setup)
        .await
        .unwrap();

    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0006",
        CORPO_AJUSTE,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::CarteiraNaoEncontrada);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia_carteira(&c.setup, "chave-carteira-0006").await,
        "failed"
    );
}

#[tokio::test]
async fn corpo_invalido_nao_abre_transacao() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let erro = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0007",
        r#"{"delta":0,"reason":"x","expected_coin":4000}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::RegraViolacao);
    assert_eq!(
        contar(
            &c.setup,
            "SELECT count(*) FROM ops.idempotency_record WHERE route = '/accounts/{id}/wallet-adjustments'"
        )
        .await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
}

#[tokio::test]
async fn replay_de_carteira_nao_duplica_ledger_nem_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let primeira = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0008",
        CORPO_AJUSTE,
    )
    .await
    .expect("primeira");
    let ResultadoAjuste::Executada(original) = primeira else {
        panic!("primeira deve executar");
    };

    let banco_novo = Banco::conectar(&url_runtime())
        .await
        .expect("nova conexão simula reinício");
    let replay = ajustar(
        &banco_novo,
        c.conta,
        c.staff,
        "chave-carteira-0008",
        CORPO_AJUSTE,
    )
    .await
    .expect("replay");
    let ResultadoAjuste::Replay { status, corpo } = replay else {
        panic!("segunda conexão deve devolver replay");
    };
    assert_eq!(status, 200);
    let esperado: serde_json::Value = serde_json::from_str(&original.para_json()).unwrap();
    let devolvido: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    assert_eq!(devolvido, esperado);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    assert_eq!(
        estado_idempotencia_carteira(&c.setup, "chave-carteira-0008").await,
        "completed"
    );
}

#[tokio::test]
async fn rollback_de_auditoria_desfaz_saldo_e_ledger() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query("REVOKE INSERT ON ops.audit_log FROM wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();
    let resultado = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0009",
        CORPO_AJUSTE,
    )
    .await;
    sqlx::query("GRANT INSERT ON ops.audit_log TO wyd_admin")
        .execute(&c.setup)
        .await
        .unwrap();

    assert_eq!(resultado.unwrap_err(), ErroCarteira::BancoIndisponivel);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(c.conta)
            .fetch_one(&c.setup)
            .await
            .unwrap(),
        4000
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        contar(
            &c.setup,
            "SELECT count(*) FROM ops.idempotency_record WHERE route = '/accounts/{id}/wallet-adjustments'"
        )
        .await,
        0
    );
}

#[tokio::test]
async fn concorrencia_com_mesmo_expected_produz_um_200_e_um_409() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    let a = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0010",
        r#"{"delta":-100,"reason":"ajuste a","expected_coin":4000}"#,
    );
    let b = ajustar(
        &c.banco,
        c.conta,
        c.staff,
        "chave-carteira-0011",
        r#"{"delta":-200,"reason":"ajuste b","expected_coin":4000}"#,
    );
    let (ra, rb) = tokio::join!(a, b);

    let mut erros = Vec::new();
    if let Err(erro) = &ra {
        erros.push(*erro);
    }
    if let Err(erro) = &rb {
        erros.push(*erro);
    }
    assert_eq!(erros, vec![ErroCarteira::EstadoDivergente]);
    assert!(matches!(
        (&ra, &rb),
        (Ok(ResultadoAjuste::Executada(_)), Err(_)) | (Err(_), Ok(ResultadoAjuste::Executada(_)))
    ));

    let saldo: i64 =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(c.conta)
            .fetch_one(&c.setup)
            .await
            .unwrap();
    assert!(saldo == 3900 || saldo == 3800);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn http_exige_admin_e_devolve_replay_da_carteira() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let req = format!(
        "POST /accounts/{}/wallet-adjustments HTTP/1.1\r\n\
         Authorization: Bearer admin-token\r\n\
         X-Trace-Id: trace-carteira-http\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-carteira-0012\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.conta,
        c.staff,
        CORPO_AJUSTE.len(),
        CORPO_AJUSTE
    );
    let config = ConfigAuth::com_token("admin-token", Papel::Admin);
    let primeira = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(primeira.status, 200);
    let segundo = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(segundo.status, 200);
    assert_eq!(
        segundo
            .cabecalhos
            .iter()
            .find(|(nome, _)| nome == "Idempotency-Replayed"),
        Some(&("Idempotency-Replayed".to_string(), "true".to_string()))
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );

    let req_moderador = req
        .replace("chave-carteira-0012", "chave-carteira-0013")
        .replace("Bearer admin-token", "Bearer moderator-token");
    let config_moderador = ConfigAuth::com_token("moderator-token", Papel::Moderator);
    let negado = avaliar_com_banco(&req_moderador, &c.banco, &config_moderador).await;
    assert_eq!(negado.status, 403);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
}

#[tokio::test]
async fn http_corpo_invalido_e_400_sem_idempotencia() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let corpo = r#"{"delta":10,"reason":"x"}"#;
    let req = format!(
        "POST /accounts/{}/wallet-adjustments HTTP/1.1\r\n\
         Authorization: Bearer admin-token\r\n\
         X-Trace-Id: trace-carteira-invalida\r\n\
         X-Staff-Person-Id: {}\r\n\
         Idempotency-Key: chave-carteira-0014\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.conta,
        c.staff,
        corpo.len(),
        corpo
    );
    let config = ConfigAuth::com_token("admin-token", Papel::Admin);
    let resposta = avaliar_com_banco(&req, &c.banco, &config).await;
    assert_eq!(resposta.status, 400);
    assert_eq!(
        contar(
            &c.setup,
            "SELECT count(*) FROM ops.idempotency_record WHERE route = '/accounts/{id}/wallet-adjustments'"
        )
        .await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
}
