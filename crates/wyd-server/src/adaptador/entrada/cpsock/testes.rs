use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use wyd_protocol::codec::ofuscacao::{decode_in_place, encode_in_place};
use wyd_protocol::payload::autenticacao::AccountLogin;
use wyd_protocol::payload::{CharacterLogin, Restart, WirePayload};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;
use wyd_protocol::PROTOCOL_VERSION;

use super::resposta::{CORPO_CNF, ID_SELCHAR};
use super::{atender, servir_listener, Erro};
use crate::adaptador::saida::arquivo::contas;
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::porta::controle::FilaControle;

pub(super) fn contas_de_teste() -> Arc<contas::Contas> {
    let hash = contas::hash_de_senha("teste1234").expect("hash");
    Arc::new(contas::Contas::de_texto(&format!("teste01:{hash}\n")).expect("fonte"))
}

pub(super) fn frame_login(conta: &str, senha: &str) -> Vec<u8> {
    frame_login_com(
        conta,
        senha,
        i32::from(PROTOCOL_VERSION),
        AccountLogin::OPCODE.wire(),
    )
}

pub(super) fn frame_login_com(conta: &str, senha: &str, versao: i32, opcode: u16) -> Vec<u8> {
    let mut nome = [0u8; 16];
    let n = conta.len().min(16);
    nome[..n].copy_from_slice(&conta.as_bytes()[..n]);
    let mut senha_bytes = [0u8; 12];
    let s = senha.len().min(12);
    senha_bytes[..s].copy_from_slice(&senha.as_bytes()[..s]);
    let login = AccountLogin {
        account_password: senha_bytes,
        account_name: nome,
        zero: [0u8; 52],
        client_version: versao,
        db_need_save: 1,
        adapter_name: [0; 4],
    };
    let mut frame = vec![0u8; AccountLogin::WIRE_LEN];
    login.encode_into(&mut frame).expect("corpo");
    let cabecalho = Header {
        size: AccountLogin::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: opcode,
        id: 1,
        client_tick: 0,
    };
    cabecalho.encode(&mut frame).expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

pub(super) fn frame_restart(tick: u32, key_word: u8) -> Vec<u8> {
    let mut frame = vec![0u8; Restart::WIRE_LEN];
    Restart.encode_into(&mut frame).expect("corpo Restart");
    Header {
        size: Restart::WIRE_LEN as u16,
        key_word,
        checksum: 0,
        message_type: Opcode::Restart.wire(),
        id: 329,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho Restart");
    encode_in_place(&mut frame, key_word).expect("ofuscação Restart");
    frame
}

pub(super) fn par_tcp() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let endereco = listener.local_addr().expect("endereço");
    let cliente = TcpStream::connect(endereco).expect("conecta");
    let (servidor, _) = listener.accept().expect("aceita");
    (cliente, servidor)
}

fn recusa_estado(initcode: &[u8; 4], frame: &[u8]) -> Erro {
    let contas = contas_de_teste();
    let (mut cliente, servidor) = par_tcp();
    cliente
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    cliente.write_all(initcode).expect("initcode");
    if !frame.is_empty() {
        cliente.write_all(frame).expect("frame");
    }
    let erro = atender(servidor, contas.as_ref(), None).expect_err("estado inválido deve falhar");
    let mut sonda = [0u8; 1];
    let lidos = cliente.read(&mut sonda).expect("leitura");
    assert_eq!(lidos, 0, "fechou sem resposta depois do erro");
    erro
}

fn subir(contas: Arc<contas::Contas>) -> String {
    subir_com(contas, None)
}

pub(super) fn subir_com(
    contas: Arc<contas::Contas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
) -> String {
    subir_com_controle(contas, sessoes, None)
}

pub(super) fn subir_com_controle(
    contas: Arc<contas::Contas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
    controle: Option<Arc<dyn FilaControle>>,
) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
    let bind = listener.local_addr().expect("endereço").to_string();
    std::thread::spawn(move || {
        let _ = servir_listener(listener, contas, sessoes, controle);
    });
    bind
}

pub(super) fn trocar(bind: &str, frame: Vec<u8>) -> (u8, u16, Vec<u8>) {
    let mut stream = TcpStream::connect(bind).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream.write_all(&frame).expect("login");
    let mut head = [0u8; HEADER_SIZE];
    stream.read_exact(&mut head).expect("cabeçalho da resposta");
    let size = usize::from(u16::from_le_bytes([head[0], head[1]]));
    let mut pacote = vec![0u8; size];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    if size > HEADER_SIZE {
        stream
            .read_exact(&mut pacote[HEADER_SIZE..])
            .expect("corpo da resposta");
    }
    wyd_protocol::codec::ofuscacao::decode_in_place(&mut pacote).expect("desofusca");
    (
        pacote[2],
        u16::from_le_bytes([pacote[4], pacote[5]]),
        pacote,
    )
}

pub(super) fn ler_resposta(stream: &mut TcpStream) -> (u16, Vec<u8>) {
    let mut head = [0u8; HEADER_SIZE];
    stream.read_exact(&mut head).expect("cabeçalho");
    let size = usize::from(u16::from_le_bytes([head[0], head[1]]));
    let mut pacote = vec![0u8; size];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    if size > HEADER_SIZE {
        stream
            .read_exact(&mut pacote[HEADER_SIZE..])
            .expect("corpo");
    }
    decode_in_place(&mut pacote).expect("desofusca");
    (u16::from_le_bytes([pacote[4], pacote[5]]), pacote)
}

pub(super) fn frame_character_login_com_tamanho(tamanho: usize, slot: i32, force: i32) -> Vec<u8> {
    let mut frame = vec![0u8; tamanho];
    Header {
        size: frame.len() as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::CharacterLogin.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    if tamanho >= CharacterLogin::WIRE_LEN {
        frame[12..16].copy_from_slice(&slot.to_le_bytes());
        frame[16..20].copy_from_slice(&force.to_le_bytes());
    }
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

pub(super) fn frame_character_login(slot: i32, force: i32) -> Vec<u8> {
    frame_character_login_com_tamanho(CharacterLogin::WIRE_LEN_CLIENTE, slot, force)
}

pub(super) fn abrir_login(bind: &str) -> (TcpStream, Vec<u8>) {
    let mut stream = TcpStream::connect(bind).expect("conecta");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream
        .write_all(&frame_login("teste01", "teste1234"))
        .expect("login");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    assert_eq!(pacote.len(), HEADER_SIZE + super::resposta::CORPO_CNF);
    (stream, pacote)
}

#[test]
fn senha_errada_recebe_already_playing_header_only() {
    let bind = subir(contas_de_teste());
    let (_, opcode, pacote) = trocar(&bind, frame_login("teste01", "errada1234"));
    assert_eq!(opcode, Opcode::AlreadyPlaying.wire());
    assert_eq!(opcode, 0x011c);
    assert_eq!(pacote.len(), HEADER_SIZE, "header-only, 12 B");
}

#[test]
fn conta_inexistente_recebe_already_playing_header_only() {
    let bind = subir(contas_de_teste());
    let (_, opcode, pacote) = trocar(&bind, frame_login("naoexiste", "teste1234"));
    assert_eq!(opcode, 0x011c);
    assert_eq!(pacote.len(), HEADER_SIZE);
}

#[test]
fn credencial_certa_recebe_cnf_com_o_corpo_medido() {
    let bind = subir(contas_de_teste());
    let (_, opcode, pacote) = trocar(&bind, frame_login("teste01", "teste1234"));
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    assert_eq!(opcode, 0x010a);
    assert_eq!(pacote.len(), HEADER_SIZE + CORPO_CNF);
    assert_eq!(u16::from_le_bytes([pacote[6], pacote[7]]), ID_SELCHAR);
    assert_eq!(&pacote[HEADER_SIZE + 1888..HEADER_SIZE + 1895], b"teste01");
}

#[test]
fn initcode_errado_recebe_erro_tipado_e_fecha_sem_resposta() {
    let erro = recusa_estado(&[0, 0, 0, 0], &[]);
    assert!(matches!(erro, Erro::InitCode(0)), "erro: {erro:?}");
}

#[test]
fn versao_fora_do_gate_recebe_erro_tipado_e_fecha_sem_resposta() {
    let recebida = i32::from(PROTOCOL_VERSION) - 1;
    let frame = frame_login_com(
        "teste01",
        "teste1234",
        recebida,
        AccountLogin::OPCODE.wire(),
    );
    let erro = recusa_estado(&INITCODE.to_le_bytes(), &frame);
    assert!(
        matches!(
            erro,
            Erro::Versao { recebida: r, esperada } if r == recebida && esperada == PROTOCOL_VERSION
        ),
        "erro: {erro:?}"
    );
}

#[test]
fn checksum_adulterado_recebe_erro_tipado_e_fecha_sem_resposta() {
    let mut frame = frame_login("teste01", "teste1234");
    frame[3] ^= 0xff;
    let erro = recusa_estado(&INITCODE.to_le_bytes(), &frame);
    assert!(matches!(erro, Erro::Frame(_)), "erro: {erro:?}");
}

#[test]
fn opcode_estranho_ao_login_recebe_erro_tipado_e_fecha_sem_resposta() {
    let frame = frame_login_com(
        "teste01",
        "teste1234",
        i32::from(PROTOCOL_VERSION),
        Opcode::AlreadyPlaying.wire(),
    );
    let erro = recusa_estado(&INITCODE.to_le_bytes(), &frame);
    assert!(matches!(erro, Erro::Opcode(0x011c)), "erro: {erro:?}");
}

#[test]
fn tamanho_de_frame_abaixo_do_minimo_recebe_erro_tipado_e_fecha_sem_resposta() {
    let mut frame = vec![0u8; HEADER_SIZE];
    frame[..2].copy_from_slice(&5u16.to_le_bytes());
    let erro = recusa_estado(&INITCODE.to_le_bytes(), &frame);
    assert!(
        matches!(erro, Erro::Frame(ref motivo) if motivo.contains("Size 5")),
        "erro: {erro:?}"
    );
}
