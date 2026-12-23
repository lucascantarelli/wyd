mod canais;
mod erros;
mod repo;
mod suporte;

use std::io::Write;
use std::net::TcpStream;
use std::time::Duration;

use wyd_protocol::payload::RemoveMob;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::opcode::Opcode;

use self::suporte::{
    abrir, frame_chat, frame_header_only, ler_chat, ler_create_mob, ler_remove_mob, selecionar,
    servidor_com_conversa, texto_do_painel,
};
use super::testes::{frame_character_login, frame_login, ler_resposta};
use super::testes_selecao::personagem;

#[test]
fn chat_social_entrega_ao_remetente_e_a_outra_sessao_em_cena() {
    let (bind, repo) = servidor_com_conversa();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, b"Guerreiro");
    ler_create_mob(&mut b, 11, b"Ca\xe7adora");

    let mensagem = b"Ol\xe1, Ca\xe7adora";
    a.write_all(&frame_chat(mensagem)).expect("chat");
    assert_eq!(ler_chat(&mut a), mensagem);
    assert_eq!(ler_chat(&mut b), mensagem);

    let sessoes = repo.sessoes();
    assert_eq!(sessoes.len(), 2);
    assert!(sessoes
        .iter()
        .all(|sessao| sessao.character_id.is_some() && sessao.released_at_ms.is_none()));
    drop(a);
    drop(b);
}

#[test]
fn chat_antes_da_selecao_recebe_painel_e_nao_entrega() {
    let (bind, _repo) = servidor_com_conversa();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut b);

    a.write_all(&frame_chat(b"antes")).expect("chat");
    let (opcode, pacote) = ler_resposta(&mut a);
    assert_eq!(opcode, Opcode::MessagePanel.wire());
    let painel = texto_do_painel(&pacote);
    assert!(painel.contains("personagem"), "{painel}");

    selecionar(&mut a);
    ler_create_mob(&mut a, 12, b"Guerreiro");
    ler_create_mob(&mut b, 11, b"Ca\xe7adora");
    a.write_all(&frame_chat(b"depois")).expect("chat");
    assert_eq!(ler_chat(&mut a), b"depois");
    assert_eq!(
        ler_chat(&mut b),
        b"depois",
        "a recusa antes da seleção não pode ter sido entregue"
    );
    drop(a);
    drop(b);
}

#[test]
fn chat_vazio_comando_e_corpo_invalido_sao_ignorados_sem_derrubar_sessao() {
    let (bind, _repo) = servidor_com_conversa();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, b"Guerreiro");
    ler_create_mob(&mut b, 11, b"Ca\xe7adora");

    a.write_all(&frame_chat(b"   ")).expect("vazio");
    a.write_all(&frame_chat(b"/cp")).expect("comando");
    a.write_all(&frame_header_only(Opcode::MessageChat))
        .expect("corpo inválido");
    a.write_all(&frame_chat(b"ok")).expect("chat");
    assert_eq!(ler_chat(&mut a), b"ok");
    assert_eq!(
        ler_chat(&mut b),
        b"ok",
        "vazio, comando e corpo inválido não podem entregar"
    );

    a.write_all(&frame_chat(b"segundo")).expect("segundo");
    assert_eq!(ler_chat(&mut a), b"segundo");
    assert_eq!(ler_chat(&mut b), b"segundo");
    drop(a);
    drop(b);
}

#[test]
fn logout_remove_mob_do_observador_em_cena() {
    let (bind, _repo) = servidor_com_conversa();
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, b"Guerreiro");
    ler_create_mob(&mut b, 11, b"Ca\xe7adora");

    a.write_all(&frame_chat(b"antes")).expect("chat antes");
    assert_eq!(ler_chat(&mut a), b"antes");
    assert_eq!(ler_chat(&mut b), b"antes");

    drop(b);
    ler_remove_mob(&mut a, 12, RemoveMob::LOGOUT);
    a.write_all(&frame_chat(b"depois")).expect("chat depois");
    assert_eq!(
        ler_chat(&mut a),
        b"depois",
        "o remetente continua recebendo o próprio chat"
    );
    drop(a);
}

#[test]
fn chat_sem_conversa_injetada_nao_responde_e_sessao_continua() {
    let (bind, _repo, _liberacao) =
        super::testes_selecao::servidor_com(vec![personagem(3, "Caçadora", 33)], None, false);
    let mut stream = TcpStream::connect(&bind).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream
        .write_all(&frame_login("teste01", "teste1234"))
        .expect("login");
    assert_eq!(ler_resposta(&mut stream).0, Opcode::CNFAccountLogin.wire());
    selecionar(&mut stream);
    stream.write_all(&frame_chat(b"sem central")).expect("chat");
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("segundo CharacterLogin");
    assert_eq!(
        ler_resposta(&mut stream).0,
        Opcode::CNFCharacterLogin.wire(),
        "chat sem central não emite resposta"
    );
}
