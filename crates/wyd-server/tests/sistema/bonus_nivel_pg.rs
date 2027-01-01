#![cfg(feature = "pg")]

//! Bônus de nível Mortal (`game.character` e `game.character_scores`) gravado na
//! mesma transação de `SaveCharacterReward`, com CAS e rollback contra PostgreSQL 17.
//!
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` retorna sem rodar.

use wyd_core::modelo::recompensa::{BonusDeNivel, CharacterRewardSave};
use wyd_core::porta::core_repository::StoreError;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};
use super::sessao_pg::{semear, Cenario};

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

fn recompensa(level_expected: i32, level_after: i32, bonus: BonusDeNivel) -> CharacterRewardSave {
    CharacterRewardSave {
        exp_expected: 0,
        exp_after: 0,
        level_expected,
        level_after,
        coin_expected: 0,
        coin_after: 0,
        items: Vec::new(),
        equip: None,
        chaos: None,
        bonus_de_nivel: Some(bonus),
    }
}

fn bonus(score_expected: i32, base_ac_expected: i32) -> BonusDeNivel {
    BonusDeNivel {
        score_bonus_expected: score_expected,
        score_bonus_after: 5,
        special_bonus_expected: 0,
        special_bonus_after: 2,
        skill_bonus_expected: 0,
        skill_bonus_after: 3,
        base_ac_expected,
        base_ac_after: 5,
        current_ac_expected: base_ac_expected,
        current_ac_after: 5,
    }
}

#[test]
fn recompensa_grava_bonus_e_ac_e_faz_rollback_em_cas_divergente() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: bonus_nivel_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character
                SET class = 0, level = 1, exp = 0, coin = 0,
                    score_bonus = 0, special_bonus = 0, skill_bonus = 0
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("personagem nível 1 sem bônus");
        sqlx::query(
            "UPDATE game.character_scores SET base_ac = 4, current_ac = 4 WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("AC inicial 4");
    });

    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    sessao
        .salvar_recompensa(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            recompensa(1, 2, bonus(0, 4)),
        )
        .expect("recompensa 1 -> 2 com bônus");

    runtime.block_on(async {
        let (score, special, skill): (i32, i32, i32) = sqlx::query_as(
            "SELECT score_bonus, special_bonus, skill_bonus FROM game.character WHERE id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("bônus gravado");
        let (base_ac, current_ac): (i32, i32) = sqlx::query_as(
            "SELECT base_ac, current_ac FROM game.character_scores WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("AC gravado");
        assert_eq!((score, special, skill), (5, 2, 3));
        assert_eq!((base_ac, current_ac), (5, 5));
    });

    let erro = sessao
        .salvar_recompensa(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            recompensa(2, 3, bonus(0, 0)),
        )
        .expect_err("score_bonus esperado divergente");
    assert_eq!(erro, StoreError::VersionConflict);

    let erro = sessao
        .salvar_recompensa(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            recompensa(
                2,
                3,
                BonusDeNivel {
                    score_bonus_after: 8,
                    special_bonus_after: 4,
                    skill_bonus_after: 6,
                    ..bonus(5, 0)
                },
            ),
        )
        .expect_err("AC esperado divergente após atualizar o bônus");
    assert_eq!(erro, StoreError::VersionConflict);

    runtime.block_on(async {
        let (level, score): (i32, i32) =
            sqlx::query_as("SELECT level, score_bonus FROM game.character WHERE id = $1")
                .bind(cenario.character_id)
                .fetch_one(&pool)
                .await
                .expect("personagem intacto");
        let (base_ac, current_ac): (i32, i32) = sqlx::query_as(
            "SELECT base_ac, current_ac FROM game.character_scores WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("AC intacto");
        assert_eq!((level, score), (2, 5), "rollback preserva nível e bônus");
        assert_eq!((base_ac, current_ac), (5, 5), "rollback preserva AC");
    });
}
