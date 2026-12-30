#![cfg(feature = "pg")]

//! Testes PostgreSQL extras do fluxo Mortal→Arch: rollback forçado, vaga 1
//! soft-deletada e concorrência na criação.

use std::sync::{Arc, Barrier};

use wyd_core::dominio::arch::{
    ErroDeArch, QuestArch, ITENS_QUEST_NOVO_COMECO, ITENS_QUEST_VIDA_ETERNA, PEDRA_DA_IMORTALIDADE,
    SEPHIROT_BASE,
};
use wyd_core::modelo::id::SessionId;
use wyd_core::porta::core_repository::StoreError;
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

struct FalhaDeArch<'a> {
    runtime: &'a tokio::runtime::Runtime,
    setup: sqlx::PgPool,
}

impl Drop for FalhaDeArch<'_> {
    fn drop(&mut self) {
        self.runtime.block_on(async {
            sqlx::query("DROP TRIGGER IF EXISTS trg_arch_falha_commit ON game.character")
                .execute(&self.setup)
                .await
                .expect("remover gatilho do Arch");
            sqlx::query("DROP FUNCTION IF EXISTS public.arch_falha_commit()")
                .execute(&self.setup)
                .await
                .expect("remover função do Arch");
        });
    }
}

fn instalar_falha_de_arch<'a>(
    runtime: &'a tokio::runtime::Runtime,
    setup: &sqlx::PgPool,
    mortal: i64,
) -> FalhaDeArch<'a> {
    runtime.block_on(async {
        // `mortal` vem do banco como i64; o corpo da função só interpola esse inteiro.
        let funcao = format!(
            "CREATE OR REPLACE FUNCTION public.arch_falha_commit() RETURNS trigger
             LANGUAGE plpgsql AS $$
             BEGIN
               IF OLD.id = {mortal} THEN
                 RAISE EXCEPTION 'falha simulada depois da escrita do Arch';
               END IF;
               RETURN NEW;
             END $$"
        );
        sqlx::raw_sql(sqlx::AssertSqlSafe(funcao))
            .execute(setup)
            .await
            .expect("função do gatilho do Arch");
        sqlx::query(
            "CREATE TRIGGER trg_arch_falha_commit
             BEFORE UPDATE OF version ON game.character
             FOR EACH ROW EXECUTE FUNCTION public.arch_falha_commit()",
        )
        .execute(setup)
        .await
        .expect("gatilho do Arch");
    });
    FalhaDeArch {
        runtime,
        setup: setup.clone(),
    }
}

fn concluir_quests(app: &SessoesDoCanal, sessao: SessionId) {
    app.concluir_quest_arch(sessao, QuestArch::ProcurarVidaEterna)
        .expect("primeira quest");
    app.concluir_quest_arch(sessao, QuestArch::NovoComeco)
        .expect("segunda quest");
}

#[test]
fn falha_depois_de_inserir_arch_desfaz_tudo() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: arch_extra_pg não executado");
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
    let postgres = Arc::new(SessaoPostgres::abrir(&url_wyd_game(&base)).expect("wyd_game"));
    let sessao = abrir_sessao(&postgres, &cenario);
    let app = SessoesDoCanal::nova(
        Arc::clone(&postgres) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );
    concluir_quests(&app, sessao);
    let versao_antes: i64 = runtime.block_on(async {
        sqlx::query_scalar("SELECT version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&pool)
            .await
            .expect("versão do Mortal")
    });
    let _falha = instalar_falha_de_arch(&runtime, &pool, cenario.character_id);
    assert!(
        app.criar_arch(sessao).is_err(),
        "falha no update do Mortal aborta a criação"
    );
    runtime.block_on(async {
        let archs: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character
              WHERE account_id = $1 AND slot = 1",
        )
        .bind(cenario.account_id)
        .fetch_one(&pool)
        .await
        .expect("contagem de Arch");
        assert_eq!(archs, 0, "linha do Arch desfeita por completo");
        let satelites: (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT
                (SELECT count(*) FROM game.character_status s
                   JOIN game.character c ON c.id = s.character_id
                  WHERE c.account_id = $1 AND c.slot = 1),
                (SELECT count(*) FROM game.character_scores s
                   JOIN game.character c ON c.id = s.character_id
                  WHERE c.account_id = $1 AND c.slot = 1),
                (SELECT count(*) FROM game.character_special s
                   JOIN game.character c ON c.id = s.character_id
                  WHERE c.account_id = $1 AND c.slot = 1),
                (SELECT count(*) FROM game.character_short_skill s
                   JOIN game.character c ON c.id = s.character_id
                  WHERE c.account_id = $1 AND c.slot = 1)",
        )
        .bind(cenario.account_id)
        .fetch_one(&pool)
        .await
        .expect("satélites do Arch");
        assert_eq!(satelites, (0, 0, 0, 0), "satélites desfeitos");
        let itens: Vec<i16> = sqlx::query_scalar(
            "SELECT slot FROM game.character_item
              WHERE character_id = $1 AND slot IN (2, 5) ORDER BY slot",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("Pedra e Sephirot");
        assert_eq!(itens, vec![2, 5], "Pedra e Sephirot preservados");
        let versao_depois: i64 =
            sqlx::query_scalar("SELECT version FROM game.character WHERE id = $1")
                .bind(cenario.character_id)
                .fetch_one(&pool)
                .await
                .expect("versão do Mortal depois");
        assert_eq!(versao_depois, versao_antes, "Mortal intacto no rollback");
        limpar(&pool, &cenario).await;
    });
}

#[test]
fn vaga_1_soft_deletada_libera_criacao_do_arch() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: arch_extra_pg não executado");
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
    runtime.block_on(async {
        sqlx::query(
            "INSERT INTO game.character
                (account_id, slot, name, content_version, deleted_at)
             VALUES ($1, 1, 'Arquivado', 1, now())",
        )
        .bind(cenario.account_id)
        .execute(&pool)
        .await
        .expect("vaga 1 soft-deletada");
    });
    let postgres = Arc::new(SessaoPostgres::abrir(&url_wyd_game(&base)).expect("wyd_game"));
    let sessao = abrir_sessao(&postgres, &cenario);
    let app = SessoesDoCanal::nova(
        Arc::clone(&postgres) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );
    concluir_quests(&app, sessao);
    let gravada = app.criar_arch(sessao).expect("vaga soft-deletada livre");
    let arch = gravada.arch_id;
    runtime.block_on(async {
        let vivos: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character
              WHERE account_id = $1 AND slot = 1 AND deleted_at IS NULL",
        )
        .bind(cenario.account_id)
        .fetch_one(&pool)
        .await
        .expect("vaga 1 viva");
        assert_eq!(vivos, 1);
        let vivo: i64 = sqlx::query_scalar(
            "SELECT id FROM game.character
              WHERE account_id = $1 AND slot = 1 AND deleted_at IS NULL",
        )
        .bind(cenario.account_id)
        .fetch_one(&pool)
        .await
        .expect("id do Arch");
        assert_eq!(vivo, arch.get() as i64);
        limpar(&pool, &cenario).await;
    });
}

#[test]
fn pedidos_concorrentes_de_criacao_geram_um_unico_arch() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: arch_extra_pg não executado");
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
    let postgres = Arc::new(SessaoPostgres::abrir(&url_wyd_game(&base)).expect("wyd_game"));
    let sessao = abrir_sessao(&postgres, &cenario);
    let preparo = SessoesDoCanal::nova(
        Arc::clone(&postgres) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );
    concluir_quests(&preparo, sessao);
    drop(preparo);
    let barreira = Arc::new(Barrier::new(2));
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let postgres = Arc::clone(&postgres);
            let barreira = Arc::clone(&barreira);
            std::thread::spawn(move || {
                let app = SessoesDoCanal::nova(
                    postgres as Arc<dyn RepositorioSessao>,
                    Canal::novo(1, 1).expect("canal"),
                );
                barreira.wait();
                app.criar_arch(sessao)
            })
        })
        .collect();
    let resultados: Vec<_> = handles
        .into_iter()
        .map(|handle| handle.join().expect("thread de criação"))
        .collect();
    let sucessos = resultados.iter().filter(|r| r.is_ok()).count();
    assert_eq!(sucessos, 1, "exatamente uma criação vence: {resultados:?}");
    let perdedor = resultados.iter().find(|r| r.is_err()).expect("perdedor");
    assert!(
        matches!(
            perdedor,
            Err(ErroSessaoPersistida::Arch(ErroDeArch::VagaOcupada))
                | Err(ErroSessaoPersistida::Persistencia(
                    StoreError::VersionConflict
                ))
        ),
        "recusa esperada do perdedor: {perdedor:?}"
    );
    runtime.block_on(async {
        let archs: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character
              WHERE account_id = $1 AND slot = 1 AND deleted_at IS NULL",
        )
        .bind(cenario.account_id)
        .fetch_one(&pool)
        .await
        .expect("Arch único");
        assert_eq!(archs, 1);
        let consumidos: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character_item
              WHERE character_id = $1 AND slot IN (2, 5) AND item_index IN ($2, $3)",
        )
        .bind(cenario.character_id)
        .bind(PEDRA_DA_IMORTALIDADE)
        .bind(SEPHIROT_BASE + 3)
        .fetch_one(&pool)
        .await
        .expect("consumo único");
        assert_eq!(consumidos, 0, "Pedra e Sephirot consumidos uma vez");
        limpar(&pool, &cenario).await;
    });
}
