#![cfg(feature = "pg")]

//! Integração da custódia de mercado (ADM-10) contra PostgreSQL 17.
//!
//! Exige `WYD_ADMIN_TEST_URL` (superusuário, prepara fixtures) e
//! `WYD_DB_URL_ADMIN` (runtime `wyd_admin`). A série de migrations é aplicada
//! externamente pelo CI/ambiente local.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::sync::Mutex;
use wyd_admin::acoes::mercado::{
    CorpoCancelamento, CorpoCustodia, CorpoDevolucao, CorpoEntrega, ErroMercado,
};
use wyd_admin::auth::{ConfigAuth, Papel};
use wyd_admin::banco::{Banco, PedidoCustodia, PedidoMovimento, ResultadoAcao};
use wyd_admin::http::avaliar_com_banco;

static SERIAL: Mutex<()> = Mutex::const_new(());
const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ";
const CORPO_CUSTODIA: &str = r#"{"slot":12,"expected_item_index":1234,"listing_ref":5001}"#;
const CORPO_CUSTODIA_OUTRO: &str = r#"{"slot":13,"expected_item_index":1235,"listing_ref":5001}"#;
const CORPO_ENTREGA: &str = r#"{"character_id":0,"expected_state":"retido"}"#;
const CORPO_DEVOLUCAO: &str = r#"{"expected_state":"retido","reason":"expirado"}"#;
const CORPO_CANCELAMENTO: &str = r#"{"expected_state":"retido"}"#;

struct Cenario {
    setup: PgPool,
    banco: Banco,
    conta: i64,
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
        "TRUNCATE game.market_escrow, game.character_item, game.character,
                  game.account_ledger, game.account_wallet, game.account_moderation,
                  ops.audit_log, ops.idempotency_record, game.account, portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(&setup)
    .await
    .expect("limpar fixtures");
    sqlx::query(
        "INSERT INTO content.content_version (id, version) VALUES (1, 1)
         ON CONFLICT (id) DO NOTHING",
    )
    .execute(&setup)
    .await
    .expect("criar content_version");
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
    }
}

async fn contar(pool: &PgPool, consulta: &str) -> i64 {
    sqlx::query_scalar(consulta)
        .fetch_one(pool)
        .await
        .expect("contar linhas")
}

struct CenarioMercado {
    base: Cenario,
    comprador_conta: i64,
    vendedor_char: i64,
    comprador_char: i64,
}

async fn preparar_mercado() -> CenarioMercado {
    let base = preparar().await;
    sqlx::query(
        "INSERT INTO content.content_version (id, version) VALUES (1, 1)
         ON CONFLICT (id) DO NOTHING",
    )
    .execute(&base.setup)
    .await
    .expect("criar content_version");
    let comprador_pessoa: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('comprador@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&base.setup)
    .await
    .expect("criar pessoa compradora");
    let comprador_conta: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 2, 'conta-comprador', $2) RETURNING id",
    )
    .bind(comprador_pessoa)
    .bind(HASH)
    .fetch_one(&base.setup)
    .await
    .expect("criar conta compradora");
    let vendedor_char = criar_personagem(&base.setup, base.conta, 0, "vendedor").await;
    let comprador_char = criar_personagem(&base.setup, comprador_conta, 0, "comprador").await;
    CenarioMercado {
        base,
        comprador_conta,
        vendedor_char,
        comprador_char,
    }
}

async fn criar_personagem(pool: &PgPool, conta: i64, slot: i16, nome: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO game.character (account_id, slot, name, content_version)
         VALUES ($1, $2, $3, 1) RETURNING id",
    )
    .bind(conta)
    .bind(slot)
    .bind(nome)
    .fetch_one(pool)
    .await
    .expect("criar personagem")
}

async fn criar_item(pool: &PgPool, character_id: i64, slot: i16, item_index: i32) {
    sqlx::query(
        "INSERT INTO game.character_item
               (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
         VALUES ($1, $2, $3, 1, 9, false, 0, 0, 0)",
    )
    .bind(character_id)
    .bind(slot)
    .bind(item_index)
    .execute(pool)
    .await
    .expect("criar item");
}

fn pedido_custodia(
    character_id: i64,
    ator_conta_id: i64,
    chave: &str,
    corpo: &str,
) -> PedidoCustodia {
    PedidoCustodia {
        character_id,
        ator_conta_id,
        trace_id: "trace-mercado".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoCustodia::de_json(corpo).expect("corpo de custódia"),
    }
}

fn pedido_entrega(
    escrow_id: i64,
    ator_conta_id: i64,
    chave: &str,
    corpo: &str,
) -> PedidoMovimento<CorpoEntrega> {
    PedidoMovimento {
        escrow_id,
        ator_conta_id,
        trace_id: "trace-mercado".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoEntrega::de_json(corpo).expect("corpo de entrega"),
    }
}

fn pedido_devolucao(
    escrow_id: i64,
    ator_conta_id: i64,
    chave: &str,
    corpo: &str,
) -> PedidoMovimento<CorpoDevolucao> {
    PedidoMovimento {
        escrow_id,
        ator_conta_id,
        trace_id: "trace-mercado".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoDevolucao::de_json(corpo).expect("corpo de devolução"),
    }
}

fn pedido_cancelamento(
    escrow_id: i64,
    ator_conta_id: i64,
    chave: &str,
    corpo: &str,
) -> PedidoMovimento<CorpoCancelamento> {
    PedidoMovimento {
        escrow_id,
        ator_conta_id,
        trace_id: "trace-mercado".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoCancelamento::de_json(corpo).expect("corpo de cancelamento"),
    }
}

fn corpo_entrega(character_id: i64) -> String {
    CORPO_ENTREGA.replace(
        "\"character_id\":0",
        &format!("\"character_id\":{character_id}"),
    )
}

#[tokio::test]
async fn custodia_move_item_e_audita_na_mesma_transacao() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;

    let resposta = c
        .base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.base.conta,
            "chave-mercado-0001",
            CORPO_CUSTODIA,
        ))
        .await
        .expect("custodiar");
    let ResultadoAcao::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert_eq!(resposta.state, "retido");
    assert_eq!(resposta.character_id, c.vendedor_char);
    assert_eq!(resposta.item_index, 1234);
    assert_eq!(resposta.qty, 1);
    assert_eq!(resposta.refine, 9);
    assert_eq!(resposta.audit_id, 1);

    assert_eq!(
        contar(
            &c.base.setup,
            &format!(
                "SELECT count(*) FROM game.character_item WHERE character_id = {} AND slot = 12",
                c.vendedor_char
            )
        )
        .await,
        0
    );
    let (state, item_index, qty, refine, listing_ref, chave): (String, i32, i32, i16, i64, String) =
        sqlx::query_as(
            "SELECT state, item_index, qty, refine, listing_ref, idempotency_key
               FROM game.market_escrow WHERE id = $1",
        )
        .bind(resposta.escrow_id)
        .fetch_one(&c.base.setup)
        .await
        .unwrap();
    assert_eq!(state, "retido");
    assert_eq!(item_index, 1234);
    assert_eq!(qty, 1);
    assert_eq!(refine, 9);
    assert_eq!(listing_ref, 5001);
    assert_eq!(chave, "chave-mercado-0001");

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
    .fetch_one(&c.base.setup)
    .await
    .unwrap();
    assert_eq!(actor_kind, "account");
    assert_eq!(actor_id, Some(c.base.conta));
    assert_eq!(action, "admin.escrow.hold");
    assert_eq!(target, format!("character:{}:slot:12", c.vendedor_char));
    let detalhe: serde_json::Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(detalhe["item_index"], 1234);
    assert_eq!(detalhe["qty"], 1);
    assert_eq!(detalhe["listing_ref"], 5001);
    assert_eq!(detalhe["escrow_id"], resposta.escrow_id);
}

#[tokio::test]
async fn custodia_replay_nao_cria_segunda_linha() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;
    let pedido = pedido_custodia(
        c.vendedor_char,
        c.base.conta,
        "chave-mercado-0002",
        CORPO_CUSTODIA,
    );

    let primeira = c.base.banco.custodiar(&pedido).await.expect("primeira");
    let ResultadoAcao::Executada(original) = primeira else {
        panic!("primeira deve executar");
    };
    let replay = c.base.banco.custodiar(&pedido).await.expect("replay");
    let ResultadoAcao::Replay { status, corpo } = replay else {
        panic!("segunda deve ser replay");
    };
    assert_eq!(status, 200);
    let esperado: serde_json::Value = serde_json::from_str(&original.para_json()).unwrap();
    let devolvido: serde_json::Value = serde_json::from_str(&corpo).unwrap();
    assert_eq!(devolvido, esperado);
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM game.market_escrow").await,
        1
    );
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn listing_ref_repetido_e_409_sem_segunda_custodia() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;
    criar_item(&c.base.setup, c.vendedor_char, 13, 1235).await;
    c.base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.base.conta,
            "chave-mercado-0003",
            CORPO_CUSTODIA,
        ))
        .await
        .unwrap();

    let erro = c
        .base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.base.conta,
            "chave-mercado-0004",
            CORPO_CUSTODIA_OUTRO,
        ))
        .await
        .unwrap_err();
    assert_eq!(erro, ErroMercado::ItemJaCustodiado);
    assert_eq!(
        contar(
            &c.base.setup,
            &format!(
                "SELECT count(*) FROM game.character_item WHERE character_id = {} AND slot = 13",
                c.vendedor_char
            )
        )
        .await,
        1
    );
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM game.market_escrow").await,
        1
    );
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn expected_item_divergente_nao_move_nem_audita() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;

    let erro = c
        .base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.base.conta,
            "chave-mercado-0005",
            r#"{"slot":12,"expected_item_index":9999,"listing_ref":5001}"#,
        ))
        .await
        .unwrap_err();
    assert_eq!(erro, ErroMercado::EstadoDivergente);
    assert_eq!(
        contar(
            &c.base.setup,
            &format!(
                "SELECT count(*) FROM game.character_item WHERE character_id = {} AND slot = 12",
                c.vendedor_char
            )
        )
        .await,
        1
    );
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM game.market_escrow").await,
        0
    );
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn personagem_de_outra_conta_e_403_sem_escrita() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;

    let erro = c
        .base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.comprador_conta,
            "chave-mercado-0006",
            CORPO_CUSTODIA,
        ))
        .await
        .unwrap_err();
    assert_eq!(erro, ErroMercado::ContaDivergente);
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM game.market_escrow").await,
        0
    );
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn slot_vazio_e_404() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;

    let erro = c
        .base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.base.conta,
            "chave-mercado-0007",
            CORPO_CUSTODIA,
        ))
        .await
        .unwrap_err();
    assert_eq!(erro, ErroMercado::SlotVazio);
}

#[tokio::test]
async fn entrega_usa_primeiro_slot_livre_e_audita() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;
    let custodia = c
        .base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.base.conta,
            "chave-mercado-0008",
            CORPO_CUSTODIA,
        ))
        .await
        .unwrap();
    let ResultadoAcao::Executada(custodia) = custodia else {
        panic!("custódia deve executar");
    };

    let corpo = corpo_entrega(c.comprador_char);
    let entrega = c
        .base
        .banco
        .entregar(&pedido_entrega(
            custodia.escrow_id,
            c.comprador_conta,
            "chave-mercado-0009",
            &corpo,
        ))
        .await
        .expect("entregar");
    let ResultadoAcao::Executada(entrega) = entrega else {
        panic!("entrega deve executar");
    };
    assert_eq!(entrega.state, "entregue");
    assert_eq!(entrega.slot, 16);

    let (item_index, qty, refine): (i32, i32, i16) = sqlx::query_as(
        "SELECT item_index, qty, refine FROM game.character_item
          WHERE character_id = $1 AND slot = 16",
    )
    .bind(c.comprador_char)
    .fetch_one(&c.base.setup)
    .await
    .unwrap();
    assert_eq!(item_index, 1234);
    assert_eq!(qty, 1);
    assert_eq!(refine, 9);
    let (state, closed): (String, bool) =
        sqlx::query_as("SELECT state, closed_at IS NOT NULL FROM game.market_escrow WHERE id = $1")
            .bind(custodia.escrow_id)
            .fetch_one(&c.base.setup)
            .await
            .unwrap();
    assert_eq!(state, "entregue");
    assert!(closed);

    let (actor_kind, actor_id, action, target): (String, Option<i64>, String, String) =
        sqlx::query_as(
            "SELECT actor_kind, actor_id, action, target
               FROM ops.audit_log ORDER BY id DESC LIMIT 1",
        )
        .fetch_one(&c.base.setup)
        .await
        .unwrap();
    assert_eq!(actor_kind, "account");
    assert_eq!(actor_id, Some(c.comprador_conta));
    assert_eq!(action, "admin.escrow.deliver");
    assert_eq!(target, format!("escrow:{}", custodia.escrow_id));
}

#[tokio::test]
async fn entrega_com_mochila_cheia_mantem_custodia_retida() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;
    let custodia = c
        .base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.base.conta,
            "chave-mercado-0010",
            CORPO_CUSTODIA,
        ))
        .await
        .unwrap();
    let ResultadoAcao::Executada(custodia) = custodia else {
        panic!("custódia deve executar");
    };
    sqlx::query(
        "INSERT INTO game.character_item (character_id, slot, item_index, qty)
         SELECT $1, s, 2000, 1 FROM generate_series(16, 79) AS s",
    )
    .bind(c.comprador_char)
    .execute(&c.base.setup)
    .await
    .unwrap();

    let corpo = corpo_entrega(c.comprador_char);
    let erro = c
        .base
        .banco
        .entregar(&pedido_entrega(
            custodia.escrow_id,
            c.comprador_conta,
            "chave-mercado-0011",
            &corpo,
        ))
        .await
        .unwrap_err();
    assert_eq!(erro, ErroMercado::InventarioCheio);
    assert_eq!(
        contar(
            &c.base.setup,
            "SELECT count(*) FROM game.market_escrow WHERE state = 'retido'"
        )
        .await,
        1
    );
    assert_eq!(
        contar(
            &c.base.setup,
            &format!(
                "SELECT count(*) FROM game.character_item WHERE character_id = {}",
                c.comprador_char
            )
        )
        .await,
        64
    );
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn devolucao_volta_ao_vendedor_e_audita_motivo() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;
    let custodia = c
        .base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.base.conta,
            "chave-mercado-0012",
            CORPO_CUSTODIA,
        ))
        .await
        .unwrap();
    let ResultadoAcao::Executada(custodia) = custodia else {
        panic!("custódia deve executar");
    };

    let devolucao = c
        .base
        .banco
        .devolver(&pedido_devolucao(
            custodia.escrow_id,
            c.base.conta,
            "chave-mercado-0013",
            CORPO_DEVOLUCAO,
        ))
        .await
        .expect("devolver");
    let ResultadoAcao::Executada(devolucao) = devolucao else {
        panic!("devolução deve executar");
    };
    assert_eq!(devolucao.state, "devolvido");
    assert_eq!(devolucao.slot, 16);
    assert_eq!(
        contar(
            &c.base.setup,
            &format!(
                "SELECT count(*) FROM game.character_item WHERE character_id = {} AND slot = 16",
                c.vendedor_char
            )
        )
        .await,
        1
    );
    let (action, detail): (String, String) =
        sqlx::query_as("SELECT action, detail FROM ops.audit_log ORDER BY id DESC LIMIT 1")
            .fetch_one(&c.base.setup)
            .await
            .unwrap();
    assert_eq!(action, "admin.escrow.return");
    let detalhe: serde_json::Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(detalhe["reason"], "expirado");
    assert_eq!(detalhe["slot"], 16);
}

#[tokio::test]
async fn cancelamento_usa_acao_de_auditoria_distinta() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;
    let custodia = c
        .base
        .banco
        .custodiar(&pedido_custodia(
            c.vendedor_char,
            c.base.conta,
            "chave-mercado-0014",
            CORPO_CUSTODIA,
        ))
        .await
        .unwrap();
    let ResultadoAcao::Executada(custodia) = custodia else {
        panic!("custódia deve executar");
    };

    let cancelamento = c
        .base
        .banco
        .cancelar(&pedido_cancelamento(
            custodia.escrow_id,
            c.base.conta,
            "chave-mercado-0015",
            CORPO_CANCELAMENTO,
        ))
        .await
        .expect("cancelar");
    let ResultadoAcao::Executada(cancelamento) = cancelamento else {
        panic!("cancelamento deve executar");
    };
    assert_eq!(cancelamento.state, "devolvido");
    assert_eq!(cancelamento.slot, 16);
    let (action, detail): (String, String) =
        sqlx::query_as("SELECT action, detail FROM ops.audit_log ORDER BY id DESC LIMIT 1")
            .fetch_one(&c.base.setup)
            .await
            .unwrap();
    assert_eq!(action, "admin.escrow.cancel");
    assert!(!detail.contains("reason"));
}

#[tokio::test]
async fn http_de_custodia_exige_actor_e_rejeita_staff() {
    let _serial = SERIAL.lock().await;
    let c = preparar_mercado().await;
    criar_item(&c.base.setup, c.vendedor_char, 12, 1234).await;
    let config = ConfigAuth::com_token("admin-token", Papel::Admin);
    let base = format!(
        "POST /characters/{}/escrow HTTP/1.1\r\n\
         Authorization: Bearer admin-token\r\n\
         X-Trace-Id: trace-mercado-http\r\n\
         Idempotency-Key: chave-mercado-http-01\r\n\
         Content-Length: {}\r\n\r\n{}",
        c.vendedor_char,
        CORPO_CUSTODIA.len(),
        CORPO_CUSTODIA
    );
    let sem_actor = avaliar_com_banco(&base, &c.base.banco, &config).await;
    assert_eq!(sem_actor.status, 400);

    let com_actor = base.replace(
        "X-Trace-Id: trace-mercado-http\r\n",
        &format!(
            "X-Trace-Id: trace-mercado-http\r\nX-Actor-Account-Id: {}\r\n",
            c.base.conta
        ),
    );
    let primeira = avaliar_com_banco(&com_actor, &c.base.banco, &config).await;
    assert_eq!(primeira.status, 200);
    let segunda = avaliar_com_banco(&com_actor, &c.base.banco, &config).await;
    assert_eq!(segunda.status, 200);
    assert_eq!(
        segunda
            .cabecalhos
            .iter()
            .find(|(nome, _)| nome == "Idempotency-Replayed"),
        Some(&("Idempotency-Replayed".to_string(), "true".to_string()))
    );

    let com_staff = com_actor.replace(
        &format!("X-Actor-Account-Id: {}\r\n", c.base.conta),
        "X-Staff-Person-Id: 1\r\n",
    );
    let negado = avaliar_com_banco(&com_staff, &c.base.banco, &config).await;
    assert_eq!(negado.status, 403);
    assert_eq!(
        contar(&c.base.setup, "SELECT count(*) FROM game.market_escrow").await,
        1
    );
}
