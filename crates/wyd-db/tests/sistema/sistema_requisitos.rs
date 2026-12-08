//! Alvo `sistema_requisitos` — as células `P` da matriz de rastreabilidade.
//!
//! Cada cenário aqui existe para **fechar uma linha `P`** de
//! `planejamento-0.1.0/wyd-db/docs/specs/rastreabilidade.md` com execução real: o nome do teste é o
//! nome que a matriz passa a citar. Prova o **schema** por `psql` (o oráculo) e o **comportamento de
//! concorrência/tempo** pela porta `sqlx`, no mesmo banco já migrado dos outros alvos de sistema.
//!
//! Exige `WYD_DB_TEST_CONTAINER` (modo `docker exec`, usado no host) ou `WYD_DB_TEST_URL` (TCP, usado
//! no CI) e `WYD_DB_TEST_DSN` para os dois cenários de porta.

#[path = "../comum/mod.rs"]
mod comum;
#[path = "../comum/pg.rs"]
mod pg_teste;

use std::time::{Duration, Instant};

use comum::psql;

const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdGQ$Zml4dHVyZQ";

fn ok(sql: &str) -> String {
    let (sucesso, texto) = psql(sql);
    assert!(sucesso, "esperava sucesso; veio:\n{texto}");
    texto.trim().to_string()
}

fn erro(sql: &str, codigo: &str, objeto: &str) {
    let (sucesso, texto) = psql(sql);
    assert!(
        !sucesso,
        "esperava {codigo} em {objeto}, mas a instrução passou"
    );
    assert!(
        texto.contains(codigo),
        "esperava SQLSTATE {codigo}; veio:\n{texto}"
    );
    assert!(
        texto.contains(objeto),
        "esperava o objeto {objeto}; veio:\n{texto}"
    );
}

fn pessoa(tag: &str) {
    ok(&format!(
        r#"
DO $$ BEGIN
  INSERT INTO portal.person (email, password_hash)
    VALUES ('{tag}@test.local', '{HASH}');
EXCEPTION WHEN unique_violation THEN NULL; END $$;
"#
    ));
}

fn pessoa_id(tag: &str) -> String {
    format!("(SELECT id FROM portal.person WHERE email_fold = '{tag}@test.local')")
}

fn conta(tag: &str, slot: i32, login: &str) {
    ok(&format!(
        r#"
DO $$ BEGIN
  INSERT INTO game.account (person_id, slot, login, password_hash)
    SELECT id, {slot}, '{login}', '{HASH}'
      FROM portal.person WHERE email_fold = '{tag}@test.local';
EXCEPTION WHEN unique_violation THEN NULL; END $$;
"#
    ));
}

fn conta_id(login: &str) -> String {
    format!("(SELECT id FROM game.account WHERE login_fold = '{login}')")
}

/// Apaga o que a execução anterior deixou para a pessoa `tag`, na ordem que respeita o `RESTRICT`.
/// Sem isso o cenário passa uma vez e falha na segunda, e teste não reprodutível não serve.
fn limpar(tag: &str) {
    let p = pessoa_id(tag);
    let contas = format!("SELECT id FROM game.account WHERE person_id = {p}");
    ok(&format!(
        "DELETE FROM ops.delivery_queue WHERE account_id IN ({contas})"
    ));
    ok(&format!(
        "DELETE FROM game.session WHERE account_id IN ({contas})"
    ));
    ok(&format!(
        "DELETE FROM game.account_ledger WHERE account_id IN ({contas})"
    ));
    ok(&format!(
        "DELETE FROM game.account_wallet WHERE account_id IN ({contas})"
    ));
    ok(&format!(
        "DELETE FROM game.account_moderation WHERE account_id IN ({contas})"
    ));
    ok(&format!(
        "DELETE FROM game.character WHERE account_id IN ({contas})"
    ));
    ok(&format!(
        "DELETE FROM portal.daily_reward_claim WHERE account_id IN ({contas})"
    ));
    ok(&format!("DELETE FROM game.account WHERE person_id = {p}"));
}

/// Canal 1/1 usado pelos cenários de sessão; o seed de dev não roda neste alvo.
fn canal() {
    ok(
        "INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role) \
         VALUES (1, 1, 'teste', 100, false, 'normal') ON CONFLICT DO NOTHING",
    );
}

/// `RF-DB-003` — o saldo é inteiro de 32 bits, com teto no `CHECK`.
#[test]
fn rf003_saldo_da_conta_e_int32() {
    pessoa("rf003");
    limpar("rf003");
    conta("rf003", 1, "rf003");
    let a = conta_id("rf003");
    ok(&format!(
        "INSERT INTO game.account_wallet (account_id, coin) VALUES ({a}, 2147483647)"
    ));
    erro(
        &format!("UPDATE game.account_wallet SET coin = 2147483648 WHERE account_id = {a}"),
        "23514",
        "ck_account_wallet_coin",
    );
    erro(
        &format!("UPDATE game.account_wallet SET coin = -1 WHERE account_id = {a}"),
        "23514",
        "ck_account_wallet_coin",
    );
}

/// `RF-DB-005` — um resgate diário por conta e dia.
#[test]
fn rf005_um_resgate_por_conta_e_dia() {
    pessoa("rf005");
    limpar("rf005");
    conta("rf005", 1, "rf005");
    let a = conta_id("rf005");
    ok(&format!(
        "INSERT INTO portal.daily_reward_claim (account_id, claim_date) VALUES ({a}, DATE '2026-12-07')"
    ));
    erro(
        &format!(
            "INSERT INTO portal.daily_reward_claim (account_id, claim_date) VALUES ({a}, DATE '2026-12-07')"
        ),
        "23505",
        "uq_daily_reward_claim_dia",
    );
}

/// `RF-DB-006` — uma sessão viva por conta.
#[test]
fn rf006_uma_sessao_viva_por_conta() {
    canal();
    pessoa("rf006");
    limpar("rf006");
    conta("rf006", 1, "rf006");
    let a = conta_id("rf006");
    ok(&format!(
        "INSERT INTO game.session (account_id, group_id, channel, client_version) VALUES ({a}, 1, 1, 1)"
    ));
    erro(
        &format!(
            "INSERT INTO game.session (account_id, group_id, channel, client_version) VALUES ({a}, 1, 1, 1)"
        ),
        "23505",
        "ux_session_viva_por_conta",
    );
}

/// `RF-DB-009` — grant pendente impede apagar a conta (`RESTRICT`).
#[test]
fn rf009_grant_pendente_impede_apagar_conta() {
    pessoa("rf009");
    limpar("rf009");
    conta("rf009", 1, "rf009");
    let a = conta_id("rf009");
    ok(&format!(
        "INSERT INTO ops.delivery_queue (idempotency_key, kind, account_id, gold_amount) \
         VALUES (gen_random_uuid(), 'gold', {a}, 100)"
    ));
    erro(
        &format!("DELETE FROM game.account WHERE id = {a}"),
        "23503",
        "fk_delivery_queue_account",
    );
    ok(&format!(
        "DELETE FROM ops.delivery_queue WHERE account_id = {a}"
    ));
    ok(&format!("DELETE FROM game.account WHERE id = {a}"));
}

/// `RF-DB-014` — cinco contas da mesma pessoa podem ficar online; a sexta vaga não existe.
#[test]
fn rf014_cinco_contas_online_da_mesma_pessoa() {
    canal();
    pessoa("rf014");
    limpar("rf014");
    let p = pessoa_id("rf014");
    for n in 1..=5 {
        ok(&format!(
            "INSERT INTO game.account (person_id, slot, login, password_hash) VALUES ({p}, {n}, 'rf014{n}', '{HASH}')"
        ));
        let a = conta_id(&format!("rf014{n}"));
        ok(&format!(
            "INSERT INTO game.session (account_id, group_id, channel, client_version) VALUES ({a}, 1, 1, 1)"
        ));
    }
    assert_eq!(
        ok(&format!(
            "SELECT count(*) FROM game.session WHERE account_id IN (SELECT id FROM game.account WHERE person_id = {p})"
        )),
        "5"
    );
    erro(
        &format!(
            "INSERT INTO game.account (person_id, slot, login, password_hash) VALUES ({p}, 6, 'rf0146', '{HASH}')"
        ),
        "23514",
        "ck_account_slot_range",
    );
}

/// `RF-DB-017` — existe uma única versão corrente de conteúdo.
#[test]
fn rf017_versao_corrente_unica() {
    ok("INSERT INTO content.content_version (id, version) VALUES (1, 1) ON CONFLICT DO NOTHING");
    erro(
        "INSERT INTO content.content_version (id, version) VALUES (2, 2)",
        "23514",
        "ck_content_version_linha_unica",
    );
}

/// `RN-DB-001` — a vaga é 1..5 e a vaga de conta fechada é reutilizada.
#[test]
fn rn001_vaga_fechada_reutilizada() {
    pessoa("rn001");
    limpar("rn001");
    let p = pessoa_id("rn001");
    ok(&format!(
        "INSERT INTO game.account (person_id, slot, login, password_hash) VALUES ({p}, 1, 'rn001a', '{HASH}')"
    ));
    ok(&format!(
        "UPDATE game.account SET status = 'closed', closed_at = now() WHERE person_id = {p} AND slot = 1"
    ));
    ok(&format!(
        "INSERT INTO game.account (person_id, slot, login, password_hash) VALUES ({p}, 1, 'rn001b', '{HASH}')"
    ));
    assert_eq!(
        ok(&format!(
            "SELECT count(*) FROM game.account WHERE person_id = {p} AND slot = 1 AND status <> 'closed'"
        )),
        "1"
    );
    erro(
        &format!(
            "INSERT INTO game.account (person_id, slot, login, password_hash) VALUES ({p}, 6, 'rn001c', '{HASH}')"
        ),
        "23514",
        "ck_account_slot_range",
    );
}

/// `RN-DB-002` — uma sessão por conta e por personagem.
#[test]
fn rn002_sessao_por_conta_e_por_personagem() {
    canal();
    pessoa("rn002");
    limpar("rn002");
    let p = pessoa_id("rn002");
    ok(&format!(
        "INSERT INTO game.account (person_id, slot, login, password_hash) VALUES ({p}, 1, 'rn002a', '{HASH}'), ({p}, 2, 'rn002b', '{HASH}')"
    ));
    let a = conta_id("rn002a");
    let b = conta_id("rn002b");
    ok("INSERT INTO content.content_version (id, version) VALUES (1, 1) ON CONFLICT DO NOTHING");
    ok(&format!(
        "INSERT INTO game.character (account_id, slot, name, content_version) \
         VALUES ({a}, 0, 'rn002char', 1)"
    ));
    let c = "(SELECT id FROM game.character WHERE name = 'rn002char')".to_string();
    ok(&format!(
        "INSERT INTO game.session (account_id, character_id, group_id, channel, client_version) VALUES ({a}, {c}, 1, 1, 1)"
    ));
    erro(
        &format!(
            "INSERT INTO game.session (account_id, character_id, group_id, channel, client_version) VALUES ({b}, {c}, 1, 1, 1)"
        ),
        "23505",
        "ux_session_viva_por_personagem",
    );
}

/// `RN-DB-004` — fechar a pessoa exige o e-mail anonimizado.
#[test]
fn rn004_fechar_pessoa_anonimiza_email() {
    pessoa("rn004");
    // O id é lido **antes** da anonimização: depois dela o `email_fold` muda e a subconsulta some.
    let p = ok("SELECT id FROM portal.person WHERE email_fold = 'rn004@test.local'");
    erro(
        &format!("UPDATE portal.person SET status = 'closed', closed_at = now() WHERE id = {p}"),
        "23514",
        "ck_person_fechamento_anonimo",
    );
    ok(&format!(
        "UPDATE portal.person SET status = 'closed', closed_at = now(), \
         email = 'closed-' || id || '@removido.invalid' WHERE id = {p}"
    ));
    assert!(
        ok(&format!("SELECT email FROM portal.person WHERE id = {p}"))
            .ends_with("@removido.invalid")
    );
}

/// `RN-DB-005` — toda moeda do razão cabe em inteiro de 32 bits.
#[test]
fn rn005_moeda_e_int32_no_razao() {
    pessoa("rn005");
    limpar("rn005");
    conta("rn005", 1, "rn005");
    let a = conta_id("rn005");
    ok(&format!(
        "INSERT INTO game.account_ledger (account_id, delta, balance_after, reason) VALUES ({a}, 2147483647, 2147483647, 'teste')"
    ));
    erro(
        &format!(
            "INSERT INTO game.account_ledger (account_id, delta, balance_after, reason) VALUES ({a}, 1, 2147483648, 'teste')"
        ),
        "23514",
        "ck_account_ledger_balance",
    );
    erro(
        &format!(
            "INSERT INTO game.account_ledger (account_id, delta, balance_after, reason) VALUES ({a}, 0, 0, 'teste')"
        ),
        "23514",
        "ck_account_ledger_delta",
    );
}

fn run<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime de teste")
        .block_on(future)
}

fn codigo(erro: &sqlx::Error) -> String {
    match erro {
        sqlx::Error::Database(banco) => banco.code().map_or_else(
            || format!("sem código: {banco}"),
            std::borrow::Cow::into_owned,
        ),
        outro => format!("não é erro de banco: {outro}"),
    }
}

/// `RNF-DB-002` — a espera por DDL é finita em `10 s` com dois processos.
#[test]
fn rnf002_espera_por_ddl_e_finita() {
    run(async {
        let pool = pg_teste::pool_sqlx().await;
        let mut dono = pool.acquire().await.expect("conexão do dono do lock");
        sqlx::query("BEGIN")
            .execute(&mut *dono)
            .await
            .expect("begin");
        sqlx::query("LOCK TABLE game.account IN ACCESS EXCLUSIVE MODE")
            .execute(&mut *dono)
            .await
            .expect("lock exclusivo");
        let inicio = Instant::now();
        let mut espera = pool.acquire().await.expect("conexão da espera");
        sqlx::query("SET lock_timeout = '10s'")
            .execute(&mut *espera)
            .await
            .expect("lock_timeout");
        let erro = sqlx::query("ALTER TABLE game.account ADD COLUMN probe_lock_timeout integer")
            .execute(&mut *espera)
            .await
            .expect_err("o DDL deveria estourar o lock_timeout");
        let decorrido = inicio.elapsed();
        assert_eq!(codigo(&erro), "55P03", "esperava lock_timeout: {erro}");
        assert!(
            decorrido >= Duration::from_secs(9),
            "DDL desistiu em {decorrido:?}, antes do limite de 10 s"
        );
        assert!(
            decorrido < Duration::from_secs(25),
            "DDL esperou {decorrido:?}, além do limite de 10 s"
        );
        sqlx::query("ROLLBACK").execute(&mut *dono).await.ok();
    });
}

/// `RNF-DB-006` — escritas concorrentes em contas distintas não produzem `40P01`.
#[test]
fn rnf006_escrita_concorrente_sem_deadlock() {
    pessoa("rnf006");
    limpar("rnf006");
    conta("rnf006", 1, "rnf006a");
    conta("rnf006", 2, "rnf006b");
    let a = conta_id("rnf006a");
    let b = conta_id("rnf006b");
    ok(&format!(
        "INSERT INTO game.account_wallet (account_id, coin) VALUES ({a}, 0), ({b}, 0) ON CONFLICT DO NOTHING"
    ));
    run(async {
        let pool = pg_teste::pool_sqlx().await;
        let mut primeira = pool.begin().await.expect("transação A");
        let mut segunda = pool.begin().await.expect("transação B");
        sqlx::query(
            "UPDATE game.account_wallet SET coin = coin + 1 \
             WHERE account_id = (SELECT id FROM game.account WHERE login_fold = $1)",
        )
        .bind("rnf006a")
        .execute(&mut *primeira)
        .await
        .expect("débito A");
        sqlx::query(
            "UPDATE game.account_wallet SET coin = coin + 1 \
             WHERE account_id = (SELECT id FROM game.account WHERE login_fold = $1)",
        )
        .bind("rnf006b")
        .execute(&mut *segunda)
        .await
        .expect("débito B");
        primeira.commit().await.expect("commit A");
        segunda.commit().await.expect("commit B");
    });
    assert_eq!(
        ok(&format!(
            "SELECT coin::text FROM game.account_wallet WHERE account_id = {a}"
        )),
        "1"
    );
    assert_eq!(
        ok(&format!(
            "SELECT coin::text FROM game.account_wallet WHERE account_id = {b}"
        )),
        "1"
    );
}

/// `RNF-DB-007` — a espera por conexão é finita e o pool reusa a conexão.
#[test]
fn rnf007_espera_por_conexao_e_reuso() {
    run(async {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(30))
            .connect(&pg_teste::dsn_sqlx())
            .await
            .expect("pool de uma conexão");
        let dono = pool.acquire().await.expect("conexão única");
        let inicio = Instant::now();
        let espera = tokio::spawn({
            let pool = pool.clone();
            async move {
                let conn = pool.acquire().await.expect("conexão esperada");
                conn
            }
        });
        tokio::time::sleep(Duration::from_millis(200)).await;
        drop(dono);
        let segunda = espera.await.expect("tarefa da espera");
        let decorrido = inicio.elapsed();
        assert!(
            decorrido >= Duration::from_millis(150),
            "a segunda conexão não esperou: {decorrido:?}"
        );
        assert!(
            decorrido < Duration::from_secs(30),
            "a espera passou do limite de 30 s: {decorrido:?}"
        );
        drop(segunda);
        // Reuso: o mesmo pool entrega conexão outra vez, sem estourar o limite.
        let terceira = tokio::time::timeout(Duration::from_secs(30), pool.acquire())
            .await
            .expect("reuso do pool")
            .expect("conexão reusada");
        drop(terceira);
    });
}
