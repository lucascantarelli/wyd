#![cfg(feature = "pg")]

//! Quests oficiais e criação do Arch contra PostgreSQL 17 real.
//!
//! Usa `SessaoPostgres` como `wyd_game` e `SessoesDoCanal` para provar o fluxo
//! completo: ordem das quests, Sephirot escolhendo a classe, consumo de Pedra e
//! Sephirot, Arch na vaga 1 e recusa atômica sem criar nem consumir. Sem
//! `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` retorna sem rodar.

use std::sync::Arc;

use wyd_core::dominio::arch::{
    ErroDeArch, LugarDoItemArch, QuestArch, ITENS_QUEST_NOVO_COMECO, ITENS_QUEST_VIDA_ETERNA,
    PEDRA_DA_IMORTALIDADE, SEPHIROT_BASE,
};
use wyd_core::modelo::id::SessionId;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessoesDoCanal};
use wyd_server::dominio::canal::Canal;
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

fn preparar_mortal(
    runtime: &tokio::runtime::Runtime,
    pool: &sqlx::PgPool,
    cenario: &Cenario,
    itens: &[(i16, i16)],
) {
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character SET level = 300, tier = 'mortal', class = 0 WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(pool)
        .await
        .expect("mortal nível 300");
        for (slot, item_index) in itens {
            sqlx::query(
                "INSERT INTO game.character_item (character_id, slot, item_index, qty)
                 VALUES ($1, $2, $3, 1)",
            )
            .bind(cenario.character_id)
            .bind(slot)
            .bind(item_index)
            .execute(pool)
            .await
            .expect("item do Mortal");
        }
    });
}

fn preparar_objetivos(runtime: &tokio::runtime::Runtime, pool: &sqlx::PgPool, cenario: &Cenario) {
    runtime.block_on(async {
        for (offset, item_index) in ITENS_QUEST_VIDA_ETERNA
            .iter()
            .chain(ITENS_QUEST_NOVO_COMECO.iter())
            .enumerate()
        {
            let slot = i16::try_from(16 + offset).expect("slot da mochila");
            sqlx::query(
                "INSERT INTO game.character_item (character_id, slot, item_index, qty)
                 VALUES ($1, $2, $3, 1)",
            )
            .bind(cenario.character_id)
            .bind(slot)
            .bind(item_index)
            .execute(pool)
            .await
            .expect("objetivo da quest");
        }
    });
}

#[test]
fn mortal_vira_arch_na_vaga_1_e_consome_pedra_e_sephirot() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: arch_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    preparar_mortal(
        &runtime,
        &pool,
        &cenario,
        &[(2, PEDRA_DA_IMORTALIDADE), (5, SEPHIROT_BASE + 3)],
    );
    preparar_objetivos(&runtime, &pool, &cenario);
    let postgres = Arc::new(SessaoPostgres::abrir(&url_wyd_game(&base)).expect("wyd_game"));
    let sessao = abrir_sessao(&postgres, &cenario);
    let app = SessoesDoCanal::nova(
        Arc::clone(&postgres) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );

    let primeira = app
        .concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna)
        .expect("primeira quest");
    assert_eq!(
        primeira
            .iter()
            .map(|c| (c.lugar, c.slot, c.esperado.index, c.resultado))
            .collect::<Vec<_>>(),
        vec![
            (
                LugarDoItemArch::Mochila,
                0,
                ITENS_QUEST_VIDA_ETERNA[0],
                None
            ),
            (
                LugarDoItemArch::Mochila,
                1,
                ITENS_QUEST_VIDA_ETERNA[1],
                None
            ),
        ],
        "a transação devolve o consumo efetivado na quest"
    );
    assert_eq!(
        app.concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::QuestJaConcluida(
            QuestArch::ProcurarVidaEterna
        ))),
        "pedido repetido não marca duas vezes"
    );
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::QuestPendente(
            QuestArch::NovoComeco
        )))
    );
    app.concluir_quest_arch(sessao, QuestArch::NovoComeco)
        .expect("segunda quest");
    let gravada = app.criar_arch(sessao).expect("criar Arch");
    assert_eq!(
        gravada
            .consumo
            .iter()
            .map(|c| (c.lugar, c.slot, c.esperado.index, c.resultado))
            .collect::<Vec<_>>(),
        vec![
            (LugarDoItemArch::Equipamento, 2, PEDRA_DA_IMORTALIDADE, None,),
            (LugarDoItemArch::Equipamento, 5, SEPHIROT_BASE + 3, None,),
        ],
        "a criação devolve o consumo efetivado de Pedra e Sephirot"
    );
    let arch = gravada.arch_id;

    runtime.block_on(async {
        let linha: (i16, String, i16, String, i32, i64, Option<i64>) = sqlx::query_as(
            "SELECT slot, name, class, tier, level, exp, arch_of_id
               FROM game.character WHERE id = $1",
        )
        .bind(arch.get() as i64)
        .fetch_one(&pool)
        .await
        .expect("linha do Arch");
        assert_eq!(linha.0, 1);
        assert_eq!(linha.1, cenario.login);
        assert_eq!(linha.2, 3, "Sephirot 1763 escolhe Huntress");
        assert_eq!(linha.3, "arch");
        assert_eq!((linha.4, linha.5), (1, 0));
        assert_eq!(linha.6, Some(cenario.character_id));

        let consumidos: Vec<i16> = sqlx::query_scalar(
            "SELECT slot FROM game.character_item
              WHERE character_id = $1 AND slot IN (2, 5) ORDER BY slot",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens consumidos");
        assert!(consumidos.is_empty(), "Pedra e Sephirot somem do Mortal");

        let itens_arch: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(arch.get() as i64)
        .fetch_all(&pool)
        .await
        .expect("itens do Arch");
        assert_eq!(itens_arch, vec![(0, 31), (79, 547)]);

        let satelites: (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT
                (SELECT count(*) FROM game.character_status WHERE character_id = $1),
                (SELECT count(*) FROM game.character_scores WHERE character_id = $1),
                (SELECT count(*) FROM game.character_special WHERE character_id = $1),
                (SELECT count(*) FROM game.character_short_skill WHERE character_id = $1)",
        )
        .bind(arch.get() as i64)
        .fetch_one(&pool)
        .await
        .expect("satélites do Arch");
        assert_eq!(satelites, (1, 1, 1, 1));
        let quests: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character_quest
              WHERE character_id = $1 AND completed_at IS NOT NULL",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("quests concluídas");
        assert_eq!(quests, 2);
    });

    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::VagaOcupada))
    );
    let lista = postgres
        .listar_personagens(cenario.conta())
        .expect("lista viva");
    assert_eq!(
        lista.iter().map(|p| p.slot).collect::<Vec<_>>(),
        vec![0, 1],
        "Mortal permanece na vaga 0 e Arch ocupa a vaga 1"
    );
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn quest_devolve_o_saldo_real_gravado_para_pilha_maior_que_um() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: arch_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    preparar_mortal(&runtime, &pool, &cenario, &[]);
    preparar_objetivos(&runtime, &pool, &cenario);
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character_item SET qty = 2
              WHERE character_id = $1 AND slot = 16",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("pilha de 2 no primeiro objetivo");
    });
    let postgres = Arc::new(SessaoPostgres::abrir(&url_wyd_game(&base)).expect("wyd_game"));
    let sessao = abrir_sessao(&postgres, &cenario);
    let app = SessoesDoCanal::nova(
        Arc::clone(&postgres) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );
    let consumo = app
        .concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna)
        .expect("primeira quest");
    assert_eq!(
        (
            consumo[0].esperado.qty,
            consumo[0].resultado.map(|item| (item.index, item.qty))
        ),
        (2, Some((ITENS_QUEST_VIDA_ETERNA[0], 1))),
        "o retorno da transação traz o saldo depois do consumo"
    );
    runtime.block_on(async {
        let gravado: i32 = sqlx::query_scalar(
            "SELECT qty FROM game.character_item
              WHERE character_id = $1 AND slot = 16 AND item_index = $2",
        )
        .bind(cenario.character_id)
        .bind(ITENS_QUEST_VIDA_ETERNA[0])
        .fetch_one(&pool)
        .await
        .expect("saldo gravado");
        assert_eq!(gravado, 1);
        limpar(&pool, &cenario).await;
    });
}

#[test]
fn arch_sem_sephirot_ou_com_vaga_ocupada_nao_cria_nem_consome() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: arch_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    preparar_mortal(&runtime, &pool, &cenario, &[(2, PEDRA_DA_IMORTALIDADE)]);
    preparar_objetivos(&runtime, &pool, &cenario);
    let postgres = Arc::new(SessaoPostgres::abrir(&url_wyd_game(&base)).expect("wyd_game"));
    let sessao = abrir_sessao(&postgres, &cenario);
    let app = SessoesDoCanal::nova(
        Arc::clone(&postgres) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );
    app.concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna)
        .expect("primeira quest");
    app.concluir_quest_arch(sessao, QuestArch::NovoComeco)
        .expect("segunda quest");
    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::SephirotNaoEquipado))
    );

    runtime.block_on(async {
        let total_slot1: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character
              WHERE account_id = $1 AND slot = 1 AND deleted_at IS NULL",
        )
        .bind(cenario.account_id)
        .fetch_one(&pool)
        .await
        .expect("vaga 1");
        assert_eq!(total_slot1, 0);
        let pedra: i32 = sqlx::query_scalar(
            "SELECT item_index FROM game.character_item
              WHERE character_id = $1 AND slot = 2",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("Pedra intacta");
        assert_eq!(pedra, i32::from(PEDRA_DA_IMORTALIDADE));

        sqlx::query(
            "INSERT INTO game.character_item (character_id, slot, item_index, qty)
             VALUES ($1, 5, $2, 1)",
        )
        .bind(cenario.character_id)
        .bind(SEPHIROT_BASE + 1)
        .execute(&pool)
        .await
        .expect("Sephirot");
        let nome_ocupado = format!("o{}", &cenario.login[1..]);
        sqlx::query(
            "INSERT INTO game.character (account_id, slot, name, content_version)
             VALUES ($1, 1, $2, 1)",
        )
        .bind(cenario.account_id)
        .bind(&nome_ocupado)
        .execute(&pool)
        .await
        .expect("ocupar vaga 1");
    });

    assert_eq!(
        app.criar_arch(sessao),
        Err(ErroSessaoPersistida::Arch(ErroDeArch::VagaOcupada))
    );
    runtime.block_on(async {
        let itens: Vec<i16> = sqlx::query_scalar(
            "SELECT slot FROM game.character_item
              WHERE character_id = $1 AND slot IN (2, 5) ORDER BY slot",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens preservados");
        assert_eq!(itens, vec![2, 5]);
        let total_arch: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character WHERE tier = 'arch' AND account_id = $1",
        )
        .bind(cenario.account_id)
        .fetch_one(&pool)
        .await
        .expect("nenhum Arch");
        assert_eq!(total_arch, 0);
        limpar(&pool, &cenario).await;
    });
}
