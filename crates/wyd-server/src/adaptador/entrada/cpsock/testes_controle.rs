//! Fluxo de fio do controle: kick encerra só o alvo e broadcast entrega painel.

mod repo;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use wyd_core::modelo::sessao::ReleaseReason;
use wyd_protocol::payload::{MessagePanel, WirePayload};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;

use self::repo::{repo_com_aviso, Liberacao, RepoControle};
use super::testes::{frame_character_login, frame_login, ler_resposta, subir_com_controle};
use crate::adaptador::entrada::http::controle::{Controle, MAX_CORPO};
use crate::adaptador::entrada::http::saude::Resposta;
use crate::adaptador::saida::arquivo::contas;
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::porta::controle::FilaControle;
use crate::porta::repositorio_sessao::RepositorioSessao;

fn contas_tres() -> Arc<contas::Contas> {
    let hash = contas::hash_de_senha("teste1234").expect("hash");
    let texto = ["teste01", "teste02", "teste03"]
        .iter()
        .map(|login| format!("{login}:{hash}"))
        .collect::<Vec<_>>()
        .join("\n");
    Arc::new(contas::Contas::de_texto(&format!("{texto}\n")).expect("fonte"))
}

fn servidor() -> (
    String,
    Arc<RepoControle>,
    Arc<Controle>,
    std::sync::mpsc::Receiver<Liberacao>,
) {
    let (repo, rx) = repo_com_aviso();
    let sessoes = SessoesDoCanal::nova(
        Arc::clone(&repo) as Arc<dyn RepositorioSessao>,
        Canal::novo(1, 1).expect("canal"),
    );
    let controle = Arc::new(Controle::novo("segredo", MAX_CORPO));
    let fila: Arc<dyn FilaControle> = Arc::clone(&controle) as Arc<dyn FilaControle>;
    let bind = subir_com_controle(contas_tres(), Some(Arc::new(sessoes)), Some(fila));
    (bind, repo, controle, rx)
}

fn abrir(bind: &str, conta: &str) -> TcpStream {
    let mut stream = TcpStream::connect(bind).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream
        .write_all(&frame_login(conta, "teste1234"))
        .expect("login");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    assert_eq!(pacote.len(), HEADER_SIZE + super::resposta::CORPO_CNF);
    stream
}

fn selecionar(stream: &mut TcpStream) {
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    assert_eq!(ler_resposta(stream).0, Opcode::CNFCharacterLogin.wire());
    assert_eq!(ler_resposta(stream).0, Opcode::CreateMob.wire());
}

fn post(controle: &Controle, corpo: &str) -> Resposta {
    let bruto = format!(
        "POST /internal/v1/control HTTP/1.1\r\nAuthorization: Bearer segredo\r\nX-Trace-Id: t1\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    );
    controle.atender(&bruto)
}

fn enfileirar(controle: &Controle, corpo: &str) {
    let resposta = post(controle, corpo);
    assert_eq!(resposta.status, 200, "{}", resposta.corpo);
    assert_eq!(resposta.corpo, "{\"delivered_to\":1}");
}

fn ler_painel(stream: &mut TcpStream) -> Vec<u8> {
    let (opcode, pacote) = ler_resposta(stream);
    assert_eq!(opcode, Opcode::MessagePanel.wire());
    let painel = MessagePanel::decode_checked(&pacote).expect("MessagePanel");
    wyd_protocol::nul_trimmed(&painel.text).to_vec()
}

#[test]
fn broadcast_all_entrega_painel_cp1252_a_todas_as_sessoes() {
    let (bind, repo, controle, _rx) = servidor();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);

    enfileirar(
        &controle,
        "{\"action\":\"broadcast\",\"message\":\"Olá, Caçadora\",\"scope\":{\"all\":true}}",
    );
    assert_eq!(ler_painel(&mut a), b"Ol\xe1, Ca\xe7adora");
    assert_eq!(ler_painel(&mut b), b"Ol\xe1, Ca\xe7adora");

    enfileirar(
        &controle,
        "{\"action\":\"broadcast\",\"message\":\"segundo\",\"scope\":{\"all\":true}}",
    );
    assert_eq!(ler_painel(&mut a), b"segundo");
    assert_eq!(ler_painel(&mut b), b"segundo");
    assert!(repo
        .sessoes()
        .iter()
        .all(|sessao| sessao.released_at_ms.is_none() && sessao.released_reason.is_none()));
    assert_eq!(controle.pendentes(), 0);
}

#[test]
fn broadcast_de_outro_canal_nao_entrega_e_o_do_canal_entrega() {
    let (bind, _repo, controle, _rx) = servidor();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);

    enfileirar(
        &controle,
        "{\"action\":\"broadcast\",\"message\":\"canal 2\",\"scope\":{\"group_id\":1,\"channel\":2}}",
    );
    enfileirar(
        &controle,
        "{\"action\":\"broadcast\",\"message\":\"canal 1\",\"scope\":{\"group_id\":1,\"channel\":1}}",
    );
    assert_eq!(ler_painel(&mut a), b"canal 1");
    assert_eq!(ler_painel(&mut b), b"canal 1");
}

#[test]
fn broadcast_trunca_em_128_bytes_cp1252_e_invalido_nao_derruba_sessao() {
    let (bind, _repo, controle, _rx) = servidor();
    let mut stream = abrir(&bind, "teste01");
    selecionar(&mut stream);

    let longo = "ç".repeat(200);
    enfileirar(
        &controle,
        &format!("{{\"action\":\"broadcast\",\"message\":\"{longo}\",\"scope\":{{\"all\":true}}}}"),
    );
    let bytes = ler_painel(&mut stream);
    assert_eq!(bytes.len(), 128);
    assert!(bytes.iter().all(|byte| *byte == 0xe7));

    enfileirar(
        &controle,
        "{\"action\":\"broadcast\",\"message\":\"名前\",\"scope\":{\"all\":true}}",
    );
    enfileirar(&controle, "{\"action\":\"kick\",\"session_id\":999}");
    enfileirar(
        &controle,
        "{\"action\":\"broadcast\",\"message\":\"vivo\",\"scope\":{\"all\":true}}",
    );
    assert_eq!(ler_painel(&mut stream), b"vivo");
}

#[test]
fn kick_encerra_so_a_sessao_alvo_e_libera_como_admin() {
    let (bind, repo, controle, rx) = servidor();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    let mut c = abrir(&bind, "teste03");
    selecionar(&mut a);
    selecionar(&mut b);
    selecionar(&mut c);

    let ids: Vec<u64> = repo
        .sessoes()
        .iter()
        .map(|sessao| sessao.session_id.get())
        .collect();
    assert_eq!(ids, vec![11, 12, 13]);
    enfileirar(&controle, "{\"action\":\"kick\",\"session_id\":11}");

    let mut sonda = [0u8; 1];
    assert_eq!(a.read(&mut sonda).expect("fim do socket alvo"), 0);
    let evento = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("release do alvo");
    assert_eq!(evento.sessao, 11);
    assert_eq!(evento.motivo, ReleaseReason::Admin);

    let sessoes = repo.sessoes();
    assert_eq!(sessoes[0].released_reason, Some(ReleaseReason::Admin));
    assert!(sessoes[1].released_at_ms.is_none());
    assert!(sessoes[2].released_at_ms.is_none());

    enfileirar(
        &controle,
        "{\"action\":\"broadcast\",\"message\":\"depois\",\"scope\":{\"all\":true}}",
    );
    assert_eq!(ler_painel(&mut b), b"depois");
    assert_eq!(ler_painel(&mut c), b"depois");
}
