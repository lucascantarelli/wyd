#![cfg(feature = "pg")]

//! Prova transversal da auditoria (ADM-09) contra PostgreSQL 17.
//!
//! Cada ação chamada aqui devolve `audit_id` e precisa ter exatamente uma linha
//! correspondente em `ops.audit_log`, com ação e alvo fechados. O replay devolve
//! o mesmo `audit_id` sem gravar outra linha; erro de contrato não grava nada.
//! As demais ações (kick, broadcast, custódia) têm a mesma prova nos alvos
//! `kick_broadcast` e `custodia`.
//!
//! Exige `WYD_ADMIN_TEST_URL` (superusuário, prepara fixtures) e
//! `WYD_DB_URL_ADMIN` (runtime `wyd_admin`). A série é aplicada externamente;
//! o teste não pula por falta de DSN.

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres, Transaction};
use tokio::sync::{oneshot, Mutex};
use wyd_admin::bootstrap::banco::{
    Banco, PedidoAjuste, PedidoCanal, PedidoImposto, PedidoModeracao, PedidoPreco, ResultadoAcao,
    ResultadoAjuste, ResultadoModeracao,
};
use wyd_admin::dominio::canal::configuracao::CorpoCanal;
use wyd_admin::dominio::carteira::ajuste::CorpoAjuste;
use wyd_admin::dominio::carteira::ErroCarteira;
use wyd_admin::dominio::economia::imposto::CorpoImposto;
use wyd_admin::dominio::economia::preco::CorpoPreco;
use wyd_admin::dominio::idempotencia::resumo::hash_canonico;
use wyd_admin::dominio::moderacao::acao::CorpoModeracao;
use wyd_admin::dominio::moderacao::ErroModeracao;

static SERIAL: Mutex<()> = Mutex::const_new(());
const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ";
const CORPO_MODERACAO: &str = r#"{"blocked":true,"reason":"multibox","expected_blocked":false}"#;
const CORPO_CARTEIRA: &str = r#"{"delta":-1500,"reason":"estorno manual","expected_coin":4000}"#;
const CORPO_CANAL: &str =
    r#"{"max_players":1500,"maintenance":true,"role":"verde","enabled":false}"#;
const CORPO_IMPOSTO: &str = r#"{"tax_rate_bps":500,"expected_tax_rate_bps":1000}"#;
const CORPO_PRECO: &str =
    r#"{"buy_price":1200,"sell_price":800,"expected_buy_price":1000,"expected_sell_price":700}"#;
const ROTA_CARTEIRA: &str = "/accounts/{id}/wallet-adjustments";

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
                  game.session, game.server_channel, game.city, game.item_price,
                  ops.audit_log, ops.idempotency_record, game.account, portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(&setup)
    .await
    .expect("limpar fixtures");
    let staff: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('staff-auditoria@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar staff");
    let conta: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, 'conta-auditoria', $2) RETURNING id",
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
    sqlx::query(
        "INSERT INTO game.server_channel
               (group_id, channel, host, status_url, max_players, maintenance, role)
         VALUES (1, 0, '127.0.0.1', 'http://127.0.0.1/serv00.htm', NULL, NULL, NULL),
                (1, 1, '127.0.0.1', '', 1000, false, 'normal')",
    )
    .execute(&setup)
    .await
    .expect("criar canais");
    sqlx::query("INSERT INTO game.city (code, name, tax_rate_bps) VALUES ('armia', 'Armia', 1000)")
        .execute(&setup)
        .await
        .expect("criar cidade");
    sqlx::query(
        "INSERT INTO game.item_price (item_index, npc_id, buy_price, sell_price)
         VALUES (100, 7, 1000, 700)",
    )
    .execute(&setup)
    .await
    .expect("criar preco");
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

async fn contar(pool: &PgPool, consulta: &'static str) -> i64 {
    sqlx::query_scalar(consulta)
        .fetch_one(pool)
        .await
        .expect("contar linhas")
}

async fn linha_audit(pool: &PgPool, id: i64) -> (String, String) {
    sqlx::query_as("SELECT action, target FROM ops.audit_log WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .expect("linha de auditoria")
}

async fn moderar(c: &Cenario, chave: &str) -> Result<ResultadoModeracao, ErroModeracao> {
    c.banco
        .moderar(&PedidoModeracao {
            conta_id: c.conta,
            staff_person_id: c.staff,
            trace_id: "trace-auditoria".to_string(),
            chave: chave.to_string(),
            corpo_json: CORPO_MODERACAO.to_string(),
            corpo: CorpoModeracao::de_json(CORPO_MODERACAO).unwrap(),
        })
        .await
}

async fn ajustar(c: &Cenario, chave: &str, corpo: &str) -> Result<ResultadoAjuste, ErroCarteira> {
    c.banco
        .ajustar_carteira(&PedidoAjuste {
            conta_id: c.conta,
            staff_person_id: c.staff,
            trace_id: "trace-auditoria".to_string(),
            chave: chave.to_string(),
            corpo_json: corpo.to_string(),
            corpo: CorpoAjuste::de_json(corpo).unwrap(),
        })
        .await
}

#[tokio::test]
async fn cada_acao_liga_resposta_a_uma_linha_de_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;

    confere_moderacao(&c).await;
    confere_carteira(&c).await;
    confere_canal(&c).await;
    confere_imposto(&c).await;
    confere_preco(&c).await;
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        5
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
}

/// Moderação: a resposta carrega o `audit_id` da linha `admin.account.moderate`.
async fn confere_moderacao(c: &Cenario) {
    let moderacao = moderar(c, "chave-auditoria-0001").await.unwrap();
    let ResultadoModeracao::Executada(moderacao) = moderacao else {
        panic!("moderacao deve executar");
    };
    assert_eq!(
        linha_audit(&c.setup, moderacao.audit_id as i64).await,
        (
            "admin.account.moderate".to_string(),
            format!("account:{}", c.conta)
        )
    );
}

/// Carteira: um ajuste audita `admin.wallet.adjust` no alvo da conta.
async fn confere_carteira(c: &Cenario) {
    let carteira = ajustar(c, "chave-auditoria-0002", CORPO_CARTEIRA)
        .await
        .unwrap();
    let ResultadoAjuste::Executada(carteira) = carteira else {
        panic!("carteira deve executar");
    };
    assert_eq!(
        linha_audit(&c.setup, carteira.audit_id).await,
        (
            "admin.wallet.adjust".to_string(),
            format!("account:{}", c.conta)
        )
    );
}

/// Canal: a resposta carrega o `audit_id` da linha `admin.channel.update`.
async fn confere_canal(c: &Cenario) {
    let canal = c
        .banco
        .alterar_canal(&PedidoCanal {
            group_id: 1,
            channel: 1,
            staff_person_id: c.staff,
            trace_id: "trace-auditoria".to_string(),
            chave: "chave-auditoria-0003".to_string(),
            corpo_json: CORPO_CANAL.to_string(),
            corpo: CorpoCanal::de_json(CORPO_CANAL).unwrap(),
        })
        .await
        .unwrap();
    let ResultadoAcao::Executada(canal) = canal else {
        panic!("canal deve executar");
    };
    assert_eq!(
        linha_audit(&c.setup, canal.audit_id).await,
        (
            "admin.channel.update".to_string(),
            "channel:1:1".to_string()
        )
    );
}

/// Imposto: a resposta carrega o `audit_id` da linha `admin.city.tax`.
async fn confere_imposto(c: &Cenario) {
    let imposto = c
        .banco
        .alterar_imposto(&PedidoImposto {
            code: "armia".to_string(),
            staff_person_id: c.staff,
            trace_id: "trace-auditoria".to_string(),
            chave: "chave-auditoria-0004".to_string(),
            corpo_json: CORPO_IMPOSTO.to_string(),
            corpo: CorpoImposto::de_json(CORPO_IMPOSTO).unwrap(),
        })
        .await
        .unwrap();
    let ResultadoAcao::Executada(imposto) = imposto else {
        panic!("imposto deve executar");
    };
    assert_eq!(
        linha_audit(&c.setup, imposto.audit_id).await,
        ("admin.city.tax".to_string(), "city:armia".to_string())
    );
}

/// Preço: a resposta carrega o `audit_id` da linha `admin.item.price`.
async fn confere_preco(c: &Cenario) {
    let preco = c
        .banco
        .alterar_preco(&PedidoPreco {
            item_index: 100,
            npc_id: 7,
            staff_person_id: c.staff,
            trace_id: "trace-auditoria".to_string(),
            chave: "chave-auditoria-0005".to_string(),
            corpo_json: CORPO_PRECO.to_string(),
            corpo: CorpoPreco::de_json(CORPO_PRECO).unwrap(),
        })
        .await
        .unwrap();
    let ResultadoAcao::Executada(preco) = preco else {
        panic!("preco deve executar");
    };
    assert_eq!(
        linha_audit(&c.setup, preco.audit_id).await,
        ("admin.item.price".to_string(), "item:100:7".to_string())
    );
}
#[tokio::test]
async fn replay_reusa_o_audit_id_sem_segunda_linha() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let primeira = ajustar(&c, "chave-auditoria-0010", CORPO_CARTEIRA)
        .await
        .unwrap();
    let ResultadoAjuste::Executada(primeira) = primeira else {
        panic!("primeira deve executar");
    };

    let replay = ajustar(&c, "chave-auditoria-0010", CORPO_CARTEIRA)
        .await
        .unwrap();
    let ResultadoAjuste::Replay { status, corpo } = replay else {
        panic!("segunda deve ser replay");
    };
    assert_eq!(status, 200);
    let valor: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    assert_eq!(valor["audit_id"], primeira.audit_id);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        1
    );
}

#[tokio::test]
async fn erro_de_contrato_nao_grava_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let erro = ajustar(
        &c,
        "chave-auditoria-0020",
        r#"{"delta":0,"reason":"x","expected_coin":4000}"#,
    )
    .await
    .unwrap_err();
    assert_eq!(erro, ErroCarteira::RegraViolacao);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.account_ledger").await,
        0
    );
}

#[tokio::test]
async fn concorrencia_na_mesma_chave_grava_uma_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let chave = "chave-auditoria-0030";
    let hash = hash_canonico(CORPO_CARTEIRA);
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
        .bind(ROTA_CARTEIRA)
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

    let erro = ajustar(&c, chave, CORPO_CARTEIRA).await.unwrap_err();
    assert_eq!(erro, ErroCarteira::IdempotenciaEmExecucao);
    let _ = liberar_tx.send(());
    detentor.await.unwrap();

    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    let resposta = ajustar(&c, chave, CORPO_CARTEIRA).await.unwrap();
    assert!(matches!(resposta, ResultadoAjuste::Executada(_)));
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}
