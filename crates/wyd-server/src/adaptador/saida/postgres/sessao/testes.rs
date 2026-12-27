//! Testes do adaptador PostgreSQL de sessão sem servidor real.

use std::time::Duration;

use sqlx::postgres::PgPoolOptions;

use super::*;
use crate::porta::repositorio_sessao::RepositorioSessao;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::sessao::ReleaseReason;
use wyd_core::porta::core_repository::StoreError;

fn sem_servidor() -> SessaoPostgres {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .expect("runtime");
    let pool = runtime.block_on(async {
        PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_millis(100))
            .connect_lazy("postgres://127.0.0.1:1/wyd")
            .expect("pool")
    });
    SessaoPostgres {
        pool,
        runtime: Some(runtime),
    }
}

#[tokio::test]
async fn conectar_sem_servidor_devolve_erro() {
    assert!(SessaoPostgres::conectar("postgres://127.0.0.1:1/wyd")
        .await
        .is_err());
}

#[test]
fn banco_alcancavel_falha_rapidamente_sem_servidor() {
    assert!(!sem_servidor().banco_alcancavel());
    let adaptador = SessaoPostgres::abrir("postgres://127.0.0.1:1/wyd")
        .expect("pool preguiçoso não exige servidor no boot");
    assert!(!adaptador.banco_alcancavel());
}

#[test]
fn abrir_sem_servidor_falha_na_primeira_consulta() {
    let adaptador = SessaoPostgres::abrir("postgres://127.0.0.1:1/wyd")
        .expect("pool preguiçoso não exige servidor no boot");
    let indisponivel = |erro: StoreError| {
        assert!(matches!(erro, StoreError::Unavailable { .. }), "{erro:?}");
    };
    indisponivel(adaptador.conta_por_login("teste01").expect_err("conta"));
    let curto = sem_servidor();
    indisponivel(
        curto
            .abrir_sessao(AccountId::novo(1), 1, 1, 7662)
            .expect_err("abertura"),
    );
    indisponivel(
        curto
            .selecionar_personagem(SessionId::novo(1), AccountId::novo(1), CharacterId::novo(1))
            .expect_err("seleção"),
    );
    indisponivel(
        curto
            .liberar_sessao(SessionId::novo(1), ReleaseReason::Disconnect)
            .expect_err("liberação"),
    );
    indisponivel(
        curto
            .carregar_sessao(SessionId::novo(1))
            .expect_err("leitura de sessão"),
    );
    indisponivel(
        curto
            .carregar_personagem(CharacterId::novo(1), AccountId::novo(1))
            .expect_err("leitura de personagem"),
    );
    indisponivel(
        curto
            .listar_personagens(AccountId::novo(1))
            .expect_err("listagem de personagens"),
    );
    indisponivel(
        curto
            .estado_do_canal(1, 1)
            .expect_err("configuração do canal"),
    );
    indisponivel(
        curto
            .abrir_sessao_com_troca(AccountId::novo(1), 1, 1, 7662, [0u8; 32], 0)
            .expect_err("abertura com troca"),
    );
}

#[test]
fn abrir_com_url_invalida_devolve_erro_sem_vazar_dsn() {
    let erro = SessaoPostgres::abrir("postgres://usuario:segredo@[::1/wyd")
        .err()
        .expect("URL inválida falha no boot");
    assert!(erro.contains("URL inválida"), "{erro}");
    assert!(!erro.contains("segredo"), "{erro}");
}
