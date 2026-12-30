//! Login CPSock real com DSN `WYD_DB_URL_GAME` contra servidores já em execução.
//!
//! Complementa `tests/sistema/sessao_processo_pg.rs` (que sobe o binário) ao permitir exercitar
//! o stack Compose real sem subir outro processo: conecta no login CPSock via TCP de cada canal,
//! confere em `game.session` a sessão viva da conta autenticada, consulta o personagem da conta
//! pelo adaptador de produção (`wyd_game`), seleciona o personagem pelo fio (`_MSG_CharacterLogin`),
//! lê `CNFCharacterLogin` + `CreateMob`, envia um passo `Action` (posição resultante limitada à cena
//! e `ClientTick` ecoado), confere a seleção persistida em `game.session` e, ao fechar o socket,
//! espera o release gravado com `released_reason = 'disconnect'` e a posição do personagem gravada
//! pelo checkpoint real. A espera fecha a escrita do socket e lê até o EOF do servidor após o
//! release, sem `sleep`; depois confere o banco.
//!
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` ou sem os endereços explícitos dos dois canais
//! (`WYD_E2E_CPSOCK_BIND_CANAL1` e `WYD_E2E_CPSOCK_BIND_CANAL2`), retorna sem rodar: uma DSN de
//! teste sozinha não pode apontar para um servidor externo alheio ao banco nem para o endereço do
//! `login_do_binario`. A conta padrão é a conta oficial `admin1` (vaga 0, Mortal `Aegis`), com
//! senha em `WYD_E2E_ADMIN_PASSWORD` ou `WYD_ADMIN_ACCOUNTS_PASSWORD`; sem ela, retorna sem rodar.
//! `WYD_E2E_ADMIN_USER` permite escolher outra conta oficial. Quando a
//! conta tem `pin_hash` em `game.account` (seed com PIN), o teste envia `_MSG_AccountSecure` com o
//! PIN de `WYD_SERVER_LOGIN_PIN` antes da seleção; sem esse PIN, retorna sem rodar e não zera o
//! `pin_hash` do banco. Apaga só a linha de sessão criada por este teste em cada canal e confere
//! que ela saiu do banco.

use std::env;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::Duration;

use sqlx::PgPool;
use wyd_core::modelo::id::{AccountId, CharacterId};
use wyd_protocol::payload::{Action, CNFAccountLogin, CreateMob, WirePayload};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;
use wyd_protocol::PROTOCOL_VERSION;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::porta::repositorio_sessao::RepositorioSessao;

use super::login_comum::{
    abrir_pool, frame_action, frame_pin, ler_resposta, runtime, selecionar_personagem,
    sessao_por_conta, trocar_e_manter, url_setup, url_wyd_game, CORPO_CNF, LOGIN_COMPARTILHADO,
};

fn credencial_oficial() -> Option<(String, String)> {
    let conta = env::var("WYD_E2E_ADMIN_USER").unwrap_or_else(|_| "admin1".to_owned());
    let senha = env::var("WYD_E2E_ADMIN_PASSWORD")
        .ok()
        .or_else(|| env::var("WYD_ADMIN_ACCOUNTS_PASSWORD").ok())?;
    Some((conta, senha))
}

const ENV_CANAL_1: &str = "WYD_E2E_CPSOCK_BIND_CANAL1";
const ENV_CANAL_2: &str = "WYD_E2E_CPSOCK_BIND_CANAL2";
const ENV_PIN: &str = "WYD_SERVER_LOGIN_PIN";

fn endereco_explicito(variavel: &str) -> Option<String> {
    env::var(variavel)
        .ok()
        .filter(|valor| !valor.trim().is_empty())
}

fn conferir_sessao_viva(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    account_id: i64,
    canal: i16,
    rotulo: &str,
) -> (i64, Vec<(i64, String, i16)>) {
    let sessao = runtime.block_on(sessao_por_conta(setup, account_id));
    assert_eq!(sessao.1, account_id, "{rotulo}: conta da sessão");
    assert_eq!(
        (sessao.2, sessao.3, sessao.4),
        (1, canal, i32::from(PROTOCOL_VERSION)),
        "{rotulo}: sessão aberta no canal {canal} com a versão do cliente"
    );
    assert!(!sessao.5, "{rotulo}: sessão recém-aberta está viva");
    assert!(
        sessao.6.is_none(),
        "{rotulo}: sessão viva não tem motivo de release"
    );
    assert!(
        sessao.7.is_none(),
        "{rotulo}: login ainda não escolheu personagem"
    );
    let personagens: Vec<(i64, String, i16)> = runtime.block_on(async {
        sqlx::query_as(
            "SELECT id, name, slot FROM game.character
              WHERE account_id = $1 AND deleted_at IS NULL
              ORDER BY slot",
        )
        .bind(account_id)
        .fetch_all(setup)
        .await
        .expect("personagens da conta")
    });
    (sessao.0, personagens)
}

fn fechar_sessao_e_esperar_release(stream: &mut TcpStream, rotulo: &str) {
    stream.shutdown(Shutdown::Write).expect("encerrar escrita");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout de release");
    let mut resto = [0u8; 1];
    match stream.read(&mut resto) {
        Ok(0) => {}
        Ok(_) => panic!("{rotulo}: bytes inesperados depois do passo"),
        Err(erro) => panic!("{rotulo}: servidor não fechou a conexão após o release: {erro}"),
    }
}

fn conferir_selecao_persistida(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    account_id: i64,
    session_id: i64,
    character_id: i64,
    rotulo: &str,
) {
    let sessao = runtime.block_on(sessao_por_conta(setup, account_id));
    assert_eq!(
        sessao.0, session_id,
        "{rotulo}: mesma sessão após a seleção"
    );
    assert_eq!(
        sessao.7,
        Some(character_id),
        "{rotulo}: personagem persistido na sessão"
    );
    assert!(
        !sessao.5,
        "{rotulo}: sessão continua viva depois da entrada em cena"
    );
}

fn passo_esperado(pos_x: i16, pos_y: i16, alvo_x: i16, alvo_y: i16) -> (i16, i16) {
    fn eixo(atual: i16, alvo: i16) -> i16 {
        let delta = i32::from(alvo) - i32::from(atual);
        // O seed tem attack_run 82 (nibble baixo 2); o speed 4 do frame de teste é
        // limitado ao passo autoritativo 2 pelo servidor.
        let magnitude = delta.abs().min(2);
        let novo = i32::from(atual) + magnitude * delta.signum();
        i16::try_from(novo.clamp(0, 4095)).unwrap_or(0)
    }
    (eixo(pos_x, alvo_x), eixo(pos_y, alvo_y))
}

struct AlvoCanal<'a> {
    endereco: &'a str,
    conta: &'a str,
    senha: &'a str,
    canal: i16,
    pin: Option<&'a str>,
    rotulo: &'a str,
}

fn provar_canal(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    adaptador: &SessaoPostgres,
    alvo: AlvoCanal<'_>,
) {
    let AlvoCanal {
        endereco,
        conta,
        senha,
        canal,
        pin,
        rotulo,
    } = alvo;
    let (aceito, mut stream) = trocar_e_manter(endereco, conta, senha);
    assert_eq!(
        aceito.opcode,
        CNFAccountLogin::OPCODE.wire(),
        "{rotulo}: login real deve emitir CNFAccountLogin"
    );
    assert_eq!(aceito.pacote.len(), HEADER_SIZE + CORPO_CNF, "{rotulo}");
    let cnf = CNFAccountLogin::decode_checked(&aceito.pacote).expect("CNFAccountLogin");
    assert_eq!(cnf.unknow_28, 1, "{rotulo}");
    assert_eq!(&cnf.sel.name[0][..5], b"Aegis", "{rotulo}");
    assert_eq!(cnf.sel.coin[0], 1_000_000_000, "{rotulo}");
    assert_eq!(cnf.sel.equip[0][0].index, 1, "{rotulo}: rosto no slot 0");
    assert_eq!(cnf.sel.equip[0][1].index, 3801, "{rotulo}: elmo no slot 1");
    assert_eq!(
        cnf.sel.equip[0][14].index, 3988,
        "{rotulo}: Klazedale(30dias) temporaria no Mortal"
    );
    assert_eq!(
        (cnf.sel.equip[1][1].index, cnf.sel.equip[1][14].index),
        (0, 3990),
        "{rotulo}: Arch sem elmo no slot 1 e com montaria no slot 14"
    );
    assert_eq!(cnf.sel.score[0].level, 400, "{rotulo}");

    if let Some(pin) = pin {
        stream
            .write_all(&frame_pin(pin.as_bytes(), 0))
            .expect("AccountSecure do PIN");
        let resposta = ler_resposta(&mut stream);
        assert_eq!(
            resposta.opcode,
            Opcode::AccountSecure.wire(),
            "{rotulo}: PIN da conta semeada deve ser aceito"
        );
        assert_eq!(
            resposta.pacote.len(),
            HEADER_SIZE,
            "{rotulo}: aceite do PIN é header-only"
        );
    }

    let account_id: i64 = runtime.block_on(async {
        sqlx::query_scalar("SELECT id FROM game.account WHERE login = $1 AND status = 'active'")
            .bind(conta)
            .fetch_one(setup)
            .await
            .expect("conta ativa do seed")
    });
    let (session_id, personagens) = conferir_sessao_viva(runtime, setup, account_id, canal, rotulo);
    assert_eq!(
        personagens.len(),
        2,
        "{rotulo}: duas vagas oficiais ocupadas"
    );
    let (primeiro_id, _, _) = personagens[0];
    let conta = AccountId::novo(u64::try_from(account_id).expect("conta positiva"));
    let personagem = CharacterId::novo(u64::try_from(primeiro_id).expect("personagem positivo"));
    let consultado = adaptador
        .carregar_personagem(personagem, conta)
        .expect("consultar personagem pelo papel wyd_game")
        .expect("personagem da conta no banco real");
    assert_eq!(consultado.character_id, personagem, "{rotulo}");
    assert_eq!(consultado.account_id, conta, "{rotulo}");
    assert_eq!(consultado.deleted_at_ms, None, "{rotulo}");

    let aegis_id = primeiro_id;
    let versao_antes: i64 = runtime.block_on(async {
        sqlx::query_scalar("SELECT version FROM game.character WHERE id = $1")
            .bind(aegis_id)
            .fetch_one(setup)
            .await
            .expect("versão do personagem antes do passo")
    });
    let (cnf_cena, create) = selecionar_personagem(&mut stream, 0);
    assert_eq!(&cnf_cena.mob.mob_name[..5], b"Aegis", "{rotulo}");
    assert_eq!(cnf_cena.mob.mob_name[12], 75, "{rotulo}: PK neutro");
    assert_eq!(cnf_cena.slot, 0, "{rotulo}");
    assert!(cnf_cena.client_id > 0, "{rotulo}");
    assert_eq!(cnf_cena.mob.equip[0].index, 1, "{rotulo}: rosto no slot 0");
    assert_eq!(cnf_cena.mob.equip[1].index, 3801, "{rotulo}");
    assert_eq!(cnf_cena.mob.current_score.level, 400, "{rotulo}");
    assert_eq!(cnf_cena.mob.coin, 1_000_000_000, "{rotulo}");
    assert_eq!(
        create.create_type,
        CreateMob::CREATE_JUST_ENTERED,
        "{rotulo}"
    );
    assert_eq!(create.mob_id, cnf_cena.client_id, "{rotulo}");
    assert_eq!(&create.mob_name[..5], b"Aegis", "{rotulo}");
    assert_eq!(create.mob_name[12], 75, "{rotulo}: PK neutro");
    assert_eq!(create.equip[0], 1, "{rotulo}: rosto no slot 0");
    assert_eq!(create.equip[1], 3801, "{rotulo}");
    assert_eq!(create.level, 400, "{rotulo}");

    let tick_passo = 77;
    stream
        .write_all(&frame_action(
            cnf_cena.pos_x,
            cnf_cena.pos_y,
            7,
            9,
            tick_passo,
        ))
        .expect("Action do passo");
    let passo = ler_resposta(&mut stream);
    assert_eq!(
        passo.opcode,
        Action::OPCODE.wire(),
        "{rotulo}: passo deve responder Action"
    );
    assert_eq!(passo.pacote.len(), Action::WIRE_LEN, "{rotulo}");
    let cabecalho_passo = Header::decode(&passo.pacote).expect("cabeçalho do passo");
    assert_eq!(cabecalho_passo.id, 30000, "{rotulo}: resposta de cena");
    assert_eq!(
        cabecalho_passo.client_tick, tick_passo,
        "{rotulo}: ClientTick ecoado no resultado"
    );
    let passo = Action::decode_checked(&passo.pacote).expect("Action de resposta");
    let esperado = passo_esperado(cnf_cena.pos_x, cnf_cena.pos_y, 7, 9);
    assert_eq!(
        (passo.pos_x, passo.pos_y),
        esperado,
        "{rotulo}: o passo anda dentro do mapa real 4096×4096"
    );
    assert_eq!((passo.target_x, passo.target_y), esperado, "{rotulo}");
    assert_eq!(
        passo.speed, 2,
        "{rotulo}: speed 4 do cliente limitado ao attack_run 82 do seed"
    );

    conferir_selecao_persistida(runtime, setup, account_id, session_id, aegis_id, rotulo);

    fechar_sessao_e_esperar_release(&mut stream, rotulo);
    let liberada = runtime.block_on(sessao_por_conta(setup, account_id));
    assert_eq!(
        liberada.0, session_id,
        "{rotulo}: sessão liberada é a mesma da seleção"
    );
    assert!(liberada.5, "{rotulo}: release grava released_at");
    assert_eq!(
        liberada.6.as_deref(),
        Some("disconnect"),
        "{rotulo}: motivo do release"
    );
    assert_eq!(
        liberada.7,
        Some(aegis_id),
        "{rotulo}: personagem permanece na sessão liberada"
    );
    let (pos_depois_x, pos_depois_y, versao_depois): (Option<i16>, Option<i16>, i64) = runtime
        .block_on(async {
            sqlx::query_as("SELECT pos_x, pos_y, version FROM game.character WHERE id = $1")
                .bind(aegis_id)
                .fetch_one(setup)
                .await
                .expect("personagem depois do release")
        });
    assert_eq!(
        (pos_depois_x, pos_depois_y),
        (Some(esperado.0), Some(esperado.1)),
        "{rotulo}: checkpoint real grava a posição do passo no release"
    );
    assert_eq!(
        versao_depois,
        versao_antes + 1,
        "{rotulo}: checkpoint incrementa a versão do personagem"
    );
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE id = $1")
            .bind(session_id)
            .execute(setup)
            .await
            .expect("limpar sessão do teste");
        let restantes: i64 = sqlx::query_scalar("SELECT count(*) FROM game.session WHERE id = $1")
            .bind(session_id)
            .fetch_one(setup)
            .await
            .expect("conferir sessão removida");
        assert_eq!(restantes, 0, "{rotulo}: sessão do teste removida");
    });
}

#[test]
fn login_real_com_dsn_abre_sessao_consulta_personagem_e_grava_release() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL/WYD_DB_TEST_DSN ausente: login_com_dsn não executado");
        return;
    };
    let Some((conta, senha)) = credencial_oficial() else {
        eprintln!("WYD_E2E_ADMIN_PASSWORD/WYD_ADMIN_ACCOUNTS_PASSWORD ausente: login_com_dsn não executado");
        return;
    };
    let Some(canal_1) = endereco_explicito(ENV_CANAL_1) else {
        eprintln!("{ENV_CANAL_1} ausente: login_com_dsn não executado");
        return;
    };
    let Some(canal_2) = endereco_explicito(ENV_CANAL_2) else {
        eprintln!("{ENV_CANAL_2} ausente: login_com_dsn não executado");
        return;
    };
    assert_ne!(
        canal_1, canal_2,
        "os canais 1 e 2 exigem endereços distintos"
    );
    let _guard = LOGIN_COMPARTILHADO
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let adaptador =
        SessaoPostgres::abrir(&url_wyd_game(&base)).expect("abrir adaptador de produção");

    let tem_pin: bool = runtime.block_on(async {
        sqlx::query_scalar(
            "SELECT pin_hash IS NOT NULL FROM game.account
              WHERE login = $1 AND status = 'active'",
        )
        .bind(&conta)
        .fetch_one(&setup)
        .await
        .expect("pin_hash da conta ativa do seed")
    });
    let pin = if tem_pin {
        let Some(pin) = endereco_explicito(ENV_PIN) else {
            eprintln!(
                "{ENV_PIN} ausente com PIN cadastrado na conta {conta}: login_com_dsn não executado"
            );
            return;
        };
        Some(pin)
    } else {
        None
    };

    for (rotulo, canal, endereco) in [("canal 1", 1, canal_1), ("canal 2", 2, canal_2)] {
        provar_canal(
            &runtime,
            &setup,
            &adaptador,
            AlvoCanal {
                endereco: &endereco,
                conta: &conta,
                senha: &senha,
                canal,
                pin: pin.as_deref(),
                rotulo,
            },
        );
    }
}
