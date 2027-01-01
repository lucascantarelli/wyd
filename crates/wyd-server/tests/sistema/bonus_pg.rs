#![cfg(feature = "pg")]

//! `_MSG_ApplyBonus` contra PostgreSQL 17 real pelo adaptador de produção.
//!
//! Prova a transação de `aplicar_bonus`: CAS e escrita de `game.character`,
//! atributos em `game.character_scores`, especiais em `game.character_special`,
//! atualização de `game.character_status.hp_max/mp_max` e rollback quando uma
//! escrita posterior viola constraint. Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`
//! retorna sem rodar.

use wyd_core::modelo::bonus::AlteracaoDeBonus;
use wyd_core::modelo::id::SessionId;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};
use super::sessao_pg::{limpar, semear, Cenario};

fn abrir_sessao(sessao: &SessaoPostgres, cenario: &Cenario) -> SessionId {
    let aberta = sessao
        .abrir_sessao(cenario.conta(), 1, 1, 7662)
        .expect("abrir sessão");
    sessao
        .selecionar_personagem(aberta.session_id, cenario.conta(), cenario.personagem())
        .expect("selecionar personagem");
    aberta.session_id
}

fn alteracao(
    score_bonus: (i32, i32),
    special_bonus: (i32, i32),
    atributos: Option<[i16; 4]>,
    especial: Option<[i32; 4]>,
    vida_max: Option<[i32; 2]>,
) -> AlteracaoDeBonus {
    AlteracaoDeBonus {
        score_bonus_expected: score_bonus.0,
        score_bonus_after: score_bonus.1,
        special_bonus_expected: special_bonus.0,
        special_bonus_after: special_bonus.1,
        atributos,
        especial,
        vida_max,
    }
}

#[test]
fn aplica_bonus_persiste_e_falha_desfaz_a_transacao() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: bonus_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character
                SET score_bonus = 1, special_bonus = 1
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("personagem de teste");
        sqlx::query(
            "UPDATE game.character_scores
                SET base_str = 6, base_int = 4, base_dex = 5, base_con = 6,
                    current_str = 6, current_int = 4, current_dex = 5, current_con = 6
              WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("atributos de teste");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao(&sessao, &cenario);

    sessao
        .aplicar_bonus(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            alteracao((1, 0), (1, 1), Some([7, 4, 5, 6]), None, None),
        )
        .expect("tipo 0 STR");
    runtime.block_on(async {
        let (score_bonus, special_bonus): (i32, i32) =
            sqlx::query_as("SELECT score_bonus, special_bonus FROM game.character WHERE id = $1")
                .bind(cenario.character_id)
                .fetch_one(&pool)
                .await
                .expect("personagem depois do tipo 0");
        assert_eq!((score_bonus, special_bonus), (0, 1));
        let atributos: (i16, i16, i16, i16) = sqlx::query_as(
            "SELECT base_str, base_int, base_dex, base_con
               FROM game.character_scores WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("atributos depois do tipo 0");
        assert_eq!(atributos, (7, 4, 5, 6));
    });

    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET score_bonus = 300 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("score_bonus 300");
    });
    sessao
        .aplicar_bonus(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            alteracao(
                (300, 200),
                (1, 1),
                Some([7, 4, 5, 106]),
                None,
                Some([400, 200]),
            ),
        )
        .expect("tipo 0 CON");
    runtime.block_on(async {
        let (score_bonus, hp_max, mp_max): (i32, i32, i32) = sqlx::query_as(
            "SELECT c.score_bonus, s.hp_max, s.mp_max
               FROM game.character c JOIN game.character_status s ON s.character_id = c.id
              WHERE c.id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("status depois do tipo 0 CON");
        assert_eq!((score_bonus, hp_max, mp_max), (200, 400, 200));
        let con: (i16, i16) = sqlx::query_as(
            "SELECT base_con, current_con FROM game.character_scores WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("Con depois do tipo 0");
        assert_eq!(con, (106, 106));
    });

    sessao
        .aplicar_bonus(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            alteracao((200, 200), (1, 0), None, Some([1, 0, 0, 0]), None),
        )
        .expect("tipo 1 especial");
    runtime.block_on(async {
        let (special_bonus, especial): (i32, i32) = sqlx::query_as(
            "SELECT c.special_bonus, sp.special_1
               FROM game.character c JOIN game.character_special sp ON sp.character_id = c.id
              WHERE c.id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("especial depois do tipo 1");
        assert_eq!((special_bonus, especial), (0, 1));
    });

    let falha = sessao.aplicar_bonus(
        sessao_id,
        cenario.conta(),
        cenario.personagem(),
        alteracao((200, 99), (0, 0), Some([-1, 4, 5, 106]), None, None),
    );
    assert!(falha.is_err(), "constraint CHECK deve recusar o atributo");
    runtime.block_on(async {
        let (score_bonus, base_str): (i32, i16) = sqlx::query_as(
            "SELECT c.score_bonus, s.base_str
               FROM game.character c JOIN game.character_scores s ON s.character_id = c.id
              WHERE c.id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("linhas depois da falha");
        assert_eq!(
            (score_bonus, base_str),
            (200, 7),
            "rollback preserva o personagem e os atributos"
        );
        let especial: i32 = sqlx::query_scalar(
            "SELECT special_1 FROM game.character_special WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("especial depois da falha");
        assert_eq!(especial, 1);
    });
    runtime.block_on(limpar(&pool, &cenario));
}
