#![cfg(feature = "pg")]

//! Comandos extras de GM e persistência imediata de `/gm save` em processo real + PostgreSQL.
//!
//! Dois clientes no mesmo canal: o GM staff e um alvo comum. Cobre `set` em outro alvo,
//! `mute` on/off, `snoop` on/off, `allsummon`, `create`, `kick` e a gravação real feita por
//! `/gm save` antes do release.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{
    CNFAccountLogin, CreateMob, MessageChat, MessagePanel, UpdateEtc, WirePayload,
};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;
use wyd_server::adaptador::saida::postgres::npc::NpcsPostgres;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::aplicacao::conteudo_npc::carregar_mapa_com_loja;
use wyd_server::dominio::npc::MAPA_ARMIA;

use super::login_comum::{
    abrir_pool, frame_whisper, ler_resposta, runtime, selecionar_personagem, trocar_e_manter,
    url_setup, url_wyd_game, Resposta, SENHA,
};
use super::sessao_pg::{limpar, semear};
use super::sessao_processo_pg::{semear_estado_personagem, Processo};

const FEATURES_GM: &str = "login,game,metrics,-control,-delivery,gm-commands";

fn texto_painel(pacote: &[u8]) -> String {
    let painel = MessagePanel::decode_checked(pacote).expect("MessagePanel");
    String::from_utf8_lossy(wyd_protocol::nul_trimmed(&painel.text)).into_owned()
}

struct Limpeza(PathBuf);

impl Drop for Limpeza {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn contas_com_dois(login_a: &str, login_b: &str) -> (Limpeza, PathBuf) {
    let dir = std::env::temp_dir().join(format!("wyd-gm-extras-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp");
    let contas = dir.join("contas.dev");
    let hash = wyd_server::adaptador::saida::arquivo::hash_de_senha(SENHA).expect("hash");
    std::fs::write(&contas, format!("{login_a}:{hash}\n{login_b}:{hash}\n")).expect("contas");
    (Limpeza(dir), contas)
}

fn entrar(processo: &Processo, login: &str) -> TcpStream {
    let (aceito, mut stream) = trocar_e_manter(&processo.login, login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    let _ = selecionar_personagem(&mut stream, 0);
    processo.esperar_linha("result=em_cena");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    stream
}

fn enviar(stream: &mut TcpStream, texto: &str) {
    stream
        .write_all(&frame_whisper("gm", texto))
        .expect("sussurro gm");
}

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

fn enviar_chat(stream: &mut TcpStream, texto: &str) {
    let mut chat = MessageChat { text: [0u8; 128] };
    let n = texto.len().min(128);
    chat.text[..n].copy_from_slice(&texto.as_bytes()[..n]);
    let mut frame = vec![0u8; MessageChat::WIRE_LEN];
    Header {
        size: MessageChat::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::MessageChat.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho chat");
    chat.encode_into(&mut frame).expect("chat");
    encode_in_place(&mut frame, 0).expect("ofuscação chat");
    stream.write_all(&frame).expect("envia chat");
}

fn chats_ate(stream: &mut TcpStream, marcador: &str) -> Vec<String> {
    let mut vistos = Vec::new();
    for _ in 0..200 {
        let resposta = ler_resposta(stream);
        if resposta.opcode != MessageChat::OPCODE.wire() {
            continue;
        }
        let chat = MessageChat::decode_checked(&resposta.pacote).expect("MessageChat");
        let texto = String::from_utf8_lossy(chat.text_bytes()).into_owned();
        if texto == marcador {
            return vistos;
        }
        vistos.push(texto);
    }
    panic!("marcador de chat não chegou em 200 quadros");
}

#[test]
fn extras_gm_e_save_persistem_no_fio_e_no_banco() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: gm extras não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let gm_cenario = runtime.block_on(semear(&setup));
    let alvo_cenario = runtime.block_on(semear(&setup));
    runtime.block_on(semear_estado_personagem(&setup, gm_cenario.character_id));
    runtime.block_on(semear_estado_personagem(&setup, alvo_cenario.character_id));
    runtime.block_on(async {
        sqlx::query("UPDATE game.account SET role = 'admin' WHERE id = $1")
            .bind(gm_cenario.account_id)
            .execute(&setup)
            .await
            .expect("papel admin do GM");
    });
    let (_pasta, contas) = contas_com_dois(&gm_cenario.login, &alvo_cenario.login);
    let processo = Processo::subir_com(&contas, &url_wyd_game(&base), 1, None, FEATURES_GM);
    let mut gm = entrar(&processo, &gm_cenario.login);
    let mut alvo = entrar(&processo, &alvo_cenario.login);

    // set em outro alvo: persistência e UpdateEtc no fio do alvo.
    enviar(&mut gm, &format!("set {} magic 1234", alvo_cenario.login));
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: ok");
    let etc = loop {
        let resposta = ler_resposta(&mut alvo);
        if resposta.opcode == UpdateEtc::OPCODE.wire() {
            break UpdateEtc::decode_checked(&resposta.pacote).expect("UpdateEtc");
        }
    };
    assert_eq!(etc.magic, 1234);
    let magic: i32 = runtime.block_on(async {
        sqlx::query_scalar("SELECT magic FROM game.character WHERE id = $1")
            .bind(alvo_cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("magic do alvo")
    });
    assert_eq!(magic, 1234);

    // move + save grava a posição do GM antes do release.
    enviar(&mut gm, "move 333,444");
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: teleportado");
    enviar(&mut gm, "save");
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: estado persistido");

    // mute: alvo silenciado não transmite chat global; liberar volta a transmitir.
    enviar(&mut gm, &format!("mute {}", alvo_cenario.login));
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: alvo silenciado");
    enviar_chat(&mut alvo, "/g antes-do-mute");
    let (recusa, _) = ler_ate_painel(&mut alvo);
    assert_eq!(recusa, "Voce esta silenciado");
    enviar_chat(&mut gm, "/g marcador-mute");
    let vistos = chats_ate(&mut gm, "marcador-mute");
    assert!(
        !vistos.iter().any(|visto| visto == "antes-do-mute"),
        "mute deve barrar o chat global do alvo: {vistos:?}"
    );
    enviar(&mut gm, &format!("mute {} off", alvo_cenario.login));
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: alvo liberado");
    enviar_chat(&mut alvo, "/g depois-do-mute");
    enviar_chat(&mut alvo, "/g marcador-liberado");
    let vistos = chats_ate(&mut gm, "marcador-liberado");
    assert!(
        vistos.iter().any(|visto| visto == "depois-do-mute"),
        "chat global liberado deve chegar ao GM: {vistos:?}"
    );

    // snoop: chat local do alvo fora de alcance só chega ao GM com snoop ligado.
    enviar(&mut gm, &format!("snoop {}", alvo_cenario.login));
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: snoop ligado");
    enviar_chat(&mut alvo, "snoop-local");
    enviar_chat(&mut alvo, "/g marcador-snoop");
    let vistos = chats_ate(&mut gm, "marcador-snoop");
    assert!(
        vistos.iter().any(|visto| visto == "snoop-local"),
        "snoop deve entregar o chat local do alvo ao GM: {vistos:?}"
    );
    enviar(&mut gm, &format!("snoop {}", alvo_cenario.login));
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: snoop desligado");
    enviar_chat(&mut alvo, "sem-snoop");
    enviar_chat(&mut alvo, "/g marcador-sem-snoop");
    let vistos = chats_ate(&mut gm, "marcador-sem-snoop");
    assert!(
        !vistos.iter().any(|visto| visto == "sem-snoop"),
        "snoop desligado não entrega o chat local do alvo: {vistos:?}"
    );
    let (pos_x, pos_y): (Option<i16>, Option<i16>) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y FROM game.character WHERE id = $1")
            .bind(gm_cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição do GM")
    });
    assert_eq!(
        (pos_x, pos_y),
        (Some(333), Some(444)),
        "save persiste posição"
    );

    // allsummon traz o alvo para a posição do GM; save grava a nova posição do alvo.
    enviar(&mut gm, "allsummon");
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: jogadores trazidos");
    processo.esperar_linha("comando=allsummon resultado=ok destinos=1");
    enviar(&mut gm, "save");
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: estado persistido");
    let (pos_x, pos_y): (Option<i16>, Option<i16>) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y FROM game.character WHERE id = $1")
            .bind(alvo_cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição do alvo")
    });
    assert_eq!(
        (pos_x, pos_y),
        (Some(333), Some(444)),
        "allsummon + save move o alvo"
    );

    // create cria mob combatente na posição do GM e envia CreateMob.
    let sessao = Arc::new(SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão wyd_game"));
    let fonte = NpcsPostgres::nova(sessao);
    let (npcs, _) = carregar_mapa_com_loja(MAPA_ARMIA, &fonte).expect("NPCs do mapa");
    let template = npcs
        .iter()
        .find(|npc| npc.eh_mob_combatente())
        .expect("mob combatente no mapa 0");
    enviar(&mut gm, &format!("create {}", template.mob_id));
    let (texto, anteriores) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: mob criado");
    let criado = anteriores
        .iter()
        .filter(|resposta| resposta.opcode == CreateMob::OPCODE.wire())
        .filter_map(|resposta| CreateMob::decode_checked(&resposta.pacote).ok())
        .find(|mob| mob.mob_id >= 1000 && mob.mob_id != template.mob_id)
        .expect("CreateMob do create");
    assert!(criado.mob_id >= 1000 && criado.mob_id != template.mob_id);

    // kick expulsa o alvo e fecha a conexão dele.
    enviar(&mut gm, &format!("kick {}", alvo_cenario.login));
    let (texto, _) = ler_ate_painel(&mut gm);
    assert_eq!(texto, "GM: alvo expulso");
    let mut buf = [0u8; 64];
    let fechou = loop {
        match alvo.read(&mut buf) {
            Ok(0) => break true,
            Ok(_) => continue,
            Err(_) => break false,
        }
    };
    assert!(fechou, "conexão do alvo deve fechar após kick");

    drop(gm);
    drop(processo);
    runtime.block_on(async {
        limpar(&setup, &alvo_cenario).await;
        limpar(&setup, &gm_cenario).await;
    });
}
