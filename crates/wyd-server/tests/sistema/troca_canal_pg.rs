#![cfg(feature = "pg")]

//! Troca de canal em jogo (`/srv`) entre processos reais e PostgreSQL 17.
//!
//! Prova a rejeição de token reutilizado (inclusive após reinício do processo destino), o
//! consumo durável e atômico em `game.channel_handoff` e a recusa de destino desabilitado, em
//! manutenção ou lotado segundo `game.server_channel`.

use std::io::{Read, Write};

use wyd_protocol::payload::{CNFAccountLogin, DBCNFServerChange, MessagePanel, WirePayload};
use wyd_protocol::wire::header::HEADER_SIZE;

use super::login_comum::{
    abrir_pool, frame_login_token, frame_whisper, ler_entrada_em_cena, ler_resposta, runtime,
    selecionar_personagem, trocar_e_manter, trocar_frame_e_manter, url_setup, url_wyd_game, SENHA,
};
use super::sessao_pg::{limpar, semear};
use super::sessao_processo_pg::{
    conferir_estado_no_fio, estado_personagem_json, preparar_contas, semear_estado_personagem,
    sessoes_da_conta, sessoes_vivas, Processo, CANAL_DOIS,
};

fn serializar_canal_dois() -> std::sync::MutexGuard<'static, ()> {
    CANAL_DOIS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

const CHAVE: &str = "chave-e2e-da-troca";
const FEATURES: &str = "login,metrics,-game,-control,-delivery";

async fn definir_canal(
    pool: &sqlx::PgPool,
    canal: i16,
    enabled: bool,
    maintenance: bool,
    max_players: i32,
) {
    sqlx::query(
        "UPDATE game.server_channel
            SET enabled = $2, maintenance = $3, max_players = $4
          WHERE group_id = 1 AND channel = $1",
    )
    .bind(canal)
    .bind(enabled)
    .bind(maintenance)
    .bind(max_players)
    .execute(pool)
    .await
    .expect("configurar canal de teste");
}

async fn token_consumido(pool: &sqlx::PgPool, token: &str) -> bool {
    let digest = wyd_server::dominio::troca_canal::digest(token);
    sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM game.channel_handoff WHERE token_digest = $1)")
        .bind(digest.as_slice())
        .fetch_one(pool)
        .await
        .expect("consultar consumo do token")
}

async fn limpar_token(pool: &sqlx::PgPool, token: &str) {
    let digest = wyd_server::dominio::troca_canal::digest(token);
    sqlx::query("DELETE FROM game.channel_handoff WHERE token_digest = $1")
        .bind(digest.as_slice())
        .execute(pool)
        .await
        .expect("limpar consumo do token");
}

fn texto_painel(pacote: &[u8]) -> String {
    let painel = MessagePanel::decode_checked(pacote).expect("MessagePanel");
    String::from_utf8_lossy(wyd_protocol::nul_trimmed(&painel.text)).into_owned()
}

#[test]
fn processo_real_rejeita_token_reutilizado_inclusive_apos_reinicio_do_destino() {
    let _guard = serializar_canal_dois();
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: replay de troca não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(semear_estado_personagem(&setup, cenario.character_id));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let dsn = url_wyd_game(&base);
    let processo1 = Processo::subir_com(&contas, &dsn, 1, Some(CHAVE), FEATURES);
    let processo2 = Processo::subir_com(&contas, &dsn, 2, Some(CHAVE), FEATURES);

    let (aceito, mut stream1) = trocar_e_manter(&processo1.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    processo1.esperar_linha("result=canal papel=normal source=banco");
    let (cnf1, mob1) = selecionar_personagem(&mut stream1, 0);
    conferir_estado_no_fio(&cnf1, &mob1, &cenario.login);
    processo1.esperar_linha("result=em_cena");

    stream1
        .write_all(&frame_whisper("srv", "2"))
        .expect("comando /srv");
    let resposta = ler_resposta(&mut stream1);
    assert_eq!(resposta.opcode, DBCNFServerChange::OPCODE.wire());
    let change = DBCNFServerChange::decode_checked(&resposta.pacote).expect("ServerChange");
    let token = String::from_utf8(change.enc_bytes().to_vec()).expect("token utf8");
    let mut sonda = [0u8; 1];
    assert_eq!(stream1.read(&mut sonda).expect("fim da origem"), 0);
    processo1.esperar_aceite(&cenario.login);

    let (aceito2, mut stream2) =
        trocar_frame_e_manter(&processo2.login, frame_login_token(&cenario.login, &token));
    assert_eq!(aceito2.opcode, CNFAccountLogin::OPCODE.wire());
    processo2.esperar_linha("result=canal papel=verde source=banco");
    let (cnf2, mob2) = ler_entrada_em_cena(&mut stream2);
    conferir_estado_no_fio(&cnf2, &mob2, &cenario.login);
    processo2.esperar_linha("result=em_cena");
    assert!(runtime.block_on(token_consumido(&setup, &token)));
    drop(stream2);
    processo2.esperar_aceite(&cenario.login);

    let (replay, stream_replay) =
        trocar_frame_e_manter(&processo2.login, frame_login_token(&cenario.login, &token));
    assert_eq!(replay.opcode, 0x011c, "replay deve receber AlreadyPlaying");
    assert_eq!(replay.pacote.len(), HEADER_SIZE);
    assert!(replay.conexao_aberta, "recusa mantém a janela de erro");
    drop(stream_replay);
    processo2.esperar_linha("result=troca_recusada motivo=token de troca ja usado");
    assert_eq!(
        runtime
            .block_on(sessoes_da_conta(&setup, cenario.account_id))
            .len(),
        2,
        "replay não abre sessão nova"
    );
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        0
    );

    drop(processo2);
    let processo2_reiniciado = Processo::subir_com(&contas, &dsn, 2, Some(CHAVE), FEATURES);
    let (replay_reinicio, stream_reinicio) = trocar_frame_e_manter(
        &processo2_reiniciado.login,
        frame_login_token(&cenario.login, &token),
    );
    assert_eq!(
        replay_reinicio.opcode, 0x011c,
        "replay após reinício deve receber AlreadyPlaying"
    );
    assert_eq!(replay_reinicio.pacote.len(), HEADER_SIZE);
    assert!(replay_reinicio.conexao_aberta);
    drop(stream_reinicio);
    processo2_reiniciado.esperar_linha("result=troca_recusada motivo=token de troca ja usado");
    assert_eq!(
        runtime
            .block_on(sessoes_da_conta(&setup, cenario.account_id))
            .len(),
        2,
        "replay após reinício não abre sessão nova"
    );
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        0
    );
    assert!(runtime.block_on(token_consumido(&setup, &token)));

    drop(processo1);
    drop(processo2_reiniciado);
    runtime.block_on(limpar_token(&setup, &token));
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_falha_de_abertura_nao_consome_token_para_nova_tentativa() {
    let _guard = serializar_canal_dois();
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: atomicidade da troca não executada");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(semear_estado_personagem(&setup, cenario.character_id));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let dsn = url_wyd_game(&base);
    let processo1 = Processo::subir_com(&contas, &dsn, 1, Some(CHAVE), FEATURES);
    let processo2 = Processo::subir_com(&contas, &dsn, 2, Some(CHAVE), FEATURES);

    let (aceito, mut stream1) = trocar_e_manter(&processo1.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    processo1.esperar_linha("result=canal papel=normal source=banco");
    let (cnf1, mob1) = selecionar_personagem(&mut stream1, 0);
    conferir_estado_no_fio(&cnf1, &mob1, &cenario.login);
    processo1.esperar_linha("result=em_cena");
    stream1
        .write_all(&frame_whisper("srv", "2"))
        .expect("comando /srv");
    let resposta = ler_resposta(&mut stream1);
    assert_eq!(resposta.opcode, DBCNFServerChange::OPCODE.wire());
    let change = DBCNFServerChange::decode_checked(&resposta.pacote).expect("ServerChange");
    let token = String::from_utf8(change.enc_bytes().to_vec()).expect("token utf8");
    let mut sonda = [0u8; 1];
    assert_eq!(stream1.read(&mut sonda).expect("fim da origem"), 0);
    processo1.esperar_aceite(&cenario.login);

    let (normal, stream_normal) = trocar_e_manter(&processo2.login, &cenario.login, SENHA);
    assert_eq!(normal.opcode, CNFAccountLogin::OPCODE.wire());
    processo2.esperar_linha("result=canal papel=verde source=banco");
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        1
    );

    let (recusa, stream_recusa) =
        trocar_frame_e_manter(&processo2.login, frame_login_token(&cenario.login, &token));
    assert_eq!(
        recusa.opcode, 0x011c,
        "abertura com conta já viva deve ser recusada"
    );
    assert_eq!(recusa.pacote.len(), HEADER_SIZE);
    assert!(recusa.conexao_aberta);
    drop(stream_recusa);
    processo2.esperar_linha("result=troca_recusada motivo=InvariantViolation(AlreadyLive)");
    assert!(
        !runtime.block_on(token_consumido(&setup, &token)),
        "falha de abertura desfaz o consumo na mesma transação"
    );
    assert_eq!(
        runtime
            .block_on(sessoes_da_conta(&setup, cenario.account_id))
            .len(),
        2,
        "falha atômica não abre sessão nova"
    );
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        1
    );

    drop(stream_normal);
    processo2.esperar_aceite(&cenario.login);
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        0
    );

    let (aceito2, mut stream2) =
        trocar_frame_e_manter(&processo2.login, frame_login_token(&cenario.login, &token));
    assert_eq!(aceito2.opcode, CNFAccountLogin::OPCODE.wire());
    processo2.esperar_linha("result=canal papel=verde source=banco");
    let (cnf2, mob2) = ler_entrada_em_cena(&mut stream2);
    conferir_estado_no_fio(&cnf2, &mob2, &cenario.login);
    processo2.esperar_linha("result=em_cena");
    assert!(runtime.block_on(token_consumido(&setup, &token)));
    drop(stream2);
    processo2.esperar_aceite(&cenario.login);

    drop(processo1);
    drop(processo2);
    runtime.block_on(limpar_token(&setup, &token));
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_recusa_troca_para_canal_desabilitado_ou_incompativel() {
    let _guard = serializar_canal_dois();
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: recusa de troca não executada");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(semear_estado_personagem(&setup, cenario.character_id));
    let estado_inicial = runtime.block_on(estado_personagem_json(&setup, cenario.character_id));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let dsn = url_wyd_game(&base);
    let processo1 = Processo::subir_com(&contas, &dsn, 1, Some(CHAVE), FEATURES);
    let processo2 = Processo::subir_com(&contas, &dsn, 2, Some(CHAVE), FEATURES);

    let (aceito, mut stream1) = trocar_e_manter(&processo1.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    processo1.esperar_linha("result=canal papel=normal source=banco");
    let (cnf1, mob1) = selecionar_personagem(&mut stream1, 0);
    conferir_estado_no_fio(&cnf1, &mob1, &cenario.login);
    processo1.esperar_linha("result=em_cena");

    for (enabled, maintenance, max_players, esperado) in [
        (false, false, 1000, "desabilitado"),
        (true, true, 1000, "manutencao"),
        (true, false, 0, "lotado"),
    ] {
        runtime.block_on(definir_canal(&setup, 2, enabled, maintenance, max_players));
        stream1
            .write_all(&frame_whisper("srv", "2"))
            .expect("comando /srv");
        let resposta = ler_resposta(&mut stream1);
        assert_eq!(resposta.opcode, MessagePanel::OPCODE.wire());
        let texto = texto_painel(&resposta.pacote);
        assert!(texto.contains(esperado), "{texto}");
        let sessoes = runtime.block_on(sessoes_da_conta(&setup, cenario.account_id));
        assert_eq!(sessoes.len(), 1, "recusa não abre sessão");
        assert!(!sessoes[0].2, "origem continua viva após recusa");
        assert_eq!(
            runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
            1
        );
    }

    runtime.block_on(definir_canal(&setup, 2, true, false, 1000));
    stream1
        .write_all(&frame_whisper("srv", "2"))
        .expect("comando /srv");
    let resposta = ler_resposta(&mut stream1);
    assert_eq!(resposta.opcode, DBCNFServerChange::OPCODE.wire());
    let change = DBCNFServerChange::decode_checked(&resposta.pacote).expect("ServerChange");
    let token = String::from_utf8(change.enc_bytes().to_vec()).expect("token utf8");
    let mut sonda = [0u8; 1];
    assert_eq!(stream1.read(&mut sonda).expect("fim da origem"), 0);
    processo1.esperar_aceite(&cenario.login);

    runtime.block_on(definir_canal(&setup, 2, false, false, 1000));
    let (recusa, stream_recusa) =
        trocar_frame_e_manter(&processo2.login, frame_login_token(&cenario.login, &token));
    assert_eq!(recusa.opcode, 0x011c);
    assert_eq!(recusa.pacote.len(), HEADER_SIZE);
    assert!(recusa.conexao_aberta);
    drop(stream_recusa);
    processo2.esperar_linha("result=troca_recusada motivo=canal recusado: canal desabilitado");
    assert_eq!(
        runtime
            .block_on(sessoes_da_conta(&setup, cenario.account_id))
            .len(),
        1,
        "destino desabilitado não abre sessão"
    );
    assert!(
        !runtime.block_on(token_consumido(&setup, &token)),
        "token não é queimado quando o destino recusa a entrada"
    );

    runtime.block_on(definir_canal(&setup, 2, true, false, 1000));
    let (aceito2, mut stream2) =
        trocar_frame_e_manter(&processo2.login, frame_login_token(&cenario.login, &token));
    assert_eq!(aceito2.opcode, CNFAccountLogin::OPCODE.wire());
    processo2.esperar_linha("result=canal papel=verde source=banco");
    let (cnf2, mob2) = ler_entrada_em_cena(&mut stream2);
    conferir_estado_no_fio(&cnf2, &mob2, &cenario.login);
    processo2.esperar_linha("result=em_cena");
    assert_eq!(
        runtime.block_on(estado_personagem_json(&setup, cenario.character_id)),
        estado_inicial
    );
    assert_eq!(
        runtime
            .block_on(sessoes_da_conta(&setup, cenario.account_id))
            .len(),
        2
    );
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        1
    );

    drop(stream2);
    processo2.esperar_aceite(&cenario.login);
    drop(processo1);
    drop(processo2);
    runtime.block_on(limpar_token(&setup, &token));
    runtime.block_on(limpar(&setup, &cenario));
}
