#![cfg(feature = "pg")]

//! Comandos de GM pelo sussurro ao alvo `gm` em processo real + PostgreSQL 17.
//!
//! Cobre o gate da feature flag (`gm-commands`), o papel de staff em `game.account.role`,
//! o teleporte para a arena de Armia em `(2135, 2147)` e o ajuste persistido por `+set`/`+item`.
//! As respostas são lidas do fio CPSock e o efeito é conferido direto nas tabelas do jogo.

use std::io::Write;
use std::net::TcpStream;

use wyd_protocol::payload::{
    Action, CNFAccountLogin, MessagePanel, SendItem, UpdateEtc, WirePayload,
};

use super::login_comum::{
    abrir_pool, frame_whisper, ler_resposta, runtime, selecionar_personagem, trocar_e_manter,
    url_setup, url_wyd_game, Resposta, SENHA,
};
use super::sessao_pg::{limpar, posicao_personagem, semear, Cenario};
use super::sessao_processo_pg::{
    estado_personagem_json, preparar_contas, semear_estado_personagem, Processo,
};

const FEATURES_GM: &str = "login,game,metrics,-control,-delivery,gm-commands";
const FEATURES_SEM_GM: &str = "login,game,metrics,-control,-delivery";

fn texto_painel(pacote: &[u8]) -> String {
    let painel = MessagePanel::decode_checked(pacote).expect("MessagePanel");
    String::from_utf8_lossy(wyd_protocol::nul_trimmed(&painel.text)).into_owned()
}

fn entrar_em_cena(processo: &Processo, login: &str) -> TcpStream {
    let (aceito, mut stream) = trocar_e_manter(&processo.login, login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    let _ = selecionar_personagem(&mut stream, 0);
    processo.esperar_linha("result=em_cena");
    stream
}

fn enviar_whisper(stream: &mut TcpStream, texto: &str) {
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(10)))
        .expect("timeout de leitura");
    stream
        .write_all(&frame_whisper("gm", texto))
        .expect("sussurro gm");
}

/// Lê quadros até o `MessagePanel` da resposta, preservando os quadros anteriores.
fn ler_ate_painel(stream: &mut TcpStream) -> (String, Vec<Resposta>) {
    let mut anteriores = Vec::new();
    for _ in 0..200 {
        let resposta = ler_resposta(stream);
        if resposta.opcode == MessagePanel::OPCODE.wire() {
            let texto = texto_painel(&resposta.pacote);
            return (texto, anteriores);
        }
        anteriores.push(resposta);
    }
    panic!("painel de resposta não chegou em 200 quadros");
}

fn definir_papel(
    runtime: &tokio::runtime::Runtime,
    setup: &sqlx::PgPool,
    cenario: &Cenario,
    papel: &str,
) {
    runtime.block_on(async {
        sqlx::query("UPDATE game.account SET role = $2 WHERE id = $1")
            .bind(cenario.account_id)
            .bind(papel)
            .execute(setup)
            .await
            .expect("papel da conta de teste");
    });
}

fn encerrar(
    runtime: &tokio::runtime::Runtime,
    setup: &sqlx::PgPool,
    cenario: &Cenario,
    processo: Processo,
    stream: TcpStream,
) {
    drop(stream);
    processo.esperar_aceite(&cenario.login);
    drop(processo);
    runtime.block_on(limpar(setup, cenario));
}

#[test]
fn processo_real_recusa_comando_gm_com_flag_desligada_e_nao_altera_o_banco() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: gm flag desligada não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(semear_estado_personagem(&setup, cenario.character_id));
    definir_papel(&runtime, &setup, &cenario, "admin");
    let antes = runtime.block_on(estado_personagem_json(&setup, cenario.character_id));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir_com(&contas, &url_wyd_game(&base), 1, None, FEATURES_SEM_GM);
    let mut stream = entrar_em_cena(&processo, &cenario.login);

    enviar_whisper(&mut stream, "+heal");
    let (texto, anteriores) = ler_ate_painel(&mut stream);
    assert!(
        anteriores.is_empty(),
        "flag desligada não deve emitir quadros de estado"
    );
    assert_eq!(texto, "GM: comando indisponivel");
    let recusa = processo.esperar_linha("result=gm_recusado");
    assert!(recusa.contains("motivo=flag_desligada"), "{recusa}");
    assert_eq!(
        runtime.block_on(estado_personagem_json(&setup, cenario.character_id)),
        antes,
        "flag desligada não pode persistir ajuste"
    );

    encerrar(&runtime, &setup, &cenario, processo, stream);
}

#[test]
fn processo_real_recusa_comando_gm_para_conta_sem_papel_de_staff() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: gm sem staff não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(semear_estado_personagem(&setup, cenario.character_id));
    let antes = runtime.block_on(estado_personagem_json(&setup, cenario.character_id));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir_com(&contas, &url_wyd_game(&base), 1, None, FEATURES_GM);
    let mut stream = entrar_em_cena(&processo, &cenario.login);

    enviar_whisper(&mut stream, "+set magic 4321");
    let (texto, anteriores) = ler_ate_painel(&mut stream);
    assert!(
        anteriores.is_empty(),
        "conta sem papel não deve emitir quadros de ajuste"
    );
    assert_eq!(texto, "GM: sem permissao");
    let recusa = processo.esperar_linha("result=gm_recusado");
    assert!(recusa.contains("motivo=sem_permissao"), "{recusa}");
    assert_eq!(
        runtime.block_on(estado_personagem_json(&setup, cenario.character_id)),
        antes,
        "conta sem papel não pode persistir ajuste"
    );

    encerrar(&runtime, &setup, &cenario, processo, stream);
}

#[test]
fn processo_real_teleporta_staff_para_a_arena_de_armia() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: gm teleport não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(semear_estado_personagem(&setup, cenario.character_id));
    definir_papel(&runtime, &setup, &cenario, "moderator");
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir_com(&contas, &url_wyd_game(&base), 1, None, FEATURES_GM);
    let mut stream = entrar_em_cena(&processo, &cenario.login);

    enviar_whisper(&mut stream, "+teleport 2135 2147");
    let (texto, anteriores) = ler_ate_painel(&mut stream);
    assert_eq!(texto, "GM: teleportado");
    let action = anteriores
        .iter()
        .find(|resposta| resposta.opcode == Action::OPCODE.wire())
        .expect("Action do teleporte");
    let action = Action::decode_checked(&action.pacote).expect("Action");
    assert_eq!((action.pos_x, action.pos_y), (321, 654), "origem");
    assert_eq!(
        (action.target_x, action.target_y),
        (2135, 2147),
        "arena de Armia"
    );
    let linha = processo.esperar_linha("comando=teleport resultado=ok");
    assert!(linha.contains("x=2135 y=2147"), "{linha}");

    drop(stream);
    processo.esperar_aceite(&cenario.login);
    let posicao = posicao_personagem(&runtime, &setup, cenario.character_id);
    assert_eq!(
        (posicao.0, posicao.1),
        (Some(2135), Some(2147)),
        "release grava a posição da arena no banco"
    );
    drop(processo);
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_persiste_ajuste_de_set_e_item_com_respostas_no_fio() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: gm set/item não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(semear_estado_personagem(&setup, cenario.character_id));
    definir_papel(&runtime, &setup, &cenario, "admin");
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir_com(&contas, &url_wyd_game(&base), 1, None, FEATURES_GM);
    let mut stream = entrar_em_cena(&processo, &cenario.login);

    enviar_whisper(&mut stream, "+set magic 4321");
    let (texto, anteriores) = ler_ate_painel(&mut stream);
    assert_eq!(texto, "GM: ok");
    let etc = anteriores
        .iter()
        .find(|resposta| resposta.opcode == UpdateEtc::OPCODE.wire())
        .expect("UpdateEtc do +set");
    let etc = UpdateEtc::decode_checked(&etc.pacote).expect("UpdateEtc");
    assert_eq!(etc.magic, 4321);
    processo.esperar_linha("comando=set resultado=ok");
    let (magic,): (i32,) = runtime.block_on(async {
        sqlx::query_as("SELECT magic FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("magic persistido")
    });
    assert_eq!(magic, 4321, "+set persiste em game.character");

    enviar_whisper(&mut stream, "+item 3003 2");
    let (texto, anteriores) = ler_ate_painel(&mut stream);
    assert_eq!(texto, "GM: ok");
    assert!(
        anteriores
            .iter()
            .any(|resposta| resposta.opcode == UpdateEtc::OPCODE.wire()),
        "+item envia UpdateEtc"
    );
    // O handler confirma o ajuste e em seguida envia o `SendItem` do slot alterado.
    let mut send = None;
    for _ in 0..20 {
        let resposta = ler_resposta(&mut stream);
        if resposta.opcode == SendItem::OPCODE.wire() {
            send = Some(resposta);
            break;
        }
    }
    let send = send.expect("SendItem do +item");
    let send = SendItem::decode_checked(&send.pacote).expect("SendItem");
    assert_eq!(send.inv_type, 1, "mochila");
    assert_eq!(send.slot, 1, "segunda vaga da mochila");
    assert_eq!(
        i16::from_le_bytes([send.item[0], send.item[1]]),
        3003,
        "índice do item enviado"
    );
    processo.esperar_linha("comando=item resultado=ok");
    let (item, qty): (i32, i32) = runtime.block_on(async {
        sqlx::query_as(
            "SELECT item_index, qty FROM game.character_item
              WHERE character_id = $1 AND slot = 17",
        )
        .bind(cenario.character_id)
        .fetch_one(&setup)
        .await
        .expect("item persistido na vaga 17")
    });
    assert_eq!(
        (item, qty),
        (3003, 2),
        "+item persiste em game.character_item"
    );

    encerrar(&runtime, &setup, &cenario, processo, stream);
}
