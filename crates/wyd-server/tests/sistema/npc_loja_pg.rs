#![cfg(feature = "pg")]

//! Leitura real de `content.npc_shop_item` e boot fail-closed com PostgreSQL 17.
//!
//! O primeiro teste usa o adaptador de produção (`SessaoPostgres` + `NpcsPostgres`) como
//! `wyd_game` e compara os itens de loja lidos com as linhas reais de
//! `content.npc_shop_item` dos NPCs habilitados do mapa 0. O segundo prova que o processo
//! não sobe sem carregar esse conteúdo: com uma DSN do mesmo PostgreSQL apontando para um
//! banco inexistente, a leitura falha e o `wyd-server` encerra com
//! `motivo=persistencia_canal erro=conteúdo de NPCs`.
//!
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, os testes retornam sem rodar; o comando com
//! PostgreSQL descartável e seeds é o que os exercita.

use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use sqlx::{PgPool, Row};
use wyd_server::adaptador::saida::postgres::npc::NpcsPostgres;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::aplicacao::conteudo_npc::carregar_mapa_com_loja;
use wyd_server::dominio::npc::{ErroNpc, LinhaDeLoja, MAPA_ARMIA};
use wyd_server::porta::npc::FonteDeNpcs;

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};

fn marca() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    format!("{:x}{:x}", std::process::id(), nanos)
}

async fn linhas_de_loja_do_banco(pool: &PgPool) -> Vec<LinhaDeLoja> {
    let linhas = sqlx::query(
        "SELECT s.npc_id, s.slot, s.item_index,
                s.eff1, s.effv1, s.eff2, s.effv2, s.eff3, s.effv3, s.quantity
           FROM content.npc_shop_item s
           JOIN content.npc_definition d ON d.id = s.npc_id
          WHERE d.enabled AND d.map_id = $1
          ORDER BY s.npc_id, s.slot",
    )
    .bind(MAPA_ARMIA)
    .fetch_all(pool)
    .await
    .expect("ler content.npc_shop_item real");
    linhas
        .iter()
        .map(|linha| LinhaDeLoja {
            npc_id: linha.get("npc_id"),
            slot: linha.get("slot"),
            item_index: linha.get("item_index"),
            efeitos: [
                [linha.get("eff1"), linha.get("effv1")],
                [linha.get("eff2"), linha.get("effv2")],
                [linha.get("eff3"), linha.get("effv3")],
            ],
            quantity: linha.get("quantity"),
        })
        .collect()
}

/// DSN do mesmo PostgreSQL com o banco trocado por um nome inexistente.
fn dsn_com_banco_inexistente(base: &str) -> String {
    let (corpo, consulta) = match base.split_once('?') {
        Some((corpo, consulta)) => (corpo, Some(consulta)),
        None => (base, None),
    };
    let corte = corpo.rfind('/').expect("DSN com banco");
    let mut dsn = format!("{}/wyd_inexistente_{}", &corpo[..corte], marca());
    if let Some(consulta) = consulta {
        dsn.push('?');
        dsn.push_str(consulta);
    }
    dsn
}

#[test]
fn le_content_npc_shop_item_real_do_postgres() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: leitura de npc_shop_item não executada");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let esperadas = runtime.block_on(linhas_de_loja_do_banco(&pool));
    assert!(
        !esperadas.is_empty(),
        "o banco de teste precisa dos seeds de content.npc_shop_item"
    );
    let sessao =
        Arc::new(SessaoPostgres::abrir(&url_wyd_game(&base)).expect("abrir sessão como wyd_game"));
    let fonte = NpcsPostgres::nova(sessao);

    let conteudo = fonte
        .npcs_do_mapa(MAPA_ARMIA)
        .expect("ler conteúdo de NPCs como wyd_game");
    assert_eq!(
        conteudo.linhas_de_loja, esperadas,
        "adaptador e consulta direta devem ler as mesmas linhas de npc_shop_item"
    );

    let (npcs, catalogo) =
        carregar_mapa_com_loja(MAPA_ARMIA, &fonte).expect("carregar mapa com loja");
    assert!(!npcs.is_empty(), "mapa 0 deve ter NPCs habilitados");
    let total_loja: usize = npcs.iter().map(|npc| npc.loja.len()).sum();
    assert_eq!(
        total_loja,
        esperadas.len(),
        "todos os itens de loja do mapa 0 devem chegar aos NPCs prontos"
    );
    assert!(
        catalogo.total() > 0,
        "catálogo deve carregar itens habilitados"
    );
}

#[test]
fn boot_falha_fechado_quando_conteudo_de_npc_nao_carrega_no_postgres() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: boot fail-closed não executado");
        return;
    };
    let dsn_falho = dsn_com_banco_inexistente(&base);

    let sessao = SessaoPostgres::abrir(&dsn_falho).expect("pool preguiçoso com DSN válida");
    let fonte = NpcsPostgres::nova(Arc::new(sessao));
    let erro = carregar_mapa_com_loja(MAPA_ARMIA, &fonte)
        .expect_err("banco ausente deve recusar o conteúdo");
    assert!(
        matches!(erro, ErroNpc::Fonte(_)),
        "erro de leitura deve virar ErroNpc::Fonte: {erro:?}"
    );

    let (_pasta, contas) = super::sessao_processo_pg::preparar_contas(&format!("b{}", marca()));
    let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
    comando
        .env("WYD_SERVER_GROUP_ID", "1")
        .env("WYD_SERVER_CHANNEL", "1")
        .env("WYD_SERVER_HEALTH_BIND", "127.0.0.1:0")
        .env("WYD_SERVER_METRICS_BIND", "127.0.0.1:0")
        .env("WYD_SERVER_GAME_BIND", "127.0.0.1:0")
        .env("WYD_SERVER_CPSOCK_BIND", "127.0.0.1:0")
        .env("WYD_SERVER_ACCOUNTS", &contas)
        .env(
            "WYD_SERVER_FEATURES",
            "login,game,metrics,-control,-delivery",
        )
        .env("WYD_DB_URL_GAME", &dsn_falho)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut filho = comando.spawn().expect("subir o wyd-server");
    let prazo = Instant::now() + Duration::from_secs(20);
    let status = loop {
        if let Some(status) = filho.try_wait().expect("esperar o wyd-server") {
            break status;
        }
        if Instant::now() >= prazo {
            let _ = filho.kill();
            let _ = filho.wait();
            panic!("boot fail-closed não encerrou em 20 s");
        }
        std::thread::yield_now();
    };
    let mut stdout = String::new();
    if let Some(mut saida) = filho.stdout.take() {
        saida.read_to_string(&mut stdout).expect("stdout do boot");
    }
    let mut stderr = String::new();
    if let Some(mut erro) = filho.stderr.take() {
        erro.read_to_string(&mut stderr).expect("stderr do boot");
    }
    assert!(!status.success(), "boot fail-closed deve sair com erro");
    assert!(
        stderr.contains("event=fatal motivo=persistencia_canal erro=conteúdo de NPCs"),
        "stderr sem o fatal esperado: {stderr}"
    );
    assert!(
        !stdout.contains("event=start"),
        "boot fail-closed não pode anunciar início: {stdout}"
    );
}
