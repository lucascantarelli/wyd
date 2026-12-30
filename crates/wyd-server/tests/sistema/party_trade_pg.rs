#![cfg(feature = "pg")]

//! Party, troca entre jogadores e atomicidade contra PostgreSQL 17 real.
//!
//! Usa `SessaoPostgres` como `wyd_game` e `SessoesDoCanal` para provar o fluxo
//! de convite/aceite/saída, duas confirmações, troca de itens/ouro e rollback
//! quando o CAS do segundo lado diverge. Sem `WYD_SERVER_TEST_URL`/
//! `WYD_DB_TEST_DSN` retorna sem rodar.

use std::sync::{Arc, Barrier};

use sqlx::PgPool;
use wyd_core::dominio::troca::OfertaDeTroca;
use wyd_core::modelo::id::SessionId;
use wyd_core::porta::core_repository::StoreError;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::aplicacao::sessao_persistida::{ResultadoDaTroca, SessoesDoCanal};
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

fn preparar_itens(
    runtime: &tokio::runtime::Runtime,
    pool: &sqlx::PgPool,
    primeiro: &Cenario,
    segundo: &Cenario,
) {
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET coin = 100, level = 1, exp = 0 WHERE id = $1")
            .bind(primeiro.character_id)
            .execute(pool)
            .await
            .expect("moeda A");
        sqlx::query("UPDATE game.character SET coin = 50, level = 1, exp = 0 WHERE id = $1")
            .bind(segundo.character_id)
            .execute(pool)
            .await
            .expect("moeda B");
        for (character_id, item_index) in
            [(primeiro.character_id, 1001), (segundo.character_id, 2001)]
        {
            sqlx::query(
                "INSERT INTO game.character_item (character_id, slot, item_index, qty)
                 VALUES ($1, 16, $2, 1)",
            )
            .bind(character_id)
            .bind(item_index)
            .execute(pool)
            .await
            .expect("item da troca");
        }
    });
}

fn montar_plano(
    postgres: &SessaoPostgres,
    a: &Cenario,
    b: &Cenario,
    sa: SessionId,
    sb: SessionId,
) -> wyd_core::modelo::troca::TrocaEntrePersonagens {
    let personagem_a = postgres
        .listar_personagens(a.conta())
        .expect("lista A")
        .into_iter()
        .find(|p| p.character_id == a.personagem())
        .expect("personagem A");
    let personagem_b = postgres
        .listar_personagens(b.conta())
        .expect("lista B")
        .into_iter()
        .find(|p| p.character_id == b.personagem())
        .expect("personagem B");
    let oferta_a = OfertaDeTroca {
        slots: vec![0],
        moeda: 10,
    };
    let oferta_b = OfertaDeTroca {
        slots: vec![0],
        moeda: 20,
    };
    let mut plano =
        wyd_core::dominio::troca::montar_troca(&personagem_a, &personagem_b, &oferta_a, &oferta_b)
            .expect("plano");
    plano.a.sessao = sa;
    plano.b.sessao = sb;
    plano
}

#[test]
fn party_e_troca_completam_no_banco_real() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: party_trade_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let a = runtime.block_on(semear(&pool));
    let b = runtime.block_on(semear(&pool));
    preparar_itens(&runtime, &pool, &a, &b);
    let postgres = Arc::new(SessaoPostgres::abrir(&url_wyd_game(&base)).expect("wyd_game"));
    let sa = abrir_sessao(&postgres, &a);
    let sb = abrir_sessao(&postgres, &b);
    let app = SessoesDoCanal::nova(
        Arc::clone(&postgres) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );

    app.party_convidar(sa, sb).expect("convite");
    let grupo = app.party_aceitar(sa, sb).expect("aceite");
    assert_eq!(app.party_de(sb), Some(grupo));
    assert_eq!(app.membros_da_party(sa), vec![sa, sb]);
    app.party_transferir_lider(sa, sb).expect("transferir");
    app.party_sair(sb).expect("sair");

    app.troca_pedir(sa, sb).expect("pedido");
    app.troca_aceitar(sa, sb).expect("aceite da troca");
    app.troca_ofertar(
        sa,
        OfertaDeTroca {
            slots: vec![0],
            moeda: 10,
        },
    )
    .expect("oferta A");
    app.troca_ofertar(
        sb,
        OfertaDeTroca {
            slots: vec![0],
            moeda: 20,
        },
    )
    .expect("oferta B");
    assert!(matches!(
        app.troca_confirmar(sa).expect("confirma A"),
        ResultadoDaTroca::Aguardando
    ));
    let resultado = app.troca_confirmar(sb).expect("confirma B");
    let ResultadoDaTroca::Efetivada(plano) = resultado else {
        panic!("dois lados confirmados deveriam efetivar");
    };
    assert_eq!(plano.a.moeda_depois, 110);
    assert_eq!(plano.b.moeda_depois, 40);

    runtime.block_on(async {
        let itens_a: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(a.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens A");
        let itens_b: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(b.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens B");
        assert_eq!(itens_a, vec![(16, 2001)]);
        assert_eq!(itens_b, vec![(16, 1001)]);
        let moedas: (i64, i64) = sqlx::query_as(
            "SELECT (SELECT coin FROM game.character WHERE id = $1),
                    (SELECT coin FROM game.character WHERE id = $2)",
        )
        .bind(a.character_id)
        .bind(b.character_id)
        .fetch_one(&pool)
        .await
        .expect("moedas");
        assert_eq!(moedas, (110, 40));
        limpar(&pool, &a).await;
        limpar(&pool, &b).await;
    });
}

#[test]
fn troca_com_cas_divergente_no_segundo_lado_nao_altera_nada() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: party_trade_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let a = runtime.block_on(semear(&pool));
    let b = runtime.block_on(semear(&pool));
    preparar_itens(&runtime, &pool, &a, &b);
    let postgres = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("wyd_game");
    let sa = abrir_sessao(&postgres, &a);
    let sb = abrir_sessao(&postgres, &b);
    let personagem_a = postgres
        .listar_personagens(a.conta())
        .expect("lista A")
        .into_iter()
        .find(|p| p.character_id == a.personagem())
        .expect("personagem A");
    let personagem_b = postgres
        .listar_personagens(b.conta())
        .expect("lista B")
        .into_iter()
        .find(|p| p.character_id == b.personagem())
        .expect("personagem B");
    let oferta_a = OfertaDeTroca {
        slots: vec![0],
        moeda: 10,
    };
    let oferta_b = OfertaDeTroca {
        slots: vec![0],
        moeda: 20,
    };
    let mut plano =
        wyd_core::dominio::troca::montar_troca(&personagem_a, &personagem_b, &oferta_a, &oferta_b)
            .expect("plano");
    plano.a.sessao = sa;
    plano.b.sessao = sb;
    plano.b.moeda_esperada += 1;

    let erro = postgres
        .aplicar_troca_entre_jogadores(plano)
        .expect_err("CAS divergente");
    assert_eq!(erro, StoreError::VersionConflict);

    runtime.block_on(async {
        let itens_a: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(a.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens A");
        let moedas: (i64, i64) = sqlx::query_as(
            "SELECT (SELECT coin FROM game.character WHERE id = $1),
                    (SELECT coin FROM game.character WHERE id = $2)",
        )
        .bind(a.character_id)
        .bind(b.character_id)
        .fetch_one(&pool)
        .await
        .expect("moedas");
        assert_eq!(itens_a, vec![(16, 1001)], "nada muda no primeiro lado");
        assert_eq!(moedas, (100, 50));
        limpar(&pool, &a).await;
        limpar(&pool, &b).await;
    });
}

struct FalhaDeTroca<'a> {
    runtime: &'a tokio::runtime::Runtime,
    setup: PgPool,
}

impl Drop for FalhaDeTroca<'_> {
    fn drop(&mut self) {
        self.runtime.block_on(remover_falha_de_troca(&self.setup));
    }
}

fn instalar_falha_de_troca_apos_primeiro<'a>(
    runtime: &'a tokio::runtime::Runtime,
    setup: &PgPool,
    a: &Cenario,
    b: &Cenario,
) -> FalhaDeTroca<'a> {
    let (primeiro_id, primeiro_coin, primeiro_item, segundo_id) = if a.character_id < b.character_id
    {
        (a.character_id, 110_i64, 2001_i32, b.character_id)
    } else {
        (b.character_id, 40_i64, 1001_i32, a.character_id)
    };
    runtime.block_on(async {
        remover_falha_de_troca(setup).await;
        sqlx::query("CREATE SEQUENCE public.troca_falha_apos_primeiro_seq")
            .execute(setup)
            .await
            .expect("sequência de observação da falha");
        sqlx::query(
            "CREATE TABLE public.troca_falha_apos_primeiro_alvo (
                primeiro_id BIGINT, primeiro_coin BIGINT, primeiro_item INT, segundo_id BIGINT
             )",
        )
        .execute(setup)
        .await
        .expect("tabela do alvo do gatilho de troca");
        sqlx::query(
            "INSERT INTO public.troca_falha_apos_primeiro_alvo
                (primeiro_id, primeiro_coin, primeiro_item, segundo_id)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(primeiro_id)
        .bind(primeiro_coin)
        .bind(primeiro_item)
        .bind(segundo_id)
        .execute(setup)
        .await
        .expect("alvo do gatilho de troca");
        sqlx::query(
            "CREATE FUNCTION public.troca_falha_apos_primeiro() RETURNS trigger
             LANGUAGE plpgsql SECURITY DEFINER SET search_path = '' AS $$
             DECLARE alvo record;
             BEGIN
               SELECT * INTO alvo FROM public.troca_falha_apos_primeiro_alvo LIMIT 1;
               IF NEW.id = alvo.segundo_id
                  AND EXISTS (SELECT 1 FROM game.character
                               WHERE id = alvo.primeiro_id AND coin = alvo.primeiro_coin)
                  AND EXISTS (SELECT 1 FROM game.character_item
                               WHERE character_id = alvo.primeiro_id AND slot = 16
                                 AND item_index = alvo.primeiro_item) THEN
                 PERFORM nextval('public.troca_falha_apos_primeiro_seq');
                 RAISE EXCEPTION 'falha simulada depois da escrita do primeiro lado';
               END IF;
               RETURN NEW;
             END $$",
        )
        .execute(setup)
        .await
        .expect("função do gatilho de falha");
        sqlx::query(
            "CREATE TRIGGER trg_troca_falha_apos_primeiro
             BEFORE UPDATE OF coin ON game.character
             FOR EACH ROW EXECUTE FUNCTION public.troca_falha_apos_primeiro()",
        )
        .execute(setup)
        .await
        .expect("gatilho de falha");
    });
    FalhaDeTroca {
        runtime,
        setup: setup.clone(),
    }
}

async fn remover_falha_de_troca(pool: &PgPool) {
    sqlx::query("DROP TRIGGER IF EXISTS trg_troca_falha_apos_primeiro ON game.character")
        .execute(pool)
        .await
        .expect("remover gatilho de falha");
    sqlx::query("DROP FUNCTION IF EXISTS public.troca_falha_apos_primeiro()")
        .execute(pool)
        .await
        .expect("remover função de falha");
    sqlx::query("DROP TABLE IF EXISTS public.troca_falha_apos_primeiro_alvo")
        .execute(pool)
        .await
        .expect("remover tabela do alvo");
    sqlx::query("DROP SEQUENCE IF EXISTS public.troca_falha_apos_primeiro_seq")
        .execute(pool)
        .await
        .expect("remover sequência de falha");
}

#[test]
fn troca_falha_depois_da_escrita_do_primeiro_lado_desfaz_tudo() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: party_trade_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let a = runtime.block_on(semear(&pool));
    let b = runtime.block_on(semear(&pool));
    preparar_itens(&runtime, &pool, &a, &b);
    let postgres = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("wyd_game");
    let sa = abrir_sessao(&postgres, &a);
    let sb = abrir_sessao(&postgres, &b);
    let plano = montar_plano(&postgres, &a, &b, sa, sb);
    let versoes_antes: (i64, i64) = runtime.block_on(async {
        sqlx::query_as(
            "SELECT (SELECT version FROM game.character WHERE id = $1),
                    (SELECT version FROM game.character WHERE id = $2)",
        )
        .bind(a.character_id)
        .bind(b.character_id)
        .fetch_one(&pool)
        .await
        .expect("versões iniciais")
    });
    let falha = instalar_falha_de_troca_apos_primeiro(&runtime, &pool, &a, &b);
    let erro = postgres
        .aplicar_troca_entre_jogadores(plano)
        .expect_err("falha depois do primeiro lado deve abortar");
    assert_eq!(erro, StoreError::Unavailable { retryable: false });

    runtime.block_on(async {
        let observado: i64 = sqlx::query_scalar(
            "SELECT CASE WHEN is_called THEN last_value ELSE 0 END
               FROM public.troca_falha_apos_primeiro_seq",
        )
        .fetch_one(&pool)
        .await
        .expect("gatilho observado");
        assert_eq!(
            observado, 1,
            "o gatilho falhou depois que o primeiro lado já tinha sido escrito"
        );
        let itens_a: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(a.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens A após rollback");
        let itens_b: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(b.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens B após rollback");
        let moedas: (i64, i64) = sqlx::query_as(
            "SELECT (SELECT coin FROM game.character WHERE id = $1),
                    (SELECT coin FROM game.character WHERE id = $2)",
        )
        .bind(a.character_id)
        .bind(b.character_id)
        .fetch_one(&pool)
        .await
        .expect("moedas após rollback");
        let versoes_depois: (i64, i64) = sqlx::query_as(
            "SELECT (SELECT version FROM game.character WHERE id = $1),
                    (SELECT version FROM game.character WHERE id = $2)",
        )
        .bind(a.character_id)
        .bind(b.character_id)
        .fetch_one(&pool)
        .await
        .expect("versões após rollback");
        assert_eq!(itens_a, vec![(16, 1001)], "item de A restaurado");
        assert_eq!(itens_b, vec![(16, 2001)], "item de B restaurado");
        assert_eq!(moedas, (100, 50), "moedas restauradas");
        assert_eq!(versoes_depois, versoes_antes, "versões restauradas");
    });
    drop(falha);
    runtime.block_on(async {
        limpar(&pool, &a).await;
        limpar(&pool, &b).await;
    });
}

#[test]
fn duas_tentativas_simultaneas_sobre_o_mesmo_item_so_uma_conclui() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: party_trade_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let a = runtime.block_on(semear(&pool));
    let b = runtime.block_on(semear(&pool));
    preparar_itens(&runtime, &pool, &a, &b);
    let url = url_wyd_game(&base);
    let postgres = SessaoPostgres::abrir(&url).expect("wyd_game");
    let sa = abrir_sessao(&postgres, &a);
    let sb = abrir_sessao(&postgres, &b);
    let plano = montar_plano(&postgres, &a, &b, sa, sb);
    let barreira = Arc::new(Barrier::new(2));
    let resultados: Vec<Result<(), StoreError>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..2)
            .map(|_| {
                let url = url.clone();
                let plano = plano.clone();
                let barreira = Arc::clone(&barreira);
                scope.spawn(move || {
                    let adaptador = SessaoPostgres::abrir(&url).expect("wyd_game");
                    barreira.wait();
                    adaptador.aplicar_troca_entre_jogadores(plano)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("thread da troca"))
            .collect()
    });
    let (mut oks, mut conflitos) = (0, 0);
    for resultado in &resultados {
        match resultado {
            Ok(()) => oks += 1,
            Err(erro) if *erro == StoreError::VersionConflict => conflitos += 1,
            Err(outro) => panic!("erro inesperado na corrida: {outro:?}"),
        }
    }
    assert_eq!(
        (oks, conflitos),
        (1, 1),
        "só uma transação conclui e a outra falha com VersionConflict: {resultados:?}"
    );

    runtime.block_on(async {
        let itens_a: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(a.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens A após corrida");
        let itens_b: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 ORDER BY slot",
        )
        .bind(b.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens B após corrida");
        let moedas: (i64, i64) = sqlx::query_as(
            "SELECT (SELECT coin FROM game.character WHERE id = $1),
                    (SELECT coin FROM game.character WHERE id = $2)",
        )
        .bind(a.character_id)
        .bind(b.character_id)
        .fetch_one(&pool)
        .await
        .expect("moedas após corrida");
        assert_eq!(itens_a, vec![(16, 2001)], "item de A trocado uma vez");
        assert_eq!(itens_b, vec![(16, 1001)], "item de B trocado uma vez");
        assert_eq!(moedas, (110, 40), "moedas movidas uma vez");
        limpar(&pool, &a).await;
        limpar(&pool, &b).await;
    });
}
