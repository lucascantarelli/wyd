//! Alvo `provision_pg` — provisionamento contra PostgreSQL real.
//!
//! O container do CI sobe sem papéis (`db-prepare.sh nenhum`); este alvo cria,
//! confere e remove os seis papéis do `gerar()`, sem escrever em `db/roles.sql`.

use std::str::FromStr;
use wyd_db::dsn::Dsn;
use wyd_db::provisionamento::adaptador::AdaptadorProvisionamento;
use wyd_db::provisionamento::dominio::plano::Plano;
use wyd_db::provisionamento::porta::{Aplicador, Catalogo};
use wyd_db::provisionamento::{executar, Comando, Relatorio, PAPEIS};

fn url() -> String {
    std::env::var("WYD_DB_TEST_URL").expect("WYD_DB_TEST_URL definido pelo CI")
}

/// Os dois cenários usam o **mesmo cluster**: papéis são objetos de cluster, e a limpeza de um
/// apagaria o papel que o outro acabou de criar. Rodar em paralelo dava `duplicate key …
/// pg_authid_rolname_index` na criação; a execução aqui é serial, como no alvo `runner_pg`.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn adapter() -> AdaptadorProvisionamento {
    let dsn = Dsn::from_str(&url()).expect("DSN de teste válida");
    AdaptadorProvisionamento::from_dsn(&dsn)
        .await
        .expect("adapter conecta como superusuário do container")
}

/// Remove os papéis do provisionamento para o teste começar do zero.
///
/// `DROP OWNED` vem antes porque `wyd_migrator` recebe `USAGE, CREATE` em
/// `public`; sem revogar o privilégio, `DROP ROLE` recusa o papel.
async fn limpar(adapter: &AdaptadorProvisionamento) {
    let revogar = "REVOKE wyd_owner FROM wyd_migrator;";
    let _ = adapter.apply(revogar).await;
    for papel in [
        "wyd_read",
        "wyd_admin",
        "wyd_portal",
        "wyd_game",
        "wyd_migrator",
        "wyd_owner",
    ] {
        let _ = adapter
            .apply(&format!("DROP OWNED BY {papel} CASCADE;"))
            .await;
        let _ = adapter
            .apply(&format!("DROP ROLE IF EXISTS {papel};"))
            .await;
    }
    let observado = adapter.observed().await.expect("catálogo após limpeza");
    let restantes: Vec<&str> = observado
        .iter()
        .filter(|papel| PAPEIS.iter().any(|esperado| esperado.name == papel.name))
        .map(|papel| papel.name.as_str())
        .collect();
    assert!(
        restantes.is_empty(),
        "limpeza deixou papéis do provisionamento: {restantes:?}"
    );
}

async fn planejar(adapter: &AdaptadorProvisionamento) -> Plano {
    match executar(Comando::Plano, adapter).await.expect("plan") {
        Relatorio::Planejado(plano) => plano,
        outro => panic!("plan devolveu {outro:?}"),
    }
}

async fn aplicar(adapter: &AdaptadorProvisionamento) -> usize {
    match executar(Comando::Aplicar, adapter).await.expect("apply") {
        Relatorio::Aplicado { steps } => steps,
        outro => panic!("apply devolveu {outro:?}"),
    }
}

#[tokio::test]
async fn apply_cria_os_seis_papeis_e_a_segunda_execucao_e_noop() {
    let _serial = SERIAL.lock().await;
    let adapter = adapter().await;
    limpar(&adapter).await;

    let plano = planejar(&adapter).await;
    assert!(plano.drifts.is_empty(), "cluster limpo não tem drift");
    assert_eq!(
        plano.steps.len(),
        PAPEIS.len() + 1,
        "seis criações e uma membership"
    );

    assert_eq!(aplicar(&adapter).await, PAPEIS.len() + 1);

    let observado = adapter.observed().await.expect("catálogo");
    for esperado in PAPEIS {
        let achado = observado
            .iter()
            .find(|papel| papel.name == esperado.name)
            .unwrap_or_else(|| panic!("papel {} não foi criado", esperado.name));
        assert_eq!(achado.login, esperado.login, "login de {}", esperado.name);
        for dono in esperado.member_of {
            assert!(
                achado.member_of.iter().any(|membro| membro == dono),
                "{} sem membership de {dono}",
                esperado.name
            );
        }
    }

    assert_eq!(aplicar(&adapter).await, 0, "reaplicar é no-op");

    match executar(Comando::Conferir, &adapter).await.expect("check") {
        Relatorio::Planejado(plano) => {
            assert!(plano.is_empty(), "check sem passo pendente");
            assert!(!plano.has_drift(), "check sem drift");
        }
        outro => panic!("check devolveu {outro:?}"),
    }

    limpar(&adapter).await;
    adapter.close().await;
}

#[tokio::test]
async fn login_divergente_bloqueia_apply_com_codigo_4_sem_alterar_papel() {
    let _serial = SERIAL.lock().await;
    let adapter = adapter().await;
    limpar(&adapter).await;
    assert_eq!(aplicar(&adapter).await, PAPEIS.len() + 1);

    adapter
        .apply("ALTER ROLE wyd_game NOLOGIN;")
        .await
        .expect("força o drift de login");

    let erro = executar(Comando::Aplicar, &adapter)
        .await
        .expect_err("apply recusa drift");
    assert_eq!(erro.exit_code(), 4, "drift é código 4");

    let observado = adapter.observed().await.expect("catálogo");
    let migrator = observado
        .iter()
        .find(|papel| papel.name == "wyd_migrator")
        .expect("migrator existe");
    assert!(
        migrator.member_of.iter().any(|dono| dono == "wyd_owner"),
        "apply bloqueado não desfaz a membership"
    );
    let game = observado
        .iter()
        .find(|papel| papel.name == "wyd_game")
        .expect("game existe");
    assert!(!game.login, "o papel divergente não é alterado por apply");

    limpar(&adapter).await;
    adapter.close().await;
}
