//! Fechar a conexão antes de verificar o PIN não é aceite; depois do PIN aceito, é aceite.

use std::net::TcpListener;
use std::sync::Arc;

use wyd_protocol::wire::opcode::Opcode;

use super::testes::{abrir_login, contas_de_teste, ler_resposta};
use super::testes_pin::enviar_pin;
use super::{atender, Erro};
use crate::adaptador::saida::arquivo::contas::{self, Contas};
use crate::dominio::login::Desfecho;

fn contas_com_pin(pin: &str) -> Arc<Contas> {
    let senha = contas::hash_de_senha("teste1234").expect("hash senha");
    let pin_hash = contas::hash_de_pin(pin).expect("hash pin");
    Arc::new(Contas::de_texto(&format!("teste01:{senha}:{pin_hash}\n")).expect("fonte com PIN"))
}

#[test]
fn fechar_no_pin_sem_account_secure_nao_e_aceite() {
    let contas = contas_com_pin("4321");
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    let cliente = std::thread::spawn(move || {
        let (stream, _) = abrir_login(&bind);
        drop(stream);
    });
    let (servidor, _) = listener.accept().expect("aceita conexão");
    let desfecho = atender(servidor, contas.as_ref(), None);
    assert!(
        matches!(desfecho, Err(Erro::Io(_))),
        "fechar antes do PIN deve encerrar com Io, não aceitar: {desfecho:?}"
    );
    cliente.join().expect("thread do cliente");
}

#[test]
fn fechar_em_conta_sem_pin_depois_do_cnf_e_aceite() {
    let contas = contas_de_teste();
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    let cliente = std::thread::spawn(move || {
        let (stream, _) = abrir_login(&bind);
        drop(stream);
    });
    let (servidor, _) = listener.accept().expect("aceita conexão");
    let desfecho = atender(servidor, contas.as_ref(), None);
    assert!(
        matches!(desfecho, Ok(Desfecho::Aceita { .. })),
        "conta sem PIN pode encerrar depois do CNF: {desfecho:?}"
    );
    cliente.join().expect("thread do cliente");
}

#[test]
fn fechar_depois_do_pin_aceito_e_aceite() {
    let contas = contas_com_pin("4321");
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    let cliente = std::thread::spawn(move || {
        let (mut stream, _) = abrir_login(&bind);
        enviar_pin(&mut stream, b"4321\0\0", 0);
        assert_eq!(ler_resposta(&mut stream).0, Opcode::AccountSecure.wire());
        drop(stream);
    });
    let (servidor, _) = listener.accept().expect("aceita conexão");
    let desfecho = atender(servidor, contas.as_ref(), None);
    assert!(
        matches!(desfecho, Ok(Desfecho::Aceita { .. })),
        "fechar depois do PIN aceito deve aceitar: {desfecho:?}"
    );
    cliente.join().expect("thread do cliente");
}
