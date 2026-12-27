#![cfg(feature = "pg")]

//! Quest do Campo de Treinamento contra PostgreSQL 17 real (`--features pg`).
//!
//! Usa o adaptador de produção (`SessaoPostgres` como `wyd_game`) e os casos de
//! uso do `wyd-core` para provar o CAS de `game.character_quest`, as mudanças
//! de `game.character_item` (entrega, refino, consumo do emblema), a versão do
//! personagem, o conflito de etapa/item e a atomicidade. Sem
//! `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` o teste retorna sem rodar.

use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::dominio::quest::Progresso;
use wyd_server::porta::quest::{AlteracaoDeItem, AlteracaoDeQuest};
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};
use super::sessao_pg::{limpar, semear, Cenario};

fn item(index: i16, qty: i32) -> ItemResumo {
    ItemResumo {
        index,
        qty,
        ..ItemResumo::VAZIO
    }
}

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

fn alteracao(esperada: u8, resultante: u8, itens: Vec<AlteracaoDeItem>) -> AlteracaoDeQuest {
    AlteracaoDeQuest {
        etapa_esperada: esperada,
        etapa_resultante: resultante,
        itens,
    }
}

#[test]
fn quest_persiste_etapas_itens_e_cas_no_postgres() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: quest no PostgreSQL não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET tier = 'mortal', level = 10 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("personagem mortal");
        sqlx::query(
            "INSERT INTO game.character_item
                    (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value)
             VALUES ($1, 18, 451, 1, 0, false, 0, 0),
                    ($1, 19, 452, 1, 0, false, 0, 0),
                    ($1, 20, 453, 1, 0, false, 0, 0),
                    ($1, 21, 524, 1, 0, false, 0, 0)",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("chaves da quest");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let conta = cenario.conta();
    let personagem = cenario.personagem();

    let inicial = sessao.estado_da_quest(personagem).expect("estado inicial");
    assert_eq!(inicial.progresso, Progresso::INICIAL);
    assert!(inicial.mortal);

    let etapa1 = alteracao(
        0,
        1,
        vec![AlteracaoDeItem {
            slot: 16,
            item_esperado: None,
            item_resultante: Some(item(682, 20)),
        }],
    );
    sessao
        .aplicar_quest(sessao_id, conta, personagem, etapa1.clone())
        .expect("etapa 1");
    let gravado: (i16, i32, bool, bool, i64) = runtime.block_on(async {
        sqlx::query_as(
            "SELECT q.step, q.progress, (q.completed_at IS NOT NULL), q.started_at IS NOT NULL, c.version
               FROM game.character_quest q
               JOIN game.character c ON c.id = q.character_id
              WHERE q.character_id = $1 AND q.quest_code = 'campo_de_treinamento'",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("linha da quest")
    });
    assert_eq!(gravado, (1, 1, false, true, 1));
    let itens: Vec<(i32, i32)> = runtime.block_on(async {
        sqlx::query_as(
            "SELECT item_index, qty FROM game.character_item
              WHERE character_id = $1 AND slot IN (16, 18)
              ORDER BY slot",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens")
    });
    assert_eq!(itens, vec![(682, 20), (451, 1)]);
    assert_eq!(
        sessao
            .estado_da_quest(personagem)
            .expect("estado 1")
            .progresso,
        Progresso::de_etapas(1).expect("progresso")
    );
    let conflito = sessao
        .aplicar_quest(sessao_id, conta, personagem, etapa1.clone())
        .expect_err("etapa 1 repetida");
    assert_eq!(conflito, StoreError::VersionConflict);

    let etapa2_errada = alteracao(
        1,
        2,
        vec![AlteracaoDeItem {
            slot: 18,
            item_esperado: Some(item(999, 1)),
            item_resultante: None,
        }],
    );
    let erro = sessao
        .aplicar_quest(sessao_id, conta, personagem, etapa2_errada)
        .expect_err("item divergente");
    assert_eq!(erro, StoreError::VersionConflict);
    let passo: i16 = runtime.block_on(async {
        sqlx::query_scalar(
            "SELECT step FROM game.character_quest
              WHERE character_id = $1 AND quest_code = 'campo_de_treinamento'",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("etapa intacta")
    });
    assert_eq!(passo, 1, "conflito de item desfaz a etapa");
    sessao
        .aplicar_quest(sessao_id, conta, personagem, alteracao(1, 2, Vec::new()))
        .expect("etapa 2");

    runtime.block_on(async {
        sqlx::query(
            "INSERT INTO game.character_item
                    (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value)
             VALUES ($1, 1, 20, 1, 0, false, 0, 0)",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("armadura");
    });
    let refinada = ItemResumo {
        refine: 3,
        ..item(20, 1)
    };
    let etapa3 = alteracao(
        2,
        3,
        vec![AlteracaoDeItem {
            slot: 1,
            item_esperado: Some(item(20, 1)),
            item_resultante: Some(refinada),
        }],
    );
    sessao
        .aplicar_quest(sessao_id, conta, personagem, etapa3)
        .expect("etapa 3");
    let refino: i16 = runtime.block_on(async {
        sqlx::query_scalar(
            "SELECT refine FROM game.character_item WHERE character_id = $1 AND slot = 1",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("refino persistido")
    });
    assert_eq!(refino, 3);

    let etapa4 = alteracao(
        3,
        4,
        vec![
            AlteracaoDeItem {
                slot: 21,
                item_esperado: Some(item(524, 1)),
                item_resultante: None,
            },
            AlteracaoDeItem {
                slot: 17,
                item_esperado: None,
                item_resultante: Some(item(481, 1)),
            },
        ],
    );
    sessao
        .aplicar_quest(sessao_id, conta, personagem, etapa4)
        .expect("etapa 4");
    let fim: (i16, i32, bool, i64) = runtime.block_on(async {
        sqlx::query_as(
            "SELECT q.step, q.progress, (q.completed_at IS NOT NULL), c.version
               FROM game.character_quest q
               JOIN game.character c ON c.id = q.character_id
              WHERE q.character_id = $1 AND q.quest_code = 'campo_de_treinamento'",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("quest concluída")
    });
    assert_eq!(fim, (4, 1, true, 4));
    let itens_finais: Vec<(i16, i32)> = runtime.block_on(async {
        sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens finais")
    });
    assert_eq!(
        itens_finais,
        vec![
            (1, 20),
            (16, 682),
            (17, 481),
            (18, 451),
            (19, 452),
            (20, 453)
        ],
        "emblema 524 consumido; chaves 451-453 preservadas"
    );
    assert_eq!(
        sessao
            .estado_da_quest(personagem)
            .expect("estado final")
            .progresso
            .etapas(),
        4
    );
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.character_quest WHERE character_id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("limpar quest");
        sqlx::query("DELETE FROM game.character_item WHERE character_id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("limpar itens");
    });
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn quest_le_linha_existente_e_recusa_conflito_de_etapa() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: leitura da quest no PostgreSQL não executada");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET tier = 'mortal', level = 10 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("personagem mortal");
        sqlx::query(
            "INSERT INTO game.character_quest
                    (character_id, quest_code, step, progress, completed_at)
             VALUES ($1, 'campo_de_treinamento', 2, 1, NULL)",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("linha existente da quest");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let lido = sessao
        .estado_da_quest(cenario.personagem())
        .expect("ler linha existente");
    assert_eq!(lido.progresso.etapas(), 2);
    assert!(lido.mortal);
    let antes: (i16, i32, bool, i64) = runtime.block_on(async {
        sqlx::query_as(
            "SELECT q.step, q.progress, (q.completed_at IS NOT NULL), c.version
               FROM game.character_quest q
               JOIN game.character c ON c.id = q.character_id
              WHERE q.character_id = $1 AND q.quest_code = 'campo_de_treinamento'",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("estado antes do conflito")
    });
    assert_eq!(antes, (2, 1, false, 0));
    let conflito = sessao
        .aplicar_quest(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            alteracao(1, 2, Vec::new()),
        )
        .expect_err("etapa esperada divergente");
    assert_eq!(conflito, StoreError::VersionConflict);
    let depois: (i16, i32, bool, i64) = runtime.block_on(async {
        sqlx::query_as(
            "SELECT q.step, q.progress, (q.completed_at IS NOT NULL), c.version
               FROM game.character_quest q
               JOIN game.character c ON c.id = q.character_id
              WHERE q.character_id = $1 AND q.quest_code = 'campo_de_treinamento'",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("estado depois do conflito")
    });
    assert_eq!(
        depois, antes,
        "conflito de etapa não grava nem incrementa version"
    );
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character_quest SET progress = 0
              WHERE character_id = $1 AND quest_code = 'campo_de_treinamento'",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("progresso inválido");
    });
    assert_eq!(
        sessao
            .estado_da_quest(cenario.personagem())
            .expect_err("progresso divergente"),
        StoreError::InvariantViolation(InvariantViolation::Other)
    );
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character_quest SET progress = 1, completed_at = now()
              WHERE character_id = $1 AND quest_code = 'campo_de_treinamento'",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("conclusão antecipada");
    });
    assert_eq!(
        sessao
            .estado_da_quest(cenario.personagem())
            .expect_err("conclusão antecipada"),
        StoreError::InvariantViolation(InvariantViolation::Other)
    );
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.character_quest WHERE character_id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("limpar quest");
    });
    runtime.block_on(limpar(&pool, &cenario));
}
