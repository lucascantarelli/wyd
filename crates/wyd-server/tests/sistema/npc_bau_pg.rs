#![cfg(feature = "pg")]

//! Leitura real do baú da conta (`merchant=2`) em `game.account_wallet` e `game.vault_item`.
//!
//! O adaptador de produção (`SessaoPostgres` como `wyd_game`) lê moeda e itens juntos em uma
//! consulta e cada slot individualmente, sem ler a moeda. Depois remove itens e carteira em
//! etapas para provar que os dois lados continuam independentes: carteira sem itens ainda devolve
//! moeda, itens sem carteira ainda aparecem com moeda `0`, e ambos ausentes formam baú vazio.
//!
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, o teste retorna sem rodar; o comando com
//! PostgreSQL descartável e seeds é o que o exercita.

use wyd_core::modelo::personagem::{BauDeConta, ItemBau, ItemResumo};
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};
use super::sessao_pg::{limpar, semear};

#[test]
fn le_bau_da_conta_real_do_postgres() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: baú no PostgreSQL não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query("UPDATE game.account_wallet SET coin = $2 WHERE account_id = $1")
            .bind(cenario.account_id)
            .bind(987_654i64)
            .execute(&pool)
            .await
            .expect("moeda do baú");
        sqlx::query(
            "INSERT INTO game.vault_item
                    (account_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value)
             VALUES ($1, 0, 402, 20, 0, false, 0, 0),
                    ($1, 37, 591, 2, 4, true, 0, 0),
                    ($1, 127, 2000, 5, 10, false, 1, 3)",
        )
        .bind(cenario.account_id)
        .execute(&pool)
        .await
        .expect("itens do baú");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let esperado = BauDeConta {
        coin: 987_654,
        itens: vec![
            ItemBau {
                slot: 0,
                item: ItemResumo {
                    index: 402,
                    qty: 20,
                    ..ItemResumo::VAZIO
                },
            },
            ItemBau {
                slot: 37,
                item: ItemResumo {
                    index: 591,
                    qty: 2,
                    refine: 4,
                    ancient: true,
                    ..ItemResumo::VAZIO
                },
            },
            ItemBau {
                slot: 127,
                item: ItemResumo {
                    index: 2000,
                    qty: 5,
                    refine: 10,
                    gem_effect: 1,
                    gem_value: 3,
                    ..ItemResumo::VAZIO
                },
            },
        ],
    };
    assert_eq!(
        sessao
            .carregar_bau(cenario.conta())
            .expect("ler baú combinado"),
        esperado,
        "adaptador deve ler moeda e itens do baú em uma chamada"
    );
    for item_bau in &esperado.itens {
        assert_eq!(
            sessao
                .carregar_item_do_bau(cenario.conta(), item_bau.slot)
                .expect("ler item do baú por slot"),
            Some(*item_bau),
            "slot {} deve vir igual à leitura combinada",
            item_bau.slot
        );
    }
    assert_eq!(
        sessao
            .carregar_item_do_bau(cenario.conta(), 1)
            .expect("ler slot vazio do baú"),
        None,
        "slot ausente lê None sem consultar outros slots"
    );
    assert_eq!(
        sessao
            .carregar_moeda_do_bau(cenario.conta())
            .expect("ler só a moeda do baú"),
        987_654,
        "leitura da moeda do baú vem só de game.account_wallet"
    );

    let direto: Vec<(i16, i32, i32, i16, bool, i16, i16)> = runtime.block_on(async {
        sqlx::query_as(
            "SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value
               FROM game.vault_item
              WHERE account_id = $1
              ORDER BY slot",
        )
        .bind(cenario.account_id)
        .fetch_all(&pool)
        .await
        .expect("consulta direta do baú")
    });
    assert_eq!(
        direto,
        vec![
            (0, 402, 20, 0, false, 0, 0),
            (37, 591, 2, 4, true, 0, 0),
            (127, 2000, 5, 10, false, 1, 3),
        ],
        "linhas reais de game.vault_item"
    );

    runtime.block_on(async {
        sqlx::query("DELETE FROM game.vault_item WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("remover itens do baú");
    });
    assert_eq!(
        sessao
            .carregar_bau(cenario.conta())
            .expect("ler baú sem itens"),
        BauDeConta {
            coin: 987_654,
            itens: Vec::new(),
        },
        "carteira sem itens ainda devolve a moeda"
    );
    assert_eq!(
        sessao
            .carregar_item_do_bau(cenario.conta(), 37)
            .expect("ler slot removido"),
        None,
        "slot removido deixa de existir na leitura por slot"
    );

    runtime.block_on(async {
        sqlx::query(
            "INSERT INTO game.vault_item (account_id, slot, item_index, qty)
             VALUES ($1, 5, 700, 1)",
        )
        .bind(cenario.account_id)
        .execute(&pool)
        .await
        .expect("reinserir item do baú");
        sqlx::query("DELETE FROM game.account_wallet WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("remover carteira");
    });
    let sem_carteira = sessao
        .carregar_bau(cenario.conta())
        .expect("ler baú sem carteira");
    assert_eq!(
        sem_carteira.coin, 0,
        "carteira ausente vira moeda 0 mesmo com itens"
    );
    assert_eq!(
        sem_carteira.itens,
        vec![ItemBau {
            slot: 5,
            item: ItemResumo {
                index: 700,
                qty: 1,
                ..ItemResumo::VAZIO
            },
        }],
        "itens do baú continuam visíveis sem carteira"
    );
    assert_eq!(
        sessao
            .carregar_moeda_do_bau(cenario.conta())
            .expect("ler moeda ausente"),
        0,
        "carteira ausente vira moeda 0"
    );

    runtime.block_on(async {
        sqlx::query("DELETE FROM game.vault_item WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("remover item restante do baú");
    });
    assert_eq!(
        sessao.carregar_bau(cenario.conta()).expect("ler baú vazio"),
        BauDeConta::default(),
        "carteira e itens ausentes formam baú vazio"
    );
    runtime.block_on(limpar(&pool, &cenario));
}
