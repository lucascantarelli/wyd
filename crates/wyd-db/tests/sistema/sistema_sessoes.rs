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
//! O dado vem das factories de `../comum/factory.rs` (`WYDDB-033`): nenhum cenário escreve id mágico, e
//! cada um deixa a [`Limpeza`] apagar o que criou. Os cenários rodam **em paralelo** — não há mutex
//! serializando o alvo — e o cenário `chaves_isoladas_em_paralelo` é a prova de que a chave de um não
//! enxerga nem apaga a do outro.
//!
//! Exige `WYD_DB_TEST_DSN` (ou `WYD_DB_TEST_URL`) para a base já migrada e com os papéis criados.

#[path = "../comum/factory.rs"]
mod factory;
#[path = "../comum/pg.rs"]
mod pg_teste;

use factory::{Chave, Limpeza};
use pg_teste::{dsn_sqlx, pool_sqlx};
use sqlx::PgPool;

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

/// Conta quantas linhas de `sql` casam com o id, para o cenário provar efeito e limpeza.
async fn contar(pool: &PgPool, sql: &'static str, id: i64) -> i64 {
    sqlx::query_scalar(sql)
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|erro| panic!("contar `{sql}`: {erro}"))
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
    let mut limpeza = Limpeza::nova(dsn_sqlx());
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
        let chave = Chave::nova();
        let pessoa = factory::pessoa(&pool, &chave, "member", &mut limpeza).await;
        let conta = factory::conta(&pool, &chave, pessoa, 1, &mut limpeza).await;
        let personagem = factory::personagem(&pool, &chave, conta, 0, &mut limpeza).await;
        factory::sessao(&pool, conta, Some(personagem), false, &mut limpeza).await;
        factory::sessao(&pool, conta, None, true, &mut limpeza).await;

        let vivas = contar(
            &pool,
            "SELECT count(*) FROM game.v_live_session WHERE account_id = $1",
            conta,
        )
        .await;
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

        // Quem tem `INSERT` consegue acrescentar; a linha é limpa no fim da transação, não por id mágico.
        let chave = Chave::nova();
        let mut tx = pool.begin().await.expect("transação de insert");
        sqlx::query("SET LOCAL ROLE wyd_game")
            .execute(&mut *tx)
            .await
            .expect("papel de jogo");
        sqlx::query(
            "INSERT INTO ops.audit_log (actor_kind, actor_ref, action, target, detail)
             VALUES ('system', 'teste', $1, 'teste', 'auditoria-append-only')",
        )
        .bind(format!("audit_{}", chave.tag()))
        .execute(&mut *tx)
        .await
        .expect("jogo pode inserir auditoria");
        tx.rollback().await.expect("desfazer a linha de teste");
    });
}

#[test]
fn sessao_viva_unica_por_indice() {
    let mut limpeza = Limpeza::nova(dsn_sqlx());
    run(async {
        let pool = pool_sqlx().await;
        let chave = Chave::nova();
        let pessoa = factory::pessoa(&pool, &chave, "member", &mut limpeza).await;
        let conta = factory::conta(&pool, &chave, pessoa, 1, &mut limpeza).await;
        let personagem = factory::personagem(&pool, &chave, conta, 0, &mut limpeza).await;
        let primeira = factory::sessao(&pool, conta, Some(personagem), false, &mut limpeza).await;

        // A segunda sessão viva da mesma conta é recusada pelo índice parcial, não por SELECT prévio.
        let erro = sqlx::query(
            "INSERT INTO game.session (account_id, group_id, channel, client_version)
             VALUES ($1, 0, 1, 1)",
        )
        .bind(conta)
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
        factory::sessao(&pool, conta, None, false, &mut limpeza).await;
        let vivas = contar(
            &pool,
            "SELECT count(*) FROM game.v_live_session WHERE account_id = $1",
            conta,
        )
        .await;
        assert_eq!(vivas, 1, "depois da liberação, a vaga volta");
    });
}

/// CAP-20/21 sob concorrência: quatro chaves criam o mesmo agregado ao mesmo tempo.
///
/// Cada thread tem a própria chave e a própria [`Limpeza`]; o cenário prova duas coisas que o mutex
/// antigo escondia: as linhas de uma chave não aparecem na contagem da outra, e a limpeza de uma não
/// apaga o dado da outra. Roda em paralelo com os outros cenários do binário.
#[test]
fn chaves_isoladas_em_paralelo() {
    let threads: Vec<_> = (0..4)
        .map(|indice| {
            std::thread::spawn(move || {
                let chave = Chave::nova();
                let mut limpeza = Limpeza::nova(dsn_sqlx());
                let (conta, personagem) = run(async {
                    let pool = pool_sqlx().await;
                    let pessoa = factory::pessoa(&pool, &chave, "member", &mut limpeza).await;
                    let conta = factory::conta(&pool, &chave, pessoa, 1, &mut limpeza).await;
                    let personagem =
                        factory::personagem(&pool, &chave, conta, 0, &mut limpeza).await;
                    factory::sessao(&pool, conta, Some(personagem), false, &mut limpeza).await;
                    factory::grant(&pool, &chave, conta, "pending", &mut limpeza).await;

                    let contas: i64 = sqlx::query_scalar(
                        "SELECT count(*) FROM game.account WHERE login_fold = lower($1)",
                    )
                    .bind(chave.login())
                    .fetch_one(&pool)
                    .await
                    .expect("contar contas da chave");
                    assert_eq!(contas, 1, "thread {indice}: a conta é da própria chave");
                    let vivas = contar(
                        &pool,
                        "SELECT count(*) FROM game.v_live_session WHERE account_id = $1",
                        conta,
                    )
                    .await;
                    assert_eq!(vivas, 1, "thread {indice}: uma sessão viva por conta");
                    (conta, personagem)
                });

                let apagados = limpeza.desfazer().expect("limpeza da própria chave");
                assert!(
                    apagados >= 6,
                    "thread {indice}: passos de limpeza: {apagados}"
                );

                run(async {
                    let pool = pool_sqlx().await;
                    for (sql, id) in [
                        (
                            "SELECT count(*) FROM game.session WHERE account_id = $1",
                            conta,
                        ),
                        (
                            "SELECT count(*) FROM ops.delivery_queue WHERE account_id = $1",
                            conta,
                        ),
                        (
                            "SELECT count(*) FROM game.character WHERE id = $1",
                            personagem,
                        ),
                        ("SELECT count(*) FROM game.account WHERE id = $1", conta),
                    ] {
                        assert_eq!(
                            contar(&pool, sql, id).await,
                            0,
                            "thread {indice}: a limpeza apagou o que criou ({sql})"
                        );
                    }
                });
            })
        })
        .collect();
    for (indice, thread) in threads.into_iter().enumerate() {
        thread
            .join()
            .unwrap_or_else(|_| panic!("thread {indice} falhou"));
    }
}
