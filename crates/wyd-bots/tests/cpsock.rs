//! Integração do cliente CPSock (`B4`/`B5`) contra o servidor real em loopback.
//!
//! O servidor usa o adaptador de login CPSock do `wyd-server` (`atender`) com
//! `Contas` real e sem persistência; o cliente usa o `wyd-protocol`. Prova
//! `INITCODE`, ofuscação, checksum, aceite (`CNFAccountLogin` de 2008 B), recusa
//! (`AlreadyPlaying` header-only), erros de protocolo e `mover` (seleção recusada,
//! corpo inválido e `ClientTick` divergente), sem `sleep`.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::time::Duration;

use wyd_bots::adaptador::cliente::cpsock::ClienteCpsock;
use wyd_bots::modelo::cenario::CenarioMovimento;
use wyd_bots::porta::ambiente::Alvo;
use wyd_bots::porta::cliente_cpsock::{PortaDeClienteCpsock, ResultadoLogin, ResultadoMovimento};
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{
    Action, CNFAccountLogin, CNFCharacterLogin, CharacterLoginFail, CreateMob, WirePayload,
};
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;
use wyd_server::adaptador::entrada::cpsock::{atender, Erro};
use wyd_server::adaptador::saida::arquivo::contas::{self, Contas};
use wyd_server::dominio::login::Desfecho;

fn contas_de_teste() -> Arc<Contas> {
    let hash = contas::hash_de_senha("teste1234").expect("hash");
    Arc::new(Contas::de_texto(&format!("teste01:{hash}\n")).expect("fonte"))
}

fn servidor(
    esperadas: usize,
) -> (
    SocketAddr,
    std::thread::JoinHandle<Vec<Result<Desfecho, Erro>>>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let contas = contas_de_teste();
    let handle = std::thread::spawn(move || {
        let mut desfechos = Vec::with_capacity(esperadas);
        for _ in 0..esperadas {
            let (stream, _) = listener.accept().expect("aceita");
            desfechos.push(atender(stream, contas.as_ref(), None));
        }
        desfechos
    });
    (endereco, handle)
}

fn montar_quadro<T: WirePayload>(payload: &T, key_word: u8, client_tick: u32) -> Vec<u8> {
    let mut frame = vec![0u8; T::WIRE_LEN];
    Header {
        size: u16::try_from(T::WIRE_LEN).expect("tamanho"),
        key_word,
        checksum: 0,
        message_type: T::OPCODE.wire(),
        id: 1,
        client_tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    payload.encode_into(&mut frame).expect("corpo");
    encode_in_place(&mut frame, key_word).expect("ofuscação");
    frame
}

fn montar_opcode_com_corpo_com_tick(
    opcode: Opcode,
    corpo: &[u8],
    key_word: u8,
    client_tick: u32,
) -> Vec<u8> {
    let tamanho = HEADER_SIZE + corpo.len();
    let mut frame = vec![0u8; tamanho];
    Header {
        size: u16::try_from(tamanho).expect("tamanho"),
        key_word,
        checksum: 0,
        message_type: opcode.wire(),
        id: 1,
        client_tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    frame[HEADER_SIZE..].copy_from_slice(corpo);
    encode_in_place(&mut frame, key_word).expect("ofuscação");
    frame
}

fn montar_opcode_com_corpo(opcode: Opcode, corpo: &[u8], key_word: u8) -> Vec<u8> {
    montar_opcode_com_corpo_com_tick(opcode, corpo, key_word, 0)
}

fn montar_header_only(opcode: Opcode, key_word: u8) -> Vec<u8> {
    montar_opcode_com_corpo(opcode, &[], key_word)
}

fn montar_header_only_com_tick(opcode: Opcode, key_word: u8, client_tick: u32) -> Vec<u8> {
    montar_opcode_com_corpo_com_tick(opcode, &[], key_word, client_tick)
}

fn servidor_quadros(quadros: Vec<Vec<u8>>) -> (SocketAddr, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("aceita");
        for quadro in quadros {
            stream.write_all(&quadro).expect("resposta");
        }
        let mut descarte = [0u8; 64];
        while stream.read(&mut descarte).is_ok_and(|lidos| lidos > 0) {}
    });
    (endereco, handle)
}

fn cliente(endereco: SocketAddr) -> ClienteCpsock {
    ClienteCpsock::novo(Alvo::parse(&endereco.to_string()).expect("alvo"))
}

fn cenario_movimento() -> CenarioMovimento {
    CenarioMovimento {
        slot: 0,
        tick: 77,
        destino_x: 7,
        destino_y: 8,
        esperado_concluido: true,
    }
}

fn create_mob() -> CreateMob {
    CreateMob {
        pos_x: 0,
        pos_y: 0,
        mob_id: 1,
        mob_name: [0; 16],
        equip: [0; 16],
        affect: [0; 32],
        guild: 0,
        guild_member_type: 0,
        unknow: [0; 3],
        level: 1,
        ac: 0,
        damage: 0,
        merchant: 0,
        attack_run: 0,
        direction: 0,
        chaos_rate: 0,
        max_hp: 0,
        max_mp: 0,
        hp: 0,
        mp: 0,
        strength: 0,
        intelligence: 0,
        dexterity: 0,
        constitution: 0,
        create_type: CreateMob::CREATE_JUST_ENTERED,
        anct_code: [0; 16],
        tab: [0; 26],
        hold: 0,
    }
}

#[test]
fn login_cpsock_aceita_e_recusa_contra_servidor_real_em_loopback() {
    let (endereco, servidor) = servidor(2);
    let alvo = Alvo::parse(&endereco.to_string()).expect("alvo");
    let cliente = ClienteCpsock::novo(alvo);

    let aceito = cliente
        .login("teste01", "teste1234", Duration::from_secs(2))
        .expect("login aceito");
    assert_eq!(aceito, ResultadoLogin::Aceito);

    let recusado = cliente
        .login("teste01", "errada1234", Duration::from_secs(2))
        .expect("login recusado");
    assert_eq!(recusado, ResultadoLogin::Recusado);

    let desfechos = servidor.join().expect("servidor");
    assert!(matches!(desfechos[0], Ok(Desfecho::Aceita { .. })));
    assert!(matches!(desfechos[1], Ok(Desfecho::Recusada { .. })));
}

#[test]
fn login_cpsock_recusa_campos_longos_antes_do_socket() {
    let alvo = Alvo::local();
    let cliente = ClienteCpsock::novo(alvo);
    let erro = cliente
        .login(
            "conta-maior-que-16-bytes",
            "teste1234",
            Duration::from_millis(50),
        )
        .expect_err("conta longa");
    assert_eq!(erro, "conta maior que 16 bytes");
    assert!(!erro.contains("teste1234"));
}

#[test]
fn login_cpsock_recusa_checksum_invalido_sem_expor_senha() {
    let mut resposta = montar_quadro(&CNFAccountLogin::default(), 7, 0);
    resposta[3] ^= 0xff;
    let (endereco, servidor) = servidor_quadros(vec![resposta]);
    let erro = cliente(endereco)
        .login("teste01", "teste1234", Duration::from_secs(2))
        .expect_err("checksum inválido");
    assert!(erro.contains("checksum"), "{erro}");
    assert!(!erro.contains("teste1234"));
    servidor.join().expect("servidor");
}

#[test]
fn login_cpsock_recusa_cnf_com_tamanho_errado_e_opcode_inesperado() {
    let (endereco, servidor) =
        servidor_quadros(vec![montar_header_only(Opcode::CNFAccountLogin, 0)]);
    let erro = cliente(endereco)
        .login("teste01", "teste1234", Duration::from_secs(2))
        .expect_err("CNF curto");
    assert!(erro.contains("CNFAccountLogin"), "{erro}");
    servidor.join().expect("servidor");

    let (endereco, servidor) = servidor_quadros(vec![montar_header_only(Opcode::CreateMob, 0)]);
    let erro = cliente(endereco)
        .login("teste01", "teste1234", Duration::from_secs(2))
        .expect_err("opcode inesperado");
    assert!(erro.contains("opcode inesperado no login"), "{erro}");
    servidor.join().expect("servidor");
}

#[test]
fn login_cpsock_recusa_already_playing_com_corpo_e_size_fora_da_faixa() {
    let (endereco, servidor) = servidor_quadros(vec![montar_opcode_com_corpo(
        Opcode::AlreadyPlaying,
        &[0; 4],
        0,
    )]);
    let erro = cliente(endereco)
        .login("teste01", "teste1234", Duration::from_secs(2))
        .expect_err("AlreadyPlaying com corpo");
    assert!(erro.contains("AlreadyPlaying"), "{erro}");
    servidor.join().expect("servidor");

    let mut curto = montar_header_only(Opcode::AlreadyPlaying, 0);
    curto[..2].copy_from_slice(&11u16.to_le_bytes());
    let (endereco, servidor) = servidor_quadros(vec![curto]);
    let erro = cliente(endereco)
        .login("teste01", "teste1234", Duration::from_secs(2))
        .expect_err("Size fora da faixa");
    assert!(erro.contains("Size 11 fora da faixa"), "{erro}");
    servidor.join().expect("servidor");
}

#[test]
fn mover_cpsock_devolve_selecao_recusada() {
    let (endereco, servidor) = servidor_quadros(vec![
        montar_quadro(&CNFAccountLogin::default(), 0, 0),
        montar_quadro(&CharacterLoginFail, 0, 0),
    ]);
    let resultado = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_secs(2),
        )
        .expect("seleção recusada");
    assert_eq!(resultado, ResultadoMovimento::SelecaoRecusada);
    servidor.join().expect("servidor");
}

#[test]
fn mover_cpsock_recusa_corpo_de_selecao_invalido() {
    let (endereco, servidor) = servidor_quadros(vec![
        montar_quadro(&CNFAccountLogin::default(), 0, 0),
        montar_header_only(Opcode::CNFCharacterLogin, 0),
    ]);
    let erro = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_secs(2),
        )
        .expect_err("CNFCharacterLogin curto");
    assert!(erro.contains("corpo da seleção"), "{erro}");
    servidor.join().expect("servidor");
}

#[test]
fn mover_cpsock_recusa_tick_divergente() {
    let action = Action {
        pos_x: 7,
        pos_y: 8,
        effect: 0,
        speed: 4,
        route: [0u8; 24],
        target_x: 7,
        target_y: 8,
    };
    let (endereco, servidor) = servidor_quadros(vec![
        montar_quadro(&CNFAccountLogin::default(), 0, 0),
        montar_quadro(&CNFCharacterLogin::default(), 0, 0),
        montar_quadro(&create_mob(), 0, 0),
        montar_quadro(&action, 0, 78),
    ]);
    let erro = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_secs(2),
        )
        .expect_err("tick divergente");
    assert!(erro.contains("ClientTick divergente"), "{erro}");
    servidor.join().expect("servidor");
}

#[test]
fn mover_cpsock_recusa_login_recusado_e_opcodes_inesperados() {
    let (endereco, servidor) =
        servidor_quadros(vec![montar_header_only(Opcode::AlreadyPlaying, 0)]);
    let erro = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_secs(2),
        )
        .expect_err("login recusado no movimento");
    assert!(
        erro.contains("login recusado no cenário de movimento"),
        "{erro}"
    );
    assert!(!erro.contains("teste1234"));
    servidor.join().expect("servidor");

    let (endereco, servidor) = servidor_quadros(vec![
        montar_quadro(&CNFAccountLogin::default(), 0, 0),
        montar_quadro(&create_mob(), 0, 0),
    ]);
    let erro = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_secs(2),
        )
        .expect_err("opcode inesperado na seleção");
    assert!(erro.contains("opcode inesperado na seleção"), "{erro}");
    servidor.join().expect("servidor");

    let (endereco, servidor) = servidor_quadros(vec![
        montar_quadro(&CNFAccountLogin::default(), 0, 0),
        montar_quadro(&CNFCharacterLogin::default(), 0, 0),
        montar_quadro(&create_mob(), 0, 0),
        montar_quadro(&create_mob(), 0, 0),
    ]);
    let erro = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_secs(2),
        )
        .expect_err("opcode inesperado no passo");
    assert!(erro.contains("opcode inesperado no passo"), "{erro}");
    servidor.join().expect("servidor");
}

#[test]
fn mover_cpsock_recusa_corpos_invalidos_em_recusa_create_mob_e_action() {
    let (endereco, servidor) = servidor_quadros(vec![
        montar_quadro(&CNFAccountLogin::default(), 0, 0),
        montar_opcode_com_corpo(Opcode::CharacterLoginFail, &[0; 4], 0),
    ]);
    let erro = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_secs(2),
        )
        .expect_err("recusa de seleção com corpo");
    assert!(erro.contains("corpo da recusa"), "{erro}");
    servidor.join().expect("servidor");

    let (endereco, servidor) = servidor_quadros(vec![
        montar_quadro(&CNFAccountLogin::default(), 0, 0),
        montar_quadro(&CNFCharacterLogin::default(), 0, 0),
        montar_header_only(Opcode::CreateMob, 0),
    ]);
    let erro = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_secs(2),
        )
        .expect_err("CreateMob curto");
    assert!(erro.contains("corpo da entrada em cena"), "{erro}");
    servidor.join().expect("servidor");

    let (endereco, servidor) = servidor_quadros(vec![
        montar_quadro(&CNFAccountLogin::default(), 0, 0),
        montar_quadro(&CNFCharacterLogin::default(), 0, 0),
        montar_quadro(&create_mob(), 0, 0),
        montar_header_only_com_tick(Opcode::Action, 0, 77),
    ]);
    let erro = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_secs(2),
        )
        .expect_err("Action curto");
    assert!(erro.contains("corpo do passo"), "{erro}");
    servidor.join().expect("servidor");
}

#[test]
fn mover_cpsock_respeita_prazo_total_entre_fases() {
    let action = Action {
        pos_x: 7,
        pos_y: 8,
        effect: 0,
        speed: 4,
        route: [0u8; 24],
        target_x: 7,
        target_y: 8,
    };
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let servidor = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("aceita");
        let _ = stream.write_all(&montar_quadro(&CNFAccountLogin::default(), 0, 0));
        std::thread::sleep(Duration::from_millis(250));
        let _ = stream.write_all(&montar_quadro(&CNFCharacterLogin::default(), 0, 0));
        std::thread::sleep(Duration::from_millis(250));
        let _ = stream.write_all(&montar_quadro(&create_mob(), 0, 0));
        let _ = stream.write_all(&montar_quadro(&action, 0, 77));
    });
    let erro = cliente(endereco)
        .mover(
            "teste01",
            "teste1234",
            cenario_movimento(),
            Duration::from_millis(400),
        )
        .expect_err("prazo total deve vencer entre fases");
    assert!(erro.contains("prazo total esgotado"), "{erro}");
    servidor.join().expect("servidor");
}

#[test]
fn login_cpsock_recusa_resposta_em_conta_gotas_alem_do_prazo_total() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let endereco = listener.local_addr().expect("endereço");
    let servidor = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("aceita");
        for byte in montar_header_only(Opcode::AlreadyPlaying, 0) {
            std::thread::sleep(Duration::from_millis(40));
            if stream.write_all(&[byte]).is_err() {
                return;
            }
        }
    });
    let erro = cliente(endereco)
        .login("teste01", "teste1234", Duration::from_millis(150))
        .expect_err("conta-gotas deve vencer o prazo total");
    assert!(erro.contains("prazo total esgotado"), "{erro}");
    servidor.join().expect("servidor");
}
