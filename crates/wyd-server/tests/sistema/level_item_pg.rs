#![cfg(feature = "pg")]

//! Prêmios de nível (`content.level_item`) entregues pelo save de recompensa contra PostgreSQL 17.
//!
//! Usa o adaptador de produção (`SessaoPostgres` como `wyd_game`) e prova a entrega no primeiro
//! slot livre da mochila (16–79), a reivindicação única em `game.level_item_claim`, a seleção por
//! classe/build, o fallback para `ops.delivery_queue` com a mochila cheia e a repetição do save
//! sem duplicar item nem fila. Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` retorna sem rodar.

use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};
use super::sessao_pg::{limpar, semear, Cenario};

type LinhaDaFila = (String, i32, i32, String, Option<i64>, Option<i64>);

fn abrir_sessao_selecionada(
    sessao: &SessaoPostgres,
    cenario: &Cenario,
) -> wyd_core::modelo::id::SessionId {
    let aberta = sessao
        .abrir_sessao(cenario.conta(), 1, 1, 7662)
        .expect("abrir sessão");
    sessao
        .selecionar_personagem(aberta.session_id, cenario.conta(), cenario.personagem())
        .expect("selecionar personagem");
    aberta.session_id
}

fn recompensa(level_expected: i32, level_after: i32) -> CharacterRewardSave {
    CharacterRewardSave {
        exp_expected: 0,
        exp_after: 100,
        level_expected,
        level_after,
        coin_expected: 0,
        coin_after: 0,
        items: Vec::new(),
        equip: None,
        chaos: None,
        bonus_de_nivel: None,
    }
}

#[test]
fn level_up_entrega_item_na_mochila_e_repeticao_nao_duplica() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: level_item_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character SET class = 0, level = 28, exp = 0, coin = 0 WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("personagem nível 28");
        sqlx::query(
            "UPDATE game.character_scores
                SET base_str = 10, base_int = 5, base_dex = 1,
                    current_str = 10, current_int = 5, current_dex = 1
              WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("build STR");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let save = recompensa(28, 29);
    sessao
        .salvar_recompensa(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            save.clone(),
        )
        .expect("level-up 28 -> 29");

    runtime.block_on(async {
        let itens: Vec<(i16, i32, i32, i16, bool, i16, i16)> = sqlx::query_as(
            "SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value
               FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens da mochila");
        assert_eq!(
            itens,
            vec![(16, 1147, 1, 3, false, 0, 0)],
            "primeiro slot da mochila com o refino +3 de extras"
        );

        let claims: Vec<i16> = sqlx::query_scalar(
            "SELECT level_item_id FROM game.level_item_claim
              WHERE character_id = $1 ORDER BY level_item_id",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("claims de nível");
        assert_eq!(claims, vec![1], "linha de nível 29 do TransKnight");

        let fila: i64 =
            sqlx::query_scalar("SELECT count(*) FROM ops.delivery_queue WHERE character_id = $1")
                .bind(cenario.character_id)
                .fetch_one(&pool)
                .await
                .expect("fila");
        assert_eq!(fila, 0);

        sqlx::query("UPDATE game.character SET level = 28, exp = 0, coin = 0 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("voltar o CAS para repetir o save");
    });
    sessao
        .salvar_recompensa(sessao_id, cenario.conta(), cenario.personagem(), save)
        .expect("repetição do save");

    runtime.block_on(async {
        let itens: i64 =
            sqlx::query_scalar("SELECT count(*) FROM game.character_item WHERE character_id = $1")
                .bind(cenario.character_id)
                .fetch_one(&pool)
                .await
                .expect("itens após repetição");
        assert_eq!(itens, 1, "a reivindicação impede item duplicado");
        let claims: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.level_item_claim WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("claims após repetição");
        assert_eq!(claims, 1);
        sqlx::query("DELETE FROM ops.delivery_queue WHERE character_id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("limpar fila");
        limpar(&pool, &cenario).await;
    });
}

#[test]
fn level_up_multiplo_entrega_um_item_por_nivel_atravessado() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: level_item_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character SET class = 0, level = 28, exp = 0, coin = 0 WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("personagem nível 28");
        sqlx::query(
            "UPDATE game.character_scores
                SET base_str = 10, base_int = 5, base_dex = 1
              WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("build STR");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    sessao
        .salvar_recompensa(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            recompensa(28, 34),
        )
        .expect("level-up 28 -> 34");

    runtime.block_on(async {
        let itens: Vec<(i16, i32, i32, i16)> = sqlx::query_as(
            "SELECT slot, item_index, qty, refine FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens da mochila");
        assert_eq!(itens, vec![(16, 1147, 1, 3), (17, 1159, 1, 3)]);
        let claims: Vec<i16> = sqlx::query_scalar(
            "SELECT level_item_id FROM game.level_item_claim
              WHERE character_id = $1 ORDER BY level_item_id",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("claims de nível");
        assert_eq!(claims, vec![1, 2], "níveis 29 e 34 atravessados");
        sqlx::query("DELETE FROM ops.delivery_queue WHERE character_id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("limpar fila");
        limpar(&pool, &cenario).await;
    });
}

#[test]
fn level_up_com_mochila_cheia_escolhe_build_e_enfileira_uma_vez() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: level_item_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character SET class = 0, level = 153, exp = 0, coin = 0 WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("personagem nível 153");
        sqlx::query(
            "UPDATE game.character_scores
                SET base_str = 10, base_int = 100, base_dex = 5
              WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("build INT");
        sqlx::query(
            "INSERT INTO game.character_item (character_id, slot, item_index, qty)
             SELECT $1, s, 1, 1 FROM generate_series(16, 79) AS s",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("encher a mochila");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let save = recompensa(153, 154);
    sessao
        .salvar_recompensa(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            save.clone(),
        )
        .expect("level-up 153 -> 154 com mochila cheia");

    runtime.block_on(async {
        let sobrando: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character_item
              WHERE character_id = $1 AND item_index = 854",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("item do prêmio");
        assert_eq!(sobrando, 0, "a mochila cheia não recebe item");
        let claims: Vec<i16> = sqlx::query_scalar(
            "SELECT level_item_id FROM game.level_item_claim
              WHERE character_id = $1 ORDER BY level_item_id",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("claims de nível");
        assert_eq!(claims, vec![34], "linha INT do nível 154 (item 854)");
        let fila: Vec<LinhaDaFila> = sqlx::query_as(
            "SELECT kind, item_index, qty, status, account_id, character_id
               FROM ops.delivery_queue
              WHERE character_id = $1 ORDER BY id",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("fila de entrega");
        assert_eq!(
            fila,
            vec![(
                String::from("item"),
                854,
                1,
                String::from("pending"),
                Some(cenario.account_id),
                Some(cenario.character_id),
            )]
        );
        sqlx::query("UPDATE game.character SET level = 153, exp = 0, coin = 0 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("voltar o CAS para repetir o save");
    });
    sessao
        .salvar_recompensa(sessao_id, cenario.conta(), cenario.personagem(), save)
        .expect("repetição do save com fila");

    runtime.block_on(async {
        let fila: i64 =
            sqlx::query_scalar("SELECT count(*) FROM ops.delivery_queue WHERE character_id = $1")
                .bind(cenario.character_id)
                .fetch_one(&pool)
                .await
                .expect("fila após repetição");
        assert_eq!(fila, 1, "a reivindicação impede enfileirar de novo");
        let claims: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.level_item_claim WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("claims após repetição");
        assert_eq!(claims, 1);
        sqlx::query("DELETE FROM ops.delivery_queue WHERE character_id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("limpar fila");
        limpar(&pool, &cenario).await;
    });
}
