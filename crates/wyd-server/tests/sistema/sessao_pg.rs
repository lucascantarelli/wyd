#![cfg(feature = "pg")]

//! Sessão e personagem persistidos pelo `wyd-server` contra PostgreSQL 17 real.
//!
//! Usa o adaptador de produção (`SessaoPostgres::abrir` sobre `WYD_DB_URL_GAME` com papel
//! `wyd_game`) e o caso de uso `SessoesDoCanal` para provar que o login abre `game.session`, a
//! seleção grava o personagem e o release grava `released_at`/`released_reason = 'disconnect'`,
//! sem dublê. A base precisa da série aplicada pelo runner como `wyd_migrator`.
//!
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, o teste retorna sem rodar; o comando com
//! PostgreSQL descartável é o que prova a persistência.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::SystemTime;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use wyd_core::modelo::atributos::Entidade;
use wyd_core::modelo::id::{AccountId, CharacterId};
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::sessao::ReleaseReason;
use wyd_server::adaptador::saida::postgres::{CheckpointPostgres, SessaoPostgres};
use wyd_server::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessoesDoCanal};
use wyd_server::bootstrap::composicao::MotorDoCanal;
use wyd_server::bootstrap::presenca::PresencaDoCanal;
use wyd_server::dominio::canal::Canal;
use wyd_server::porta::checkpoint::{CheckpointDeSessao, RelatorioDePosicoes};
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA$Zml4dHVyZQ";
static SEQ: AtomicU64 = AtomicU64::new(0);

pub(crate) fn url_setup() -> Option<String> {
    std::env::var("WYD_SERVER_TEST_URL")
        .or_else(|_| std::env::var("WYD_DB_TEST_DSN"))
        .ok()
}

pub(crate) fn url_wyd_game(base: &str) -> String {
    let separador = if base.contains('?') { '&' } else { '?' };
    format!("{base}{separador}options=-c%20role%3Dwyd_game")
}

fn tag() -> String {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    let valor = (nanos ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) & 0xffff_ffff_ffff;
    format!("{valor:012x}")
}

pub(crate) struct Cenario {
    pub(crate) login: String,
    pub(crate) person_id: i64,
    pub(crate) account_id: i64,
    pub(crate) character_id: i64,
}

impl Cenario {
    pub(crate) fn conta(&self) -> AccountId {
        AccountId::novo(u64::try_from(self.account_id).expect("conta positiva"))
    }

    pub(crate) fn personagem(&self) -> CharacterId {
        CharacterId::novo(u64::try_from(self.character_id).expect("personagem positivo"))
    }
}

pub(crate) async fn semear(pool: &PgPool) -> Cenario {
    sqlx::query(
        "INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role)
         VALUES (1, 1, '127.0.0.1', 10, false, 'normal') ON CONFLICT DO NOTHING",
    )
    .execute(pool)
    .await
    .expect("canal de teste");
    let marca = tag();
    let login = format!("s{marca}");
    let person_id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("{marca}@test.local"))
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("pessoa de teste");
    let account_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, $2, $3) RETURNING id",
    )
    .bind(person_id)
    .bind(&login)
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("conta de teste");
    sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)")
        .bind(account_id)
        .execute(pool)
        .await
        .expect("carteira de teste");
    sqlx::query(
        "INSERT INTO content.content_version (id, version) VALUES (1, 1) ON CONFLICT DO NOTHING",
    )
    .execute(pool)
    .await
    .expect("versão de conteúdo");
    let character_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.character (account_id, slot, name, content_version)
         VALUES ($1, 0, $2, 1) RETURNING id",
    )
    .bind(account_id)
    .bind(&login)
    .fetch_one(pool)
    .await
    .expect("personagem de teste");
    Cenario {
        login,
        person_id,
        account_id,
        character_id,
    }
}

struct Preparo {
    base: String,
    runtime: tokio::runtime::Runtime,
    setup: PgPool,
    cenario: Cenario,
}

fn preparar() -> Option<Preparo> {
    let base = url_setup()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime de teste");
    let setup = runtime.block_on(async {
        PgPoolOptions::new()
            .max_connections(2)
            .connect(&base)
            .await
            .expect("conectar como superusuario")
    });
    let cenario = runtime.block_on(semear(&setup));
    Some(Preparo {
        base,
        runtime,
        setup,
        cenario,
    })
}

pub(crate) async fn limpar(pool: &PgPool, cenario: &Cenario) {
    sqlx::query("DELETE FROM game.session WHERE account_id = $1")
        .bind(cenario.account_id)
        .execute(pool)
        .await
        .expect("limpar sessão");
    sqlx::query("DELETE FROM game.character WHERE account_id = $1")
        .bind(cenario.account_id)
        .execute(pool)
        .await
        .expect("limpar personagem");
    sqlx::query("DELETE FROM game.account_wallet WHERE account_id = $1")
        .bind(cenario.account_id)
        .execute(pool)
        .await
        .expect("limpar carteira");
    sqlx::query("DELETE FROM game.account WHERE id = $1")
        .bind(cenario.account_id)
        .execute(pool)
        .await
        .expect("limpar conta");
    sqlx::query("DELETE FROM portal.person WHERE id = $1")
        .bind(cenario.person_id)
        .execute(pool)
        .await
        .expect("limpar pessoa");
}

#[test]
fn sessao_e_personagem_persistidos_no_caminho_de_producao() {
    let Some(Preparo {
        base,
        runtime,
        setup,
        cenario,
    }) = preparar()
    else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_pg não executado");
        return;
    };

    let adaptador = Arc::new(
        SessaoPostgres::abrir(&url_wyd_game(&base))
            .expect("abrir sessão de produção como wyd_game"),
    );
    let porta: Arc<dyn RepositorioSessao> = adaptador;
    let servico = SessoesDoCanal::nova(Arc::clone(&porta), Canal::novo(1, 1).expect("canal"));

    let aberta = servico
        .abrir_para_login(&cenario.login, 7662)
        .expect("abrir sessão real");
    let viva = porta
        .carregar_sessao(aberta.session_id)
        .expect("ler sessão")
        .expect("sessão gravada");
    assert_eq!(viva.account_id, cenario.conta());
    assert_eq!(
        (viva.group_id, viva.channel, viva.client_version),
        (1, 1, 7662)
    );
    assert!(viva.esta_viva());

    servico
        .selecionar_personagem(aberta.session_id, cenario.personagem())
        .expect("selecionar personagem real");
    let selecionada = porta
        .carregar_sessao(aberta.session_id)
        .expect("reler sessão")
        .expect("sessão existe");
    assert_eq!(selecionada.character_id, Some(cenario.personagem()));
    let personagem = porta
        .carregar_personagem(cenario.personagem(), cenario.conta())
        .expect("ler personagem")
        .expect("personagem gravado");
    assert_eq!(personagem.character_id, cenario.personagem());
    assert_eq!(personagem.account_id, cenario.conta());
    assert_eq!(personagem.deleted_at_ms, None);

    let erro = servico
        .liberar_sessao(aberta.session_id, ReleaseReason::Disconnect)
        .expect_err("release com personagem selecionado sem checkpoint deve diagnosticar");
    assert!(
        matches!(erro, ErroSessaoPersistida::CheckpointAusente { .. }),
        "erro: {erro:?}"
    );
    servico
        .liberar_sessao(aberta.session_id, ReleaseReason::Disconnect)
        .expect("release idempotente de sessão já liberada");
    let liberada = porta
        .carregar_sessao(aberta.session_id)
        .expect("reler sessão liberada")
        .expect("sessão existe");
    assert!(!liberada.esta_viva());
    assert!(liberada.released_at_ms.is_some());
    assert_eq!(liberada.released_reason, Some(ReleaseReason::Disconnect));

    let id = i64::try_from(aberta.session_id.get()).expect("sessão cabe em BIGINT");
    let gravado: (Option<i64>, Option<String>, Option<i64>) = runtime.block_on(async {
        sqlx::query_as(
            "SELECT character_id, released_reason, account_id FROM game.session WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&setup)
        .await
        .expect("linha real de game.session")
    });
    assert_eq!(gravado.0, Some(cenario.character_id));
    assert_eq!(gravado.1.as_deref(), Some("disconnect"));
    assert_eq!(gravado.2, Some(cenario.account_id));
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn release_real_do_cpsock_persiste_posicao_pelo_checkpoint() {
    let Some(Preparo {
        base,
        runtime,
        setup,
        cenario,
    }) = preparar()
    else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_pg não executado");
        return;
    };
    let sessao = Arc::new(
        SessaoPostgres::abrir(&url_wyd_game(&base))
            .expect("abrir sessão de produção como wyd_game"),
    );
    let porta: Arc<dyn RepositorioSessao> = Arc::clone(&sessao) as Arc<dyn RepositorioSessao>;
    let canal = Canal::novo(1, 1).expect("canal");
    let checkpoint = CheckpointPostgres::nova(Arc::clone(&sessao));
    let motor = MotorDoCanal::com_persistencia(&canal, checkpoint.clone());
    let relatorio: Arc<dyn RelatorioDePosicoes> = Arc::new(checkpoint.clone());
    let servico = SessoesDoCanal::com_checkpoint_e_relatorio(
        Arc::clone(&porta),
        canal,
        Arc::new(motor.clone()) as Arc<dyn CheckpointDeSessao>,
        relatorio,
    );
    let aberta = servico
        .abrir_para_login(&cenario.login, 7662)
        .expect("abrir sessão real");
    servico
        .selecionar_personagem(aberta.session_id, cenario.personagem())
        .expect("selecionar personagem real");
    let id = motor.spawn(Entidade {
        posicao: Ponto::novo(321, 654),
        deslocamento: Ponto::novo(0, 0),
        vida: 100,
    });
    checkpoint
        .vincular(id, aberta.session_id, cenario.conta(), cenario.personagem())
        .expect("vincular entidade");

    servico
        .liberar_sessao(aberta.session_id, ReleaseReason::Disconnect)
        .expect("release real com checkpoint");

    let gravado: (Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição gravada no personagem")
    });
    assert_eq!(
        gravado,
        (Some(321), Some(654), 1),
        "release real grava posição e incrementa a versão"
    );
    let sessao_db: (Option<i64>, Option<String>) = runtime.block_on(async {
        let id = i64::try_from(aberta.session_id.get()).expect("sessão cabe em BIGINT");
        sqlx::query_as("SELECT character_id, released_reason FROM game.session WHERE id = $1")
            .bind(id)
            .fetch_one(&setup)
            .await
            .expect("linha real de game.session")
    });
    assert_eq!(
        sessao_db,
        (Some(cenario.character_id), Some(String::from("disconnect")))
    );
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn ticks_com_entidade_vinculada_nao_gravam_antes_do_release_e_checkpoint_grava_no_release() {
    let Some(Preparo {
        base,
        runtime,
        setup,
        cenario,
    }) = preparar()
    else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_pg não executado");
        return;
    };
    let sessao = Arc::new(
        SessaoPostgres::abrir(&url_wyd_game(&base))
            .expect("abrir sessão de produção como wyd_game"),
    );
    let porta: Arc<dyn RepositorioSessao> = Arc::clone(&sessao) as Arc<dyn RepositorioSessao>;
    let canal = Canal::novo(1, 1).expect("canal");
    let checkpoint = CheckpointPostgres::nova(Arc::clone(&sessao));
    let mut motor = MotorDoCanal::com_persistencia(&canal, checkpoint.clone());
    let relatorio: Arc<dyn RelatorioDePosicoes> = Arc::new(checkpoint.clone());
    let servico = SessoesDoCanal::com_checkpoint_e_relatorio(
        Arc::clone(&porta),
        canal,
        Arc::new(motor.clone()) as Arc<dyn CheckpointDeSessao>,
        Arc::clone(&relatorio),
    );
    let aberta = servico
        .abrir_para_login(&cenario.login, 7662)
        .expect("abrir sessão real");
    servico
        .selecionar_personagem(aberta.session_id, cenario.personagem())
        .expect("selecionar personagem real");
    // Estado já persistido no banco, diferente do estado em memória pós-tick.
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET pos_x = 10, pos_y = 20, version = 3 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&setup)
            .await
            .expect("posição pré-existente do personagem")
    });
    let id = motor.spawn(Entidade {
        posicao: Ponto::novo(123, 456),
        deslocamento: Ponto::novo(0, 0),
        vida: 100,
    });
    checkpoint
        .vincular(id, aberta.session_id, cenario.conta(), cenario.personagem())
        .expect("vincular entidade");
    let inicial = format!("{}:123,456:0,0;", id.get());
    assert!(
        motor.resumo().contains(&inicial),
        "entidade nasce em memória em (123, 456): {}",
        motor.resumo()
    );

    let ticks_iniciais = motor.ticks();
    for _ in 0..100 {
        motor.avancar();
    }
    assert_eq!(motor.ticks(), ticks_iniciais + 100);
    // A cena do canal é 0×0 até o catálogo de mapas; o tick limita a posição a (0, 0).
    let pos_tick = format!("{}:0,0:0,0;", id.get());
    assert!(
        motor.resumo().contains(&pos_tick) && !motor.resumo().contains(&inicial),
        "estado em memória pós-tick difere do inicial: {}",
        motor.resumo()
    );
    assert_eq!(
        relatorio.gravadas_da_sessao(aberta.session_id),
        0,
        "tick não pode contar gravação de checkpoint"
    );
    let antes_do_release: (Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("personagem intacto após ticks")
    });
    assert_eq!(
        antes_do_release,
        (Some(10), Some(20), 3),
        "avanços de tick com entidade vinculada não alteram game.character antes do release"
    );

    servico
        .liberar_sessao(aberta.session_id, ReleaseReason::Disconnect)
        .expect("release real com checkpoint explícito");
    let depois_do_release: (Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição gravada pelo checkpoint no release")
    });
    assert_eq!(
        depois_do_release,
        (Some(0), Some(0), 4),
        "checkpoint explícito grava o estado pós-tick e incrementa a versão no release"
    );
    assert_eq!(
        relatorio.gravadas_da_sessao(aberta.session_id),
        0,
        "limpeza do release descarta a contagem da sessão"
    );
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn release_real_sem_posicao_persistida_devolve_diagnostico_explicito() {
    let Some(Preparo {
        base,
        runtime,
        setup,
        cenario,
    }) = preparar()
    else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_pg não executado");
        return;
    };
    let sessao = Arc::new(
        SessaoPostgres::abrir(&url_wyd_game(&base))
            .expect("abrir sessão de produção como wyd_game"),
    );
    let porta: Arc<dyn RepositorioSessao> = Arc::clone(&sessao) as Arc<dyn RepositorioSessao>;
    let canal = Canal::novo(1, 1).expect("canal");
    let checkpoint = CheckpointPostgres::nova(Arc::clone(&sessao));
    let motor = MotorDoCanal::com_persistencia(&canal, checkpoint.clone());
    let relatorio: Arc<dyn RelatorioDePosicoes> = Arc::new(checkpoint.clone());
    let servico = SessoesDoCanal::com_checkpoint_e_relatorio(
        Arc::clone(&porta),
        canal,
        Arc::new(motor.clone()) as Arc<dyn CheckpointDeSessao>,
        relatorio,
    );
    let aberta = servico
        .abrir_para_login(&cenario.login, 7662)
        .expect("abrir sessão real");
    servico
        .selecionar_personagem(aberta.session_id, cenario.personagem())
        .expect("selecionar personagem real");
    let outro = runtime.block_on(semear(&setup));
    let aberta_outro = servico
        .abrir_para_login(&outro.login, 7662)
        .expect("abrir outra sessão real");
    servico
        .selecionar_personagem(aberta_outro.session_id, outro.personagem())
        .expect("selecionar outro personagem real");
    let entidade_outro = motor.spawn(Entidade {
        posicao: Ponto::novo(20, 30),
        deslocamento: Ponto::novo(0, 0),
        vida: 100,
    });
    checkpoint
        .vincular(
            entidade_outro,
            aberta_outro.session_id,
            outro.conta(),
            outro.personagem(),
        )
        .expect("vincular entidade da outra sessão");

    let erro = servico
        .liberar_sessao(aberta.session_id, ReleaseReason::Disconnect)
        .expect_err("sem posição da própria sessão deve falhar");
    assert!(
        matches!(erro, ErroSessaoPersistida::CheckpointSemPosicao { .. }),
        "erro: {erro:?}"
    );
    assert!(erro.to_string().contains("nenhuma posição persistida"));

    let posicao: (Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição intacta no personagem")
    });
    assert_eq!(posicao, (None, None, 0));
    let posicao_outro: (Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, version FROM game.character WHERE id = $1")
            .bind(outro.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição da outra sessão gravada")
    });
    assert_eq!(
        posicao_outro,
        (Some(20), Some(30), 1),
        "checkpoint global gravou a outra sessão sem mascarar a sessão liberada"
    );
    servico
        .liberar_sessao(aberta_outro.session_id, ReleaseReason::Disconnect)
        .expect("release da outra sessão real");
    let sessao_outro_db: (Option<i64>, Option<String>) = runtime.block_on(async {
        let id = i64::try_from(aberta_outro.session_id.get()).expect("sessão cabe em BIGINT");
        sqlx::query_as("SELECT character_id, released_reason FROM game.session WHERE id = $1")
            .bind(id)
            .fetch_one(&setup)
            .await
            .expect("linha real da outra sessão")
    });
    assert_eq!(
        sessao_outro_db,
        (Some(outro.character_id), Some(String::from("disconnect")))
    );
    let sessao_db: (Option<i64>, Option<String>) = runtime.block_on(async {
        let id = i64::try_from(aberta.session_id.get()).expect("sessão cabe em BIGINT");
        sqlx::query_as("SELECT character_id, released_reason FROM game.session WHERE id = $1")
            .bind(id)
            .fetch_one(&setup)
            .await
            .expect("linha real de game.session")
    });
    assert_eq!(
        sessao_db,
        (Some(cenario.character_id), Some(String::from("disconnect")))
    );
    runtime.block_on(limpar(&setup, &cenario));
    runtime.block_on(limpar(&setup, &outro));
}

#[test]
fn duas_sessoes_liberadas_em_sequencia_sem_entidade_orfa_no_checkpoint() {
    let Some(Preparo {
        base,
        runtime,
        setup,
        cenario,
    }) = preparar()
    else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_pg não executado");
        return;
    };
    let outro = runtime.block_on(semear(&setup));
    runtime.block_on(async {
        sqlx::query("UPDATE game.character SET pos_x = 11, pos_y = 22, version = 0 WHERE id = $1")
            .bind(cenario.character_id)
            .execute(&setup)
            .await
            .expect("posição inicial da primeira sessão");
        sqlx::query("UPDATE game.character SET pos_x = 33, pos_y = 44, version = 0 WHERE id = $1")
            .bind(outro.character_id)
            .execute(&setup)
            .await
            .expect("posição inicial da segunda sessão");
    });
    let sessao = Arc::new(
        SessaoPostgres::abrir(&url_wyd_game(&base))
            .expect("abrir sessão de produção como wyd_game"),
    );
    let porta: Arc<dyn RepositorioSessao> = Arc::clone(&sessao) as Arc<dyn RepositorioSessao>;
    let canal = Canal::novo(1, 1).expect("canal");
    let checkpoint = CheckpointPostgres::nova(Arc::clone(&sessao));
    let motor = MotorDoCanal::com_persistencia(&canal, checkpoint.clone());
    let relatorio: Arc<dyn RelatorioDePosicoes> = Arc::new(checkpoint.clone());
    let presenca = Arc::new(PresencaDoCanal::nova(motor.clone(), checkpoint));
    let servico = SessoesDoCanal::com_checkpoint_e_relatorio(
        Arc::clone(&porta),
        canal,
        Arc::new(motor.clone()) as Arc<dyn CheckpointDeSessao>,
        Arc::clone(&relatorio),
    )
    .com_mundo(presenca);

    let primeira = servico
        .abrir_para_login(&cenario.login, 7662)
        .expect("abrir primeira sessão real");
    let segunda = servico
        .abrir_para_login(&outro.login, 7662)
        .expect("abrir segunda sessão real");
    servico
        .selecionar_personagem(primeira.session_id, cenario.personagem())
        .expect("selecionar personagem da primeira sessão");
    servico
        .selecionar_personagem(segunda.session_id, outro.personagem())
        .expect("selecionar personagem da segunda sessão");
    assert!(motor.resumo().contains(":11,22:"), "{}", motor.resumo());
    assert!(motor.resumo().contains(":33,44:"), "{}", motor.resumo());

    servico
        .liberar_sessao(primeira.session_id, ReleaseReason::Disconnect)
        .expect("release da primeira sessão grava o checkpoint");
    assert!(
        !motor.resumo().contains(":11,22:"),
        "entidade da primeira sessão removida do mundo: {}",
        motor.resumo()
    );
    assert!(
        motor.resumo().contains(":33,44:"),
        "entidade da segunda sessão preservada: {}",
        motor.resumo()
    );
    let pos_primeira: (Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição da primeira sessão gravada")
    });
    assert_eq!(pos_primeira, (Some(11), Some(22), 1));

    servico
        .liberar_sessao(segunda.session_id, ReleaseReason::Disconnect)
        .expect("release da segunda sessão não falha com entidade órfã");
    assert_eq!(
        motor.resumo().split("mundo=").nth(1),
        Some(""),
        "mundo vazio depois dos dois releases"
    );
    let pos_segunda: (Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, version FROM game.character WHERE id = $1")
            .bind(outro.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição da segunda sessão gravada")
    });
    assert_eq!(pos_segunda, (Some(33), Some(44), 2));
    assert_eq!(
        relatorio.gravadas_da_sessao(primeira.session_id),
        0,
        "contagem da primeira sessão limpa"
    );
    assert_eq!(
        relatorio.gravadas_da_sessao(segunda.session_id),
        0,
        "contagem da segunda sessão limpa"
    );
    runtime.block_on(limpar(&setup, &cenario));
    runtime.block_on(limpar(&setup, &outro));
}
