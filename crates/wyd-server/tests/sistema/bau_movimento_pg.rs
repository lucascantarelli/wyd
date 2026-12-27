#![cfg(feature = "pg")]

//! Movimentação do baú da conta contra PostgreSQL 17 real (`--features pg`).
//!
//! Usa o adaptador de produção (`SessaoPostgres` como `wyd_game`) e os casos de uso do
//! `wyd-core` para provar depósito/saque com CAS nos dois saldos, criação de carteira
//! ausente, troca de item entre `game.character_item` e `game.vault_item`, conflito de
//! versão e atomicidade (nada muda na divergência). Sem `WYD_SERVER_TEST_URL`/
//! `WYD_DB_TEST_DSN` o teste retorna sem rodar.

use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::porta::core_repository::StoreError;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::porta::bau::{LocalDeItem, MoedaDoBau, MovimentoDoBau};
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};
use super::sessao_pg::{limpar, semear, Cenario};

fn item(index: i16) -> ItemResumo {
    ItemResumo {
        index,
        qty: 1,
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

type ItemPersistido = (i16, i32, i32, i16, bool, i16, i16, i32);
type EstadoDoBau = (Vec<ItemPersistido>, Vec<ItemPersistido>, i64);

async fn estado_do_bau_async(pool: &sqlx::PgPool, cenario: &Cenario) -> EstadoDoBau {
    let personagem: Vec<ItemPersistido> = sqlx::query_as(
        "SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.character_item
          WHERE character_id = $1 ORDER BY slot",
    )
    .bind(cenario.character_id)
    .fetch_all(pool)
    .await
    .expect("itens do personagem");
    let bau: Vec<ItemPersistido> = sqlx::query_as(
        "SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.vault_item
          WHERE account_id = $1 ORDER BY slot",
    )
    .bind(cenario.account_id)
    .fetch_all(pool)
    .await
    .expect("itens do baú");
    let versao: i64 = sqlx::query_scalar("SELECT version FROM game.character WHERE id = $1")
        .bind(cenario.character_id)
        .fetch_one(pool)
        .await
        .expect("versão");
    (personagem, bau, versao)
}

fn estado_do_bau(
    runtime: &tokio::runtime::Runtime,
    pool: &sqlx::PgPool,
    cenario: &Cenario,
) -> EstadoDoBau {
    runtime.block_on(estado_do_bau_async(pool, cenario))
}

fn estado_da_moeda(
    runtime: &tokio::runtime::Runtime,
    pool: &sqlx::PgPool,
    cenario: &Cenario,
) -> (i64, i64, i64) {
    runtime.block_on(async {
        let personagem: (i64, i64) =
            sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
                .bind(cenario.character_id)
                .fetch_one(pool)
                .await
                .expect("personagem");
        let bau: i64 =
            sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
                .bind(cenario.account_id)
                .fetch_one(pool)
                .await
                .expect("carteira");
        (personagem.0, personagem.1, bau)
    })
}

fn limpar_itens(runtime: &tokio::runtime::Runtime, pool: &sqlx::PgPool, cenario: &Cenario) {
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.character_item WHERE character_id = $1")
            .bind(cenario.character_id)
            .execute(pool)
            .await
            .expect("limpar itens do personagem");
        sqlx::query("DELETE FROM game.vault_item WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(pool)
            .await
            .expect("limpar itens do baú");
    });
}

#[test]
fn moeda_do_bau_persiste_com_cas_cria_carteira_e_desfaz_conflito() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: moeda do baú no PostgreSQL não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET coin = 500000 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("moeda do personagem");
        sqlx::query("UPDATE game.account_wallet SET coin = 200000 WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("moeda do baú");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let deposito = MoedaDoBau {
        moeda_personagem_esperada: 500_000,
        moeda_personagem_resultante: 400_000,
        moeda_bau_esperada: 200_000,
        moeda_bau_resultante: 300_000,
    };
    sessao
        .aplicar_moeda_do_bau(sessao_id, cenario.conta(), cenario.personagem(), deposito)
        .expect("depósito atômico");
    let (coin, versao): (i64, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&pool)
            .await
            .expect("personagem")
    });
    assert_eq!((coin, versao), (400_000, 1));
    let bau: i64 = runtime.block_on(async {
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(cenario.account_id)
            .fetch_one(&pool)
            .await
            .expect("carteira")
    });
    assert_eq!(bau, 300_000);

    let erro = sessao
        .aplicar_moeda_do_bau(sessao_id, cenario.conta(), cenario.personagem(), deposito)
        .expect_err("CAS do personagem vencido");
    assert_eq!(erro, StoreError::VersionConflict);
    assert_eq!(
        estado_da_moeda(&runtime, &pool, &cenario),
        (400_000, 1, 300_000),
        "conflito no saldo do personagem não grava nada"
    );

    let conflito_bau = MoedaDoBau {
        moeda_personagem_esperada: 400_000,
        moeda_personagem_resultante: 350_000,
        moeda_bau_esperada: 200_000,
        moeda_bau_resultante: 250_000,
    };
    let erro = sessao
        .aplicar_moeda_do_bau(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            conflito_bau,
        )
        .expect_err("CAS do baú vencido");
    assert_eq!(erro, StoreError::VersionConflict);
    assert_eq!(
        estado_da_moeda(&runtime, &pool, &cenario),
        (400_000, 1, 300_000),
        "conflito no saldo do baú não grava nada"
    );

    runtime.block_on(async {
        sqlx::query("DELETE FROM game.account_wallet WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("remover carteira");
    });
    let cria_carteira = MoedaDoBau {
        moeda_personagem_esperada: 400_000,
        moeda_personagem_resultante: 350_000,
        moeda_bau_esperada: 0,
        moeda_bau_resultante: 50_000,
    };
    sessao
        .aplicar_moeda_do_bau(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            cria_carteira,
        )
        .expect("depósito cria carteira ausente");
    let (coin, bau): (i64, i64) = runtime.block_on(async {
        let coin: i64 = sqlx::query_scalar("SELECT coin FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&pool)
            .await
            .expect("personagem");
        let bau: i64 =
            sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
                .bind(cenario.account_id)
                .fetch_one(&pool)
                .await
                .expect("carteira criada");
        (coin, bau)
    });
    assert_eq!((coin, bau), (350_000, 50_000));

    let saque = MoedaDoBau {
        moeda_personagem_esperada: 350_000,
        moeda_personagem_resultante: 400_000,
        moeda_bau_esperada: 50_000,
        moeda_bau_resultante: 0,
    };
    sessao
        .aplicar_moeda_do_bau(sessao_id, cenario.conta(), cenario.personagem(), saque)
        .expect("saque atômico");
    let (coin, bau): (i64, i64) = runtime.block_on(async {
        let coin: i64 = sqlx::query_scalar("SELECT coin FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&pool)
            .await
            .expect("personagem");
        let bau: i64 =
            sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
                .bind(cenario.account_id)
                .fetch_one(&pool)
                .await
                .expect("carteira");
        (coin, bau)
    });
    assert_eq!((coin, bau), (400_000, 0));
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("limpar sessão");
    });
    runtime.block_on(limpar(&pool, &cenario));
}

fn preparar_saldo_do_bau(
    runtime: &tokio::runtime::Runtime,
    pool: &sqlx::PgPool,
    cenario: &Cenario,
) {
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET coin = 500000 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(pool)
            .await
            .expect("moeda do personagem");
        sqlx::query("UPDATE game.account_wallet SET coin = 200000 WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(pool)
            .await
            .expect("moeda do baú");
    });
}

fn disputar_moeda_do_bau(
    base: &str,
    sessao_id: wyd_core::modelo::id::SessionId,
    cenario: &Cenario,
    movimentos: [MoedaDoBau; 2],
) -> Vec<Result<(), StoreError>> {
    let url = url_wyd_game(base);
    let barreira = std::sync::Arc::new(std::sync::Barrier::new(2));
    let mut tarefas = Vec::new();
    for movimento in movimentos {
        let url = url.clone();
        let barreira = std::sync::Arc::clone(&barreira);
        let conta = cenario.conta();
        let personagem = cenario.personagem();
        tarefas.push(std::thread::spawn(move || {
            let sessao = SessaoPostgres::abrir(&url).expect("sessão concorrente");
            barreira.wait();
            sessao.aplicar_moeda_do_bau(sessao_id, conta, personagem, movimento)
        }));
    }
    tarefas
        .into_iter()
        .map(|tarefa| tarefa.join().expect("thread do movimento"))
        .collect()
}

fn disputar_item_do_bau(
    base: &str,
    sessao_id: wyd_core::modelo::id::SessionId,
    cenario: &Cenario,
    movimentos: [MovimentoDoBau; 2],
) -> Vec<Result<(), StoreError>> {
    let url = url_wyd_game(base);
    let barreira = std::sync::Arc::new(std::sync::Barrier::new(2));
    let mut tarefas = Vec::new();
    for movimento in movimentos {
        let url = url.clone();
        let barreira = std::sync::Arc::clone(&barreira);
        let conta = cenario.conta();
        let personagem = cenario.personagem();
        tarefas.push(std::thread::spawn(move || {
            let sessao = SessaoPostgres::abrir(&url).expect("sessão concorrente");
            barreira.wait();
            sessao.aplicar_item_do_bau(sessao_id, conta, personagem, movimento)
        }));
    }
    tarefas
        .into_iter()
        .map(|tarefa| tarefa.join().expect("thread do movimento"))
        .collect()
}

fn afirmar_um_vencedor(resultados: &[Result<(), StoreError>], contexto: &str) {
    assert_eq!(
        resultados
            .iter()
            .filter(|resultado| resultado.is_ok())
            .count(),
        1,
        "apenas uma operação com o mesmo saldo vence ({contexto}): {resultados:?}"
    );
    for resultado in resultados {
        if let Err(erro) = resultado {
            assert_eq!(erro, &StoreError::VersionConflict, "{contexto}");
        }
    }
}

#[test]
fn depositos_concorrentes_com_o_mesmo_saldo_so_um_persiste() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: depósito concorrente não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    preparar_saldo_do_bau(&runtime, &pool, &cenario);
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let deposito = MoedaDoBau {
        moeda_personagem_esperada: 500_000,
        moeda_personagem_resultante: 400_000,
        moeda_bau_esperada: 200_000,
        moeda_bau_resultante: 300_000,
    };
    let resultados = disputar_moeda_do_bau(&base, sessao_id, &cenario, [deposito, deposito]);
    afirmar_um_vencedor(&resultados, "depósito");
    assert_eq!(
        estado_da_moeda(&runtime, &pool, &cenario),
        (400_000, 1, 300_000),
        "o conflito não aplica o depósito duas vezes"
    );
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("limpar sessão");
    });
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn saque_contra_deposito_concorrentes_no_mesmo_saldo_so_um_persiste() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: saque contra depósito não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    preparar_saldo_do_bau(&runtime, &pool, &cenario);
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let deposito = MoedaDoBau {
        moeda_personagem_esperada: 500_000,
        moeda_personagem_resultante: 400_000,
        moeda_bau_esperada: 200_000,
        moeda_bau_resultante: 300_000,
    };
    let saque = MoedaDoBau {
        moeda_personagem_esperada: 500_000,
        moeda_personagem_resultante: 600_000,
        moeda_bau_esperada: 200_000,
        moeda_bau_resultante: 100_000,
    };
    let resultados = disputar_moeda_do_bau(&base, sessao_id, &cenario, [deposito, saque]);
    afirmar_um_vencedor(&resultados, "saque contra depósito");
    let estado = estado_da_moeda(&runtime, &pool, &cenario);
    assert!(
        estado == (400_000, 1, 300_000) || estado == (600_000, 1, 100_000),
        "o estado final é exatamente o do depósito ou o do saque, sem mistura: {estado:?}"
    );
    assert_eq!(estado.0 + estado.2, 700_000, "a moeda total é conservada");
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("limpar sessão");
    });
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn movimentos_de_item_concorrentes_so_aplicam_uma_troca() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: movimento concorrente não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    limpar_itens(&runtime, &pool, &cenario);
    runtime.block_on(async {
        sqlx::query(
            "INSERT INTO game.character_item
                    (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
             VALUES ($1, 18, 591, 1, 0, false, 0, 0, 0)",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("item do personagem");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let movimento = MovimentoDoBau {
        origem: LocalDeItem::Mochila { slot: 2 },
        destino: LocalDeItem::Bau { slot: 7 },
        origem_esperada: Some(item(591)),
        origem_resultante: None,
        destino_esperado: None,
        destino_resultante: Some(item(591)),
    };
    let resultados =
        disputar_item_do_bau(&base, sessao_id, &cenario, [movimento.clone(), movimento]);
    afirmar_um_vencedor(&resultados, "movimento do baú");
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        (Vec::new(), vec![(7, 591, 1, 0, false, 0, 0, 0)], 1),
        "o conflito não duplica o item nem avança a versão"
    );
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("limpar sessão");
    });
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn movimentos_inversos_entre_mochila_e_bau_so_um_persiste() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: movimentos inversos não executados");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    limpar_itens(&runtime, &pool, &cenario);
    runtime.block_on(async {
        sqlx::query(
            "INSERT INTO game.character_item
                    (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
             VALUES ($1, 18, 591, 1, 0, false, 0, 0, 0)",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("item da mochila");
        sqlx::query(
            "INSERT INTO game.vault_item
                    (account_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
             VALUES ($1, 7, 1553, 1, 0, false, 0, 0, 0)",
        )
        .bind(cenario.account_id)
        .execute(&pool)
        .await
        .expect("item do baú");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let ida = MovimentoDoBau {
        origem: LocalDeItem::Mochila { slot: 2 },
        destino: LocalDeItem::Bau { slot: 7 },
        origem_esperada: Some(item(591)),
        origem_resultante: Some(item(1553)),
        destino_esperado: Some(item(1553)),
        destino_resultante: Some(item(591)),
    };
    let volta = MovimentoDoBau {
        origem: LocalDeItem::Bau { slot: 7 },
        destino: LocalDeItem::Mochila { slot: 2 },
        origem_esperada: Some(item(1553)),
        origem_resultante: Some(item(591)),
        destino_esperado: Some(item(591)),
        destino_resultante: Some(item(1553)),
    };
    let resultados = disputar_item_do_bau(&base, sessao_id, &cenario, [ida, volta]);
    afirmar_um_vencedor(&resultados, "movimentos inversos");
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        (
            vec![(18, 1553, 1, 0, false, 0, 0, 0)],
            vec![(7, 591, 1, 0, false, 0, 0, 0)],
            1
        ),
        "apenas uma troca persiste e cada item fica no slot oposto uma única vez"
    );
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("limpar sessão");
    });
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn item_do_bau_troca_slots_com_cas_e_desfaz_conflito() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: item do baú no PostgreSQL não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query(
            "INSERT INTO game.character_item
                    (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
             VALUES ($1, 0, 31, 1, 0, false, 0, 0, 0),
                    ($1, 18, 591, 2, 4, true, 1, 3, 7)",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("itens do personagem");
        sqlx::query(
            "INSERT INTO game.vault_item
                    (account_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
             VALUES ($1, 7, 1553, 5, 10, false, 2, 6, 9)",
        )
        .bind(cenario.account_id)
        .execute(&pool)
        .await
        .expect("item do baú");
    });
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let mochila = ItemResumo {
        qty: 2,
        refine: 4,
        ancient: true,
        gem_effect: 1,
        gem_value: 3,
        flags: 7,
        ..item(591)
    };
    let bau_item = ItemResumo {
        qty: 5,
        refine: 10,
        ancient: false,
        gem_effect: 2,
        gem_value: 6,
        flags: 9,
        ..item(1553)
    };
    let troca = MovimentoDoBau {
        origem: LocalDeItem::Mochila { slot: 2 },
        destino: LocalDeItem::Bau { slot: 7 },
        origem_esperada: Some(mochila),
        origem_resultante: Some(bau_item),
        destino_esperado: Some(bau_item),
        destino_resultante: Some(mochila),
    };
    sessao
        .aplicar_item_do_bau(sessao_id, cenario.conta(), cenario.personagem(), troca)
        .expect("troca mochila/baú");
    let estado_trocado = (
        vec![
            (0, 31, 1, 0, false, 0, 0, 0),
            (18, 1553, 5, 10, false, 2, 6, 9),
        ],
        vec![(7, 591, 2, 4, true, 1, 3, 7)],
        1,
    );
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        estado_trocado,
        "troca preserva todos os campos do item e flags nos dois lados"
    );
    // A origem (baú 7) confere; o destino (mochila 2, ocupado) diverge de None.
    let conflito_destino = MovimentoDoBau {
        origem: LocalDeItem::Bau { slot: 7 },
        destino: LocalDeItem::Mochila { slot: 2 },
        origem_esperada: Some(mochila),
        origem_resultante: None,
        destino_esperado: None,
        destino_resultante: Some(mochila),
    };
    let erro = sessao
        .aplicar_item_do_bau(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            conflito_destino,
        )
        .expect_err("CAS do destino vencido");
    assert_eq!(erro, StoreError::VersionConflict);
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        estado_trocado,
        "CAS divergente no destino com origem válida não grava nada"
    );

    let conflito_bau = MovimentoDoBau {
        origem: LocalDeItem::Bau { slot: 7 },
        destino: LocalDeItem::Mochila { slot: 5 },
        origem_esperada: Some(ItemResumo {
            flags: 8,
            ..mochila
        }),
        origem_resultante: None,
        destino_esperado: None,
        destino_resultante: Some(mochila),
    };
    let erro = sessao
        .aplicar_item_do_bau(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            conflito_bau,
        )
        .expect_err("CAS do baú vencido");
    assert_eq!(erro, StoreError::VersionConflict);
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        estado_trocado,
        "CAS do baú divergente (flags) não grava nada"
    );

    let para_mochila = MovimentoDoBau {
        origem: LocalDeItem::Bau { slot: 7 },
        destino: LocalDeItem::Mochila { slot: 5 },
        origem_esperada: Some(mochila),
        origem_resultante: None,
        destino_esperado: None,
        destino_resultante: Some(mochila),
    };
    sessao
        .aplicar_item_do_bau(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            para_mochila,
        )
        .expect("baú para mochila");
    let estado_retornado = (
        vec![
            (0, 31, 1, 0, false, 0, 0, 0),
            (18, 1553, 5, 10, false, 2, 6, 9),
            (21, 591, 2, 4, true, 1, 3, 7),
        ],
        Vec::new(),
        2,
    );
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        estado_retornado,
        "baú para mochila preserva todos os campos do item e incrementa version"
    );
    let conflito_origem = MovimentoDoBau {
        origem: LocalDeItem::Mochila { slot: 5 },
        destino: LocalDeItem::Bau { slot: 7 },
        origem_esperada: Some(bau_item),
        origem_resultante: None,
        destino_esperado: None,
        destino_resultante: Some(bau_item),
    };
    let erro = sessao
        .aplicar_item_do_bau(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            conflito_origem,
        )
        .expect_err("CAS da origem vencido");
    assert_eq!(erro, StoreError::VersionConflict);
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        estado_retornado,
        "conflito na origem não altera itens nem incrementa version"
    );

    let conflito_destino_bau = MovimentoDoBau {
        origem: LocalDeItem::Mochila { slot: 5 },
        destino: LocalDeItem::Bau { slot: 7 },
        origem_esperada: Some(mochila),
        origem_resultante: None,
        destino_esperado: Some(bau_item),
        destino_resultante: Some(mochila),
    };
    let erro = sessao
        .aplicar_item_do_bau(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            conflito_destino_bau,
        )
        .expect_err("CAS do destino no baú vencido");
    assert_eq!(erro, StoreError::VersionConflict);
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        estado_retornado,
        "CAS divergente no destino do baú não grava nada"
    );
    limpar_itens(&runtime, &pool, &cenario);
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("limpar sessão");
    });
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn operacoes_do_bau_com_linha_ausente_esperam_o_lock_da_conta() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: lock da conta no baú do PostgreSQL não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET coin = 500000, version = 0 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&pool)
            .await
            .expect("moeda inicial do personagem");
        sqlx::query("DELETE FROM game.account_wallet WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("remover carteira inicial");
        sqlx::query(
            "INSERT INTO game.character_item (character_id, slot, item_index)
             VALUES ($1, 18, 591)",
        )
        .bind(cenario.character_id)
        .execute(&pool)
        .await
        .expect("item na mochila");
    });
    let url = format!("{}%20-c%20lock_timeout%3D200ms", url_wyd_game(&base));
    let sessao = SessaoPostgres::abrir(&url).expect("sessão com lock_timeout");
    let sessao_id = abrir_sessao_selecionada(&sessao, &cenario);
    let mochila = item(591);
    let deposito = MoedaDoBau {
        moeda_personagem_esperada: 500_000,
        moeda_personagem_resultante: 450_000,
        moeda_bau_esperada: 0,
        moeda_bau_resultante: 50_000,
    };
    let movimento = MovimentoDoBau {
        origem: LocalDeItem::Mochila { slot: 2 },
        destino: LocalDeItem::Bau { slot: 7 },
        origem_esperada: Some(mochila),
        origem_resultante: None,
        destino_esperado: None,
        destino_resultante: Some(mochila),
    };
    let base_do_bloqueio = base.clone();
    let conta = cenario.account_id;
    let (adquirido_tx, adquirido_rx) = std::sync::mpsc::channel();
    let (liberar_tx, liberar_rx) = std::sync::mpsc::channel();
    let bloqueio = std::thread::spawn(move || {
        let runtime_do_bloqueio = super::login_comum::runtime();
        let pool = abrir_pool(&runtime_do_bloqueio, &base_do_bloqueio);
        runtime_do_bloqueio.block_on(async {
            let mut tx = pool.begin().await.expect("transação de bloqueio");
            let _: i64 =
                sqlx::query_scalar("SELECT id FROM game.account WHERE id = $1 FOR NO KEY UPDATE")
                    .bind(conta)
                    .fetch_one(&mut *tx)
                    .await
                    .expect("travar a conta");
            adquirido_tx.send(()).expect("sinalizar bloqueio");
            liberar_rx.recv().expect("esperar liberação");
            tx.rollback().await.expect("liberar a conta");
        });
    });
    adquirido_rx.recv().expect("bloqueio pronto");
    let estado_inicial = estado_do_bau(&runtime, &pool, &cenario);

    let erro = sessao
        .aplicar_moeda_do_bau(sessao_id, cenario.conta(), cenario.personagem(), deposito)
        .expect_err("carteira ausente deve esperar o lock da conta");
    assert_eq!(erro, StoreError::Unavailable { retryable: true });
    let carteira: i64 = runtime.block_on(async {
        sqlx::query_scalar("SELECT count(*) FROM game.account_wallet WHERE account_id = $1")
            .bind(cenario.account_id)
            .fetch_one(&pool)
            .await
            .expect("contar carteira")
    });
    assert_eq!(carteira, 0, "timeout não cria a carteira");
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        estado_inicial,
        "timeout da moeda preserva personagem e baú"
    );

    let erro = sessao
        .aplicar_item_do_bau(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            movimento.clone(),
        )
        .expect_err("slot ausente do baú deve esperar o lock da conta");
    assert_eq!(erro, StoreError::Unavailable { retryable: true });
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        estado_inicial,
        "timeout do item preserva mochila, baú e version"
    );
    liberar_tx.send(()).expect("liberar thread do bloqueio");
    bloqueio.join().expect("thread do bloqueio terminou");

    sessao
        .aplicar_moeda_do_bau(sessao_id, cenario.conta(), cenario.personagem(), deposito)
        .expect("depósito depois de liberar a conta");
    sessao
        .aplicar_item_do_bau(sessao_id, cenario.conta(), cenario.personagem(), movimento)
        .expect("movimento depois de liberar a conta");
    let (coin, versao, bau): (i64, i64, i64) = runtime.block_on(async {
        let personagem: (i64, i64) =
            sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
                .bind(cenario.character_id)
                .fetch_one(&pool)
                .await
                .expect("estado final do personagem");
        let bau: i64 =
            sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
                .bind(cenario.account_id)
                .fetch_one(&pool)
                .await
                .expect("carteira final");
        (personagem.0, personagem.1, bau)
    });
    assert_eq!((coin, versao, bau), (450_000, 2, 50_000));
    assert_eq!(
        estado_do_bau(&runtime, &pool, &cenario),
        (Vec::new(), vec![(7, 591, 1, 0, false, 0, 0, 0)], 2),
        "retry grava a carteira e o slot ausente"
    );
    runtime.block_on(limpar(&pool, &cenario));
}
