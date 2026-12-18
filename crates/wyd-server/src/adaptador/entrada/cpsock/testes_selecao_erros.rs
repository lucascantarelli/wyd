use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use wyd_protocol::payload::{CNFCharacterLogin, CharacterLogin, CreateMob, WirePayload};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;

use super::testes::{
    abrir_login, contas_de_teste, frame_character_login, frame_character_login_com_tamanho,
    frame_login, ler_resposta, subir_com,
};
use super::testes_selecao::{personagem, servidor_com};

#[test]
fn character_login_invalido_ou_slot_fora_da_faixa_recebe_fail_e_sessao_continua() {
    let (bind, repo, _) = servidor_com(
        vec![personagem(0, "Aprendiz", 31), personagem(3, "Caçadora", 33)],
        None,
        false,
    );
    let (mut stream, _) = abrir_login(&bind);
    let casos = [
        (
            "corpo inválido",
            frame_character_login_com_tamanho(HEADER_SIZE, 0, 0),
        ),
        ("slot negativo", frame_character_login(-1, 0)),
        ("slot fora da faixa", frame_character_login(4, 0)),
        ("slot vazio", frame_character_login(2, 0)),
    ];
    for (rotulo, frame) in casos {
        stream
            .write_all(&frame)
            .unwrap_or_else(|erro| panic!("{rotulo}: {erro}"));
        let (opcode, pacote) = ler_resposta(&mut stream);
        assert_eq!(opcode, Opcode::CharacterLoginFail.wire(), "{rotulo}");
        assert_eq!(pacote.len(), HEADER_SIZE, "{rotulo}");
    }
    assert!(
        repo.selecionados().is_empty(),
        "recusas não podem persistir seleção"
    );

    let curto = frame_character_login_com_tamanho(CharacterLogin::WIRE_LEN, 3, 1);
    stream
        .write_all(&curto)
        .expect("CharacterLogin curto de 20 B");
    let (opcode_cnf, pacote_cnf) = ler_resposta(&mut stream);
    assert_eq!(opcode_cnf, Opcode::CNFCharacterLogin.wire());
    assert_eq!(pacote_cnf.len(), CNFCharacterLogin::WIRE_LEN);
    let (opcode_mob, pacote_mob) = ler_resposta(&mut stream);
    assert_eq!(opcode_mob, Opcode::CreateMob.wire());
    assert_eq!(pacote_mob.len(), CreateMob::WIRE_LEN);
    assert_eq!(repo.selecionados(), vec![(11, 33)]);
}

#[test]
fn character_login_valido_sem_sessao_persistida_recebe_fail() {
    let bind = subir_com(contas_de_teste(), None);
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(0, 0))
        .expect("CharacterLogin");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CharacterLoginFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);
}

#[test]
fn falha_ao_persistir_selecao_recebe_fail_sem_entrar_em_cena() {
    let (bind, repo, _) = servidor_com(vec![personagem(3, "Caçadora", 33)], None, true);
    let (mut stream, _) = abrir_login(&bind);
    stream
        .write_all(&frame_character_login(3, 1))
        .expect("CharacterLogin");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CharacterLoginFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);
    assert!(repo.selecionados().is_empty());
}

#[test]
fn nome_fora_do_cp1252_fecha_login_sem_cnf_e_libera_sessao() {
    let (bind, _repo, liberacao) = servidor_com(vec![personagem(3, "名前", 33)], None, false);
    let mut stream = TcpStream::connect(&bind).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream
        .write_all(&frame_login("teste01", "teste1234"))
        .expect("login");
    let mut sonda = [0u8; 1];
    assert_eq!(
        stream.read(&mut sonda).expect("leitura"),
        0,
        "login com nome fora do CP1252 fecha sem CNF"
    );
    assert_eq!(
        liberacao
            .recv_timeout(Duration::from_secs(5))
            .expect("release no fim da conexão"),
        "11:Disconnect"
    );
}
