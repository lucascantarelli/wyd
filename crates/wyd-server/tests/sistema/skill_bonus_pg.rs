#![cfg(feature = "pg")]

//! Derivação e sincronização de `skill_bonus` via `SessaoPostgres` contra PostgreSQL 17.
//!
//! Prova a soma de `content.skill_catalog.skill_point` das linhas de
//! `game.character_skill`, a fórmula Mortal/Arch, a gravação condicional do
//! derivado em `game.character.skill_bonus` para o CAS de `ApplyBonus` e level-up
//! e a preservação do persistido quando falta catálogo. Sem
//! `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` retorna sem rodar.

use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::dominio::nivel::decidir_bonus_de_nivel;
use wyd_server::dominio::skill_master::aplicar_aprendizado;
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};
use super::sessao_pg::{limpar, semear, Cenario};

fn abrir_sessao(sessao: &SessaoPostgres, cenario: &Cenario) -> wyd_core::modelo::id::SessionId {
    let aberta = sessao
        .abrir_sessao(cenario.conta(), 1, 1, 7662)
        .expect("abrir sessão");
    sessao
        .selecionar_personagem(aberta.session_id, cenario.conta(), cenario.personagem())
        .expect("selecionar personagem");
    aberta.session_id
}

fn skill_bonus_gravado(
    runtime: &tokio::runtime::Runtime,
    pool: &sqlx::PgPool,
    character_id: i64,
) -> i32 {
    runtime.block_on(async {
        sqlx::query_scalar("SELECT skill_bonus FROM game.character WHERE id = $1")
            .bind(character_id)
            .fetch_one(pool)
            .await
            .expect("skill_bonus persistido")
    })
}

fn listar_skill_bonus(sessao: &SessaoPostgres, cenario: &Cenario) -> i32 {
    let lista = sessao
        .listar_personagens(cenario.conta())
        .expect("listar personagens");
    assert_eq!(lista.len(), 1);
    lista[0].skill_bonus
}

#[test]
fn listar_deriva_e_sincroniza_skill_bonus_de_mortal_e_arch() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: skill_bonus_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character
                SET class = 0, tier = 'mortal', level = 400, skill_bonus = 1
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("personagem mortal nível 400");
        sqlx::query(
            "INSERT INTO game.character_skill (character_id, skill_index, mastery)
             SELECT $1, idx.skill_index, 300::SMALLINT
               FROM unnest(ARRAY[97, 98, 99, 100, 101, 102, 241]) AS idx(skill_index)
             ON CONFLICT (character_id, skill_index) DO UPDATE SET mastery = EXCLUDED.mastery",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("Sephira aprendidas");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    assert_eq!(
        listar_skill_bonus(&sessao, &cenario),
        897,
        "Mortal 400 com 500 de Sephira"
    );
    assert_eq!(
        skill_bonus_gravado(&runtime, &pool, cenario.character_id),
        897,
        "leitura sincroniza o derivado no banco"
    );
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET tier = 'arch' WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("tier arch");
    });
    assert_eq!(
        listar_skill_bonus(&sessao, &cenario),
        1009,
        "Arch 400 com 500 de Sephira"
    );
    assert_eq!(
        skill_bonus_gravado(&runtime, &pool, cenario.character_id),
        1009
    );
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.character_skill WHERE character_id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("remover skills");
    });
    assert_eq!(
        listar_skill_bonus(&sessao, &cenario),
        1509,
        "Arch 400 sem skills"
    );
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET tier = 'mortal' WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("tier mortal");
    });
    assert_eq!(
        listar_skill_bonus(&sessao, &cenario),
        1397,
        "Mortal 400 sem skills"
    );
    assert_eq!(
        skill_bonus_gravado(&runtime, &pool, cenario.character_id),
        1397
    );
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn catalogo_ausente_preserva_skill_bonus_persistido() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: skill_bonus_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        let ausente: i16 = sqlx::query_scalar(
            "SELECT idx::smallint
               FROM generate_series(0, 247) AS idx
              WHERE NOT EXISTS (
                    SELECT 1 FROM content.skill_catalog s WHERE s.skill_index = idx
              )
              LIMIT 1",
        )
        .fetch_one(&pool)
        .await
        .expect("índice fora do catálogo do seed");
        sqlx::query(
            "UPDATE game.character
                SET class = 0, tier = 'mortal', level = 10, skill_bonus = 55
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("personagem com valor persistido");
        sqlx::query(
            "INSERT INTO game.character_skill (character_id, skill_index, mastery)
             VALUES ($1, $2, 300)",
        )
        .bind(cenario.character_id)
        .bind(ausente)
        .execute(&pool)
        .await
        .expect("skill sem catálogo");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    assert_eq!(
        listar_skill_bonus(&sessao, &cenario),
        55,
        "catálogo ausente preserva o persistido"
    );
    assert_eq!(
        skill_bonus_gravado(&runtime, &pool, cenario.character_id),
        55,
        "leitura não grava sem custo completo"
    );
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn personagem_com_skill_bonus_antigo_aprende_skill_e_sobe_de_nivel() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: skill_bonus_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character
                SET class = 0, tier = 'mortal', level = 10, coin = 0,
                    learned_skill_mask = 0, skill_bonus = 1
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("personagem com valor antigo");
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
    let lista = sessao
        .listar_personagens(cenario.conta())
        .expect("listar personagem antigo");
    assert_eq!(
        lista[0].skill_bonus, 27,
        "nível 10 Mortal sem skills deriva 27"
    );
    assert_eq!(
        skill_bonus_gravado(&runtime, &pool, cenario.character_id),
        27,
        "leitura substitui o valor antigo"
    );
    let sessao_id = abrir_sessao(&sessao, &cenario);
    let dados = sessao
        .dados_de_skill_master(5000)
        .expect("ler requisitos do content")
        .expect("linha 5000 do seed");
    let proposta = aplicar_aprendizado(&lista[0], 5000, Some(&dados)).expect("aprender skill 0");
    assert_eq!(
        (
            proposta.alteracao.skill_bonus_expected,
            proposta.alteracao.skill_bonus_after
        ),
        (27, 3)
    );
    let depois = proposta.depois;
    sessao
        .aplicar_skill(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            proposta.alteracao,
        )
        .expect("CAS de skill com valor antigo sincronizado");
    runtime.block_on(async {
        let (mask, bonus): (i64, i32) = sqlx::query_as(
            "SELECT learned_skill_mask, skill_bonus FROM game.character WHERE id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("personagem depois de aprender");
        assert_eq!((mask, bonus), (1, 3));
        let skill: (i16, i16) = sqlx::query_as(
            "SELECT skill_index, mastery FROM game.character_skill WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("skill persistida");
        assert_eq!(skill, (0, 300));
    });
    let plano_nivel = decidir_bonus_de_nivel(&depois, 11).expect("Mortal 10 -> 11");
    assert_eq!(
        (
            plano_nivel.bonus.skill_bonus_expected,
            plano_nivel.bonus.skill_bonus_after
        ),
        (3, 6)
    );
    sessao
        .salvar_recompensa(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            CharacterRewardSave {
                exp_expected: 0,
                exp_after: 0,
                level_expected: 10,
                level_after: 11,
                coin_expected: 0,
                coin_after: 0,
                items: Vec::new(),
                equip: None,
                chaos: None,
                bonus_de_nivel: Some(plano_nivel.bonus),
            },
        )
        .expect("CAS de nível com valor antigo sincronizado");
    runtime.block_on(async {
        let (level, bonus): (i32, i32) =
            sqlx::query_as("SELECT level, skill_bonus FROM game.character WHERE id = $1")
                .bind(cenario.character_id)
                .fetch_one(&pool)
                .await
                .expect("personagem depois de subir");
        assert_eq!((level, bonus), (11, 6));
    });
    assert_eq!(
        listar_skill_bonus(&sessao, &cenario),
        6,
        "derivado acompanha o nível"
    );
    runtime.block_on(limpar(&pool, &cenario));
}
