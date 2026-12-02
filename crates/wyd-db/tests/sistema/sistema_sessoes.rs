//! Alvo `sistema_sessoes` — CAP-20 e CAP-21 contra PostgreSQL 17 real.
//!
//! Prova o que depende de **privilégio de papel**: o portal não escreve em `game`, o jogo não lê
//! `portal.person` cru, a leitura cruzada existe só por view e a auditoria é append-only. O cenário
//! conecta como superusuário de teste e usa `SET LOCAL ROLE` para que a checagem de privilégio seja
//! feita pelo próprio PostgreSQL com o papel real — não por um `if` no teste.
//!
//! A decisão de fronteira de 2026-11-21 (`0029_views.md` §8) mantém as duas views **sem `GRANT`**: o
//! portal não lê `game.v_live_session` e o jogo não lê `portal.v_person_identity`. O cenário prova a
//! recusa; mudar isso é decisão de fronteira, não ajuste de teste.
//!
//! Exige `WYD_DB_TEST_DSN` (ou `WYD_DB_TEST_URL`) para a base já migrada e com os papéis criados.

#[path = "../comum/pg.rs"]
mod pg_teste;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use pg_teste::pool_sqlx;
use sqlx::PgPool;

const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdGQ$Zml4dHVyZQ";
static SEQ: AtomicU64 = AtomicU64::new(0);
static SERIAL: Mutex<()> = Mutex::new(());

fn run<F: std::future::Future>(future: F) -> F::Output {
    let _guard = SERIAL.lock().unwrap_or_else(|erro| erro.into_inner());
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime de teste")
        .block_on(future)
}

fn tag() -> String {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos()) as u64;
    let valor = (nanos ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) & 0xffff_ffff_ffff;
    format!("{valor:012x}")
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

/// Executa `sql` com o papel `papel` e devolve o código SQLSTATE da recusa.
///
/// `SET LOCAL ROLE` vale só dentro da transação; o `ROLLBACK` desfaz qualquer efeito parcial e
/// devolve a sessão ao superusuário.
async fn recusa(pool: &PgPool, papel: &'static str, sql: &'static str) -> String {
    let mut tx = pool.begin().await.expect("abrir transação do cenário");
    sqlx::query("SELECT set_config('role', $1, true)")
        .bind(papel)
        .execute(&mut *tx)
        .await
        .unwrap_or_else(|erro| panic!("papel {papel} não existe: {erro}"));
    let erro = sqlx::raw_sql(sql)
        .execute(&mut *tx)
        .await
        .expect_err("a operação deveria ser recusada pelo papel");
    let codigo = codigo(&erro);
    tx.rollback().await.ok();
    codigo
}

/// Insere a base mínima de uma sessão: pessoa, conta, carteira, personagem e canal 0/0.
async fn fixture(pool: &PgPool) -> (i64, i64) {
    let marca = tag();
    let person_id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("{marca}@test.local"))
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("criar pessoa");
    let account_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, $2, $3) RETURNING id",
    )
    .bind(person_id)
    .bind(format!("s{marca}"))
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("criar conta");
    sqlx::query(
        "INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role)
         VALUES (0, 1, '127.0.0.1', 100, false, 'normal') ON CONFLICT DO NOTHING",
    )
    .execute(pool)
    .await
    .expect("canal 0/0");
    sqlx::query(
        "INSERT INTO content.content_version (id, version) VALUES (1, 1) ON CONFLICT DO NOTHING",
    )
    .execute(pool)
    .await
    .expect("versão de conteúdo");
    let character_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.character (account_id, slot, name, content_version)
         VALUES ($1, 0, $2, 1) RETURNING id",
    )
    .bind(account_id)
    .bind(format!("s{marca}"))
    .fetch_one(pool)
    .await
    .expect("criar personagem");
    (account_id, character_id)
}

#[test]
fn fronteira_por_papel() {
    run(async {
        let pool = pool_sqlx().await;
        // CAP-20: portal não escreve em `game` (sem USAGE no schema).
        let portal = recusa(
            &pool,
            "wyd_portal",
            "INSERT INTO game.account (person_id, slot, login, password_hash)
             VALUES (1, 2, 'x', 'y')",
        )
        .await;
        assert_eq!(portal, "42501", "portal deveria receber permission denied");

        // CAP-20: jogo não lê `portal.person` cru.
        let jogo = recusa(&pool, "wyd_game", "SELECT id FROM portal.person LIMIT 1").await;
        assert_eq!(jogo, "42501", "jogo deveria receber permission denied");
    });
}

#[test]
fn leitura_por_view() {
    run(async {
        let pool = pool_sqlx().await;
        // CAP-21: as duas views existem, mas a fronteira de 2026-11-21 não concede leitura cruzada.
        let portal_na_view = recusa(&pool, "wyd_portal", "SELECT * FROM game.v_live_session").await;
        assert_eq!(portal_na_view, "42501");
        let jogo_na_view =
            recusa(&pool, "wyd_game", "SELECT * FROM portal.v_person_identity").await;
        assert_eq!(jogo_na_view, "42501");

        // A view de identidade expõe exatamente três colunas, sem e-mail nem credencial.
        let colunas: Vec<String> = sqlx::query_scalar(
            "SELECT column_name::text FROM information_schema.columns
             WHERE table_schema = 'portal' AND table_name = 'v_person_identity'
             ORDER BY ordinal_position",
        )
        .fetch_all(&pool)
        .await
        .expect("colunas da view de identidade");
        assert_eq!(colunas, ["person_id", "role", "status"]);

        // A view de presença projeta só a sessão viva: a liberada não aparece.
        let (account_id, character_id) = fixture(&pool).await;
        sqlx::query(
            "INSERT INTO game.session (account_id, character_id, group_id, channel, client_version)
             VALUES ($1, $2, 0, 1, 1)",
        )
        .bind(account_id)
        .bind(character_id)
        .execute(&pool)
        .await
        .expect("sessão viva");
        sqlx::query(
            "INSERT INTO game.session (account_id, group_id, channel, client_version, released_at, released_reason)
             VALUES ($1, 0, 1, 1, now(), 'disconnect')",
        )
        .bind(account_id)
        .execute(&pool)
        .await
        .expect("sessão liberada");
        let vivas: i64 =
            sqlx::query_scalar("SELECT count(*) FROM game.v_live_session WHERE account_id = $1")
                .bind(account_id)
                .fetch_one(&pool)
                .await
                .expect("contar view");
        assert_eq!(vivas, 1, "a view só mostra sessão viva");
    });
}

#[test]
fn auditoria_append_only() {
    run(async {
        let pool = pool_sqlx().await;
        for papel in ["wyd_game", "wyd_portal", "wyd_admin"] {
            let update = recusa(&pool, papel, "UPDATE ops.audit_log SET action = 'x'").await;
            assert_eq!(update, "42501", "{papel} não pode UPDATE em auditoria");
            let delete = recusa(&pool, papel, "DELETE FROM ops.audit_log").await;
            assert_eq!(delete, "42501", "{papel} não pode DELETE em auditoria");
        }

        // Quem tem `INSERT` consegue acrescentar; a linha é limpa pelo superusuário no fim.
        let marca = tag();
        let mut tx = pool.begin().await.expect("transação de insert");
        sqlx::query("SET LOCAL ROLE wyd_game")
            .execute(&mut *tx)
            .await
            .expect("papel de jogo");
        sqlx::query(
            "INSERT INTO ops.audit_log (actor_kind, actor_ref, action, target, detail)
             VALUES ('system', 'teste', $1, 'teste', 'auditoria-append-only')",
        )
        .bind(format!("audit_{marca}"))
        .execute(&mut *tx)
        .await
        .expect("jogo pode inserir auditoria");
        tx.rollback().await.expect("desfazer a linha de teste");
    });
}

#[test]
fn sessao_viva_unica_por_indice() {
    run(async {
        let pool = pool_sqlx().await;
        let (account_id, character_id) = fixture(&pool).await;
        let primeira: i64 = sqlx::query_scalar(
            "INSERT INTO game.session (account_id, character_id, group_id, channel, client_version)
             VALUES ($1, $2, 0, 1, 1) RETURNING id",
        )
        .bind(account_id)
        .bind(character_id)
        .fetch_one(&pool)
        .await
        .expect("primeira sessão");

        // A segunda sessão viva da mesma conta é recusada pelo índice parcial, não por SELECT prévio.
        let erro = sqlx::query(
            "INSERT INTO game.session (account_id, group_id, channel, client_version)
             VALUES ($1, 0, 1, 1)",
        )
        .bind(account_id)
        .execute(&pool)
        .await
        .expect_err("a segunda sessão viva deveria violar o índice");
        assert_eq!(codigo(&erro), "23505");

        sqlx::query(
            "UPDATE game.session SET released_at = now(), released_reason = 'disconnect' WHERE id = $1",
        )
        .bind(primeira)
        .execute(&pool)
        .await
        .expect("liberar a primeira");
        sqlx::query(
            "INSERT INTO game.session (account_id, group_id, channel, client_version)
             VALUES ($1, 0, 1, 1)",
        )
        .bind(account_id)
        .execute(&pool)
        .await
        .expect("depois da liberação, a vaga volta");
    });
}
