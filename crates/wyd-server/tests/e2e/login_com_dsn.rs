//! Login CPSock real com DSN `WYD_DB_URL_GAME` contra servidor já em execução.
//!
//! Complementa `tests/sistema/sessao_processo_pg.rs` (que sobe o binário) ao permitir exercitar
//! o stack Compose real sem subir outro processo: conecta no login CPSock via TCP, confere em
//! `game.session` a sessão viva da conta autenticada, consulta o personagem da conta pelo
//! adaptador de produção (`wyd_game`), seleciona o personagem pelo fio (`_MSG_CharacterLogin`),
//! lê `CNFCharacterLogin` + `CreateMob`, confere a seleção persistida em `game.session` e, ao
//! fechar o socket, espera o release gravado com `released_reason = 'disconnect'`. A espera lê o
//! banco e o socket, sem `sleep`.
//!
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, retorna sem rodar. O endereço do login vem de
//! `WYD_E2E_CPSOCK_BIND` (padrão `127.0.0.1:8281`); a conta e a senha são as do seed de dev
//! (`teste01`/`teste1234`). Apaga só a linha de sessão criada por este teste.

use std::env;
use std::io::Write;
use std::time::{Duration, Instant};

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use wyd_core::modelo::id::{AccountId, CharacterId};
use wyd_protocol::payload::{CNFAccountLogin, CNFCharacterLogin, CreateMob, WirePayload};
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::PROTOCOL_VERSION;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

use super::login_comum::{frame_character_login, ler_resposta, trocar_e_manter, CONTA, SENHA};

fn url_setup() -> Option<String> {
    env::var("WYD_SERVER_TEST_URL")
        .or_else(|_| env::var("WYD_DB_TEST_DSN"))
        .ok()
}

fn url_wyd_game(base: &str) -> String {
    let separador = if base.contains('?') { '&' } else { '?' };
    format!("{base}{separador}options=-c%20role%3Dwyd_game")
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime de teste")
}

fn abrir_pool(runtime: &tokio::runtime::Runtime, base: &str) -> PgPool {
    runtime.block_on(async {
        PgPoolOptions::new()
            .max_connections(2)
            .connect(base)
            .await
            .expect("conectar como superusuario")
    })
}

type LinhaSessao = (i64, i64, i16, i16, i32, bool, Option<String>, Option<i64>);

fn conferir_sessao_viva(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    account_id: i64,
) -> (i64, Vec<(i64, String, i16)>) {
    runtime.block_on(async {
        let sessao: LinhaSessao = sqlx::query_as(
            "SELECT id, account_id, group_id, channel, client_version,
                    released_at IS NOT NULL, released_reason, character_id
               FROM game.session
              WHERE account_id = $1
              ORDER BY id DESC
              LIMIT 1",
        )
        .bind(account_id)
        .fetch_one(setup)
        .await
        .expect("linha de game.session");
        assert_eq!(sessao.1, account_id);
        assert_eq!(
            (sessao.2, sessao.3, sessao.4),
            (1, 1, i32::from(PROTOCOL_VERSION)),
            "sessão aberta no canal 1 com a versão do cliente"
        );
        assert!(!sessao.5, "sessão recém-aberta está viva");
        assert!(sessao.6.is_none(), "sessão viva não tem motivo de release");
        assert!(sessao.7.is_none(), "login ainda não escolheu personagem");
        let personagens: Vec<(i64, String, i16)> = sqlx::query_as(
            "SELECT id, name, slot FROM game.character
              WHERE account_id = $1 AND deleted_at IS NULL
              ORDER BY slot",
        )
        .bind(account_id)
        .fetch_all(setup)
        .await
        .expect("personagens da conta");
        (sessao.0, personagens)
    })
}

fn esperar_release(setup: &PgPool, session_id: i64) -> (bool, Option<String>) {
    let runtime = runtime();
    runtime.block_on(async {
        let prazo = Instant::now() + Duration::from_secs(10);
        loop {
            let linha: (bool, Option<String>) = sqlx::query_as(
                "SELECT released_at IS NOT NULL, released_reason FROM game.session WHERE id = $1",
            )
            .bind(session_id)
            .fetch_one(setup)
            .await
            .expect("reler sessão liberada");
            if linha.0 {
                return linha;
            }
            assert!(
                Instant::now() < prazo,
                "release da sessão {session_id} não gravado em 10 s"
            );
            tokio::task::yield_now().await;
        }
    })
}

fn conferir_selecao_persistida(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    session_id: i64,
    character_id: i64,
) {
    runtime.block_on(async {
        let linha: (Option<i64>, bool) = sqlx::query_as(
            "SELECT character_id, released_at IS NOT NULL FROM game.session WHERE id = $1",
        )
        .bind(session_id)
        .fetch_one(setup)
        .await
        .expect("sessão após seleção");
        assert_eq!(
            linha.0,
            Some(character_id),
            "personagem persistido na sessão"
        );
        assert!(!linha.1, "sessão continua viva depois da entrada em cena");
    });
}

#[test]
fn login_real_com_dsn_abre_sessao_consulta_personagem_e_grava_release() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: login_com_dsn não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let endereco =
        env::var("WYD_E2E_CPSOCK_BIND").unwrap_or_else(|_| String::from("127.0.0.1:8281"));

    let (aceito, mut stream) = trocar_e_manter(&endereco, CONTA, SENHA);
    assert_eq!(
        aceito.opcode, 0x010a,
        "login real deve emitir CNFAccountLogin"
    );
    assert_eq!(aceito.pacote.len(), HEADER_SIZE + 1996);
    let cnf = CNFAccountLogin::decode_checked(&aceito.pacote).expect("CNFAccountLogin");
    assert_eq!(cnf.unknow_28, 1);
    assert_eq!(cnf.sel.name[3][..8], *b"Ca\xe7adora");
    assert_eq!(cnf.sel.coin[3], 500_000);
    assert_eq!(cnf.sel.equip[3][0].index, 1553);

    let account_id: i64 = runtime.block_on(async {
        sqlx::query_scalar("SELECT id FROM game.account WHERE login = $1 AND status = 'active'")
            .bind(CONTA)
            .fetch_one(&setup)
            .await
            .expect("conta ativa do seed")
    });
    let (session_id, personagens) = conferir_sessao_viva(&runtime, &setup, account_id);
    assert!(
        !personagens.is_empty(),
        "conta autenticada sem personagem consultável"
    );
    let (primeiro_id, _, _) = personagens[0];
    let conta = AccountId::novo(u64::try_from(account_id).expect("conta positiva"));
    let personagem = CharacterId::novo(u64::try_from(primeiro_id).expect("personagem positivo"));
    let adaptador =
        SessaoPostgres::abrir(&url_wyd_game(&base)).expect("abrir adaptador de produção");
    let consultado = adaptador
        .carregar_personagem(personagem, conta)
        .expect("consultar personagem pelo papel wyd_game")
        .expect("personagem da conta no banco real");
    assert_eq!(consultado.character_id, personagem);
    assert_eq!(consultado.account_id, conta);
    assert_eq!(consultado.deleted_at_ms, None);

    let cacadora = personagens
        .iter()
        .find(|(_, nome, slot)| *slot == 3 && nome == "Caçadora")
        .expect("Caçadora na vaga 3 do seed");
    let cacadora_id = cacadora.0;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout de seleção");
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    let cnf_personagem = ler_resposta(&mut stream);
    assert_eq!(
        cnf_personagem.opcode,
        CNFCharacterLogin::OPCODE.wire(),
        "seleção deve emitir CNFCharacterLogin"
    );
    assert_eq!(cnf_personagem.pacote.len(), CNFCharacterLogin::WIRE_LEN);
    assert_eq!(
        u16::from_le_bytes([cnf_personagem.pacote[6], cnf_personagem.pacote[7]]),
        30000
    );
    let cnf_cena =
        CNFCharacterLogin::decode_checked(&cnf_personagem.pacote).expect("CNFCharacterLogin");
    assert_eq!(&cnf_cena.mob.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(cnf_cena.slot, 3);
    assert!(cnf_cena.client_id > 0);
    assert_eq!(cnf_cena.mob.equip[0].index, 1553);
    assert_eq!(cnf_cena.mob.current_score.level, 250);
    assert_eq!(cnf_cena.mob.coin, 500_000);

    let mob = ler_resposta(&mut stream);
    assert_eq!(
        mob.opcode,
        CreateMob::OPCODE.wire(),
        "entrada em cena deve emitir CreateMob"
    );
    assert_eq!(mob.pacote.len(), CreateMob::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([mob.pacote[6], mob.pacote[7]]), 30000);
    let create = CreateMob::decode_checked(&mob.pacote).expect("CreateMob");
    assert_eq!(create.create_type, CreateMob::CREATE_JUST_ENTERED);
    assert_eq!(create.mob_id, cnf_cena.client_id);
    assert_eq!(&create.mob_name[..8], b"Ca\xe7adora");
    assert_eq!(create.equip[0], 1553);

    conferir_selecao_persistida(&runtime, &setup, session_id, cacadora_id);

    drop(stream);
    let (liberada, motivo) = esperar_release(&setup, session_id);
    assert!(liberada, "release grava released_at");
    assert_eq!(motivo.as_deref(), Some("disconnect"));
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE id = $1")
            .bind(session_id)
            .execute(&setup)
            .await
            .expect("limpar sessão do teste");
    });
}
