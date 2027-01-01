#![cfg(feature = "pg")]

//! `_MSG_ApplyBonus` tipo 2 contra PostgreSQL 17 real pelo adaptador de produção.
//!
//! Prova a leitura fail-closed de `content.item_catalog`/`content.skill_catalog`
//! em `dados_de_skill_master` e a transação de `aplicar_skill`: CAS de
//! `learned_skill_mask`/`skill_bonus`/`coin`, `game.character_scores` correntes,
//! upsert de `game.character_skill` com maestria 300 e rollback quando uma
//! escrita posterior viola constraint. Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`
//! retorna sem rodar.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::ScoreResumo;
use wyd_core::modelo::skill::AlteracaoDeSkill;
use wyd_core::porta::core_repository::StoreError;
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

fn score(ac: i32, damage: i32, forca: i16, constituicao: i16) -> ScoreResumo {
    ScoreResumo {
        ac,
        damage,
        strength: forca,
        intelligence: 5,
        dexterity: 6,
        constitution: constituicao,
        ..ScoreResumo::default()
    }
}

fn alteracao(
    mask_expected: i64,
    skill_index: i16,
    depois_mask: i64,
    depois_bonus: i32,
) -> AlteracaoDeSkill {
    AlteracaoDeSkill {
        learned_skill_mask_expected: mask_expected,
        learned_skill_mask_after: depois_mask,
        skill_bonus_expected: 76,
        skill_bonus_after: depois_bonus,
        coin_expected: 0,
        coin_after: 0,
        skill_index,
        mastery: 300,
        current_score: score(11, 12, 7, 7),
    }
}

#[test]
fn skill_master_le_conteudo_e_persiste_skill_com_rollback() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: bonus_skill_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character
                SET class = 0, tier = 'mortal', level = 10, coin = 0,
                    learned_skill_mask = 0, skill_bonus = 100
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("personagem de teste");
        sqlx::query(
            "UPDATE game.character_scores
                SET base_ac = 10, base_damage = 10, base_str = 6, base_int = 4,
                    base_dex = 5, base_con = 6, current_ac = 10, current_damage = 10,
                    current_str = 6, current_int = 4, current_dex = 5, current_con = 6
              WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("scores de teste");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let lidos = sessao
        .dados_de_skill_master(5000)
        .expect("ler requisitos do content")
        .expect("linha 5000 do seed");
    assert_eq!(
        (lidos.skill_index, lidos.skill_point),
        (0, 24),
        "Detail 5000 mapeia skill 0 e custo 24 no seed"
    );
    assert_eq!(
        (lidos.req_level, lidos.req_int, lidos.req_dex, lidos.req_con),
        (0, 0, 0, 0)
    );
    assert_eq!(
        sessao.dados_de_skill_master(5102).expect("ler 5102"),
        None,
        "5102 fica fora de 5000..5095 e é fail-closed"
    );

    let sessao_id = abrir_sessao(&sessao, &cenario);
    // A alteração começa em mask 1 para provar o CAS/rollback; ajusta após o estado inicial.
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET learned_skill_mask = 1 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("mask inicial para CAS");
    });
    sessao
        .aplicar_skill(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            AlteracaoDeSkill {
                learned_skill_mask_expected: 1,
                learned_skill_mask_after: 3,
                skill_bonus_expected: 100,
                skill_bonus_after: 76,
                coin_expected: 0,
                coin_after: 0,
                skill_index: 1,
                mastery: 300,
                current_score: score(11, 12, 7, 7),
            },
        )
        .expect("persistir skill 1");
    runtime.block_on(async {
        let (mask, bonus, coin): (i64, i32, i64) = sqlx::query_as(
            "SELECT learned_skill_mask, skill_bonus, coin FROM game.character WHERE id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("personagem depois do tipo 2");
        assert_eq!((mask, bonus, coin), (3, 76, 0));
        let skill: (i16, i16) = sqlx::query_as(
            "SELECT skill_index, mastery FROM game.character_skill WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("linha de character_skill");
        assert_eq!(skill, (1, 300));
        let score_db: (i32, i32, i16, i16) = sqlx::query_as(
            "SELECT current_ac, current_damage, current_str, current_con
               FROM game.character_scores WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("score corrente");
        assert_eq!(score_db, (11, 12, 7, 7));
    });

    let erro = sessao
        .aplicar_skill(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            alteracao(3, 248, 7, 50),
        )
        .expect_err("skill 248 viola ck_character_skill_indice");
    assert!(
        matches!(erro, StoreError::InvariantViolation(_)),
        "erro do banco: {erro:?}"
    );
    runtime.block_on(async {
        let (mask, bonus, coin): (i64, i32, i64) = sqlx::query_as(
            "SELECT learned_skill_mask, skill_bonus, coin FROM game.character WHERE id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("personagem depois do rollback");
        assert_eq!(
            (mask, bonus, coin),
            (3, 76, 0),
            "rollback preserva máscara, pontos e ouro"
        );
        let score_db: (i32, i32, i16, i16) = sqlx::query_as(
            "SELECT current_ac, current_damage, current_str, current_con
               FROM game.character_scores WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("score depois do rollback");
        assert_eq!(score_db, (11, 12, 7, 7), "rollback preserva o score");
    });
    let erro = sessao
        .aplicar_skill(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            alteracao(1, 2, 7, 50),
        )
        .expect_err("CAS divergente");
    assert_eq!(erro, StoreError::VersionConflict);
    runtime.block_on(limpar(&pool, &cenario));
}
