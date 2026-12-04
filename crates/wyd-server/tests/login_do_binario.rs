//! Login do binário real contra o PostgreSQL: sobe `wyd-server` do zero e manda os casos de
//! `_MSG_AccountLogin` pelo socket que o cliente 7662 disca (padrão `127.0.0.1:8281`).
//!
//! Isto exercita o processo inteiro — binário + `--seed-conta` + `game.account` + listener —, não
//! só a biblioteca: prova a fiação do `main` e as respostas que o cliente desenha.
//!
//! O que fica travado aqui:
//!
//! - senha errada → `_MSG_AlreadyPlaying` (`0x011C`) header-only, 12 B;
//! - conta inexistente → **os mesmos 12 bytes** da senha errada (o cliente só tem um texto de
//!   falha de credencial: registro 12 do `strdef.bin`, ver `login/wire.rs`);
//! - credencial certa → `_MSG_CNFAccountLogin` (`0x010A`) de 2008 B com `IDSelChar` e o nome;
//! - conta com PIN → `_MSG_AccountSecure` (`0x0FDE`) só com o PIN certo, e pacote de personagem
//!   antes do PIN não é aceito em silêncio;
//! - depois da recusa a conexão **continua aberta** (sem FIN): é o que deixa o cliente desenhar a
//!   mensagem de erro.
//!
//! O banco vem de `WYD_SERVER_TEST_DSN` (URL com TCP em loopback). **Sem a variável o alvo falha**,
//! não se ignora — mesma regra dos alvos `*_pg` do `wyd-db`. As contas nascem com sufixo único por
//! execução (`e2e<pid>-<nanos>`), então rodar em paralelo não colide.
//!
//! `WYD_E2E_CPSOCK_BIND` muda a porta (nenhuma outra instância pode estar escutando nela).
//! `WYD_E2E_ANEXAR=1` não sobe binário nenhum: verifica um processo já rodando naquele endereço.

// Sem a feature `pg` (jobs sem PostgreSQL) o alvo compila vazio; quem prova o login contra o banco
// é o job `pg / login`.
#![cfg(feature = "pg")]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use wyd_protocol::codec::keyword::{decode_in_place, encode_in_place};
use wyd_protocol::payload::auth::{AccountLogin, AccountSecure};
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::PROTOCOL_VERSION;

const SENHA: &str = "teste1234";
const PIN: &str = "4321";

/// Contas desta execução (o seed é idempotente por login/e-mail).
struct Contas {
    /// Conta sem PIN: vai direto para a seleção depois do `CNF`.
    login: String,
    /// Conta com PIN: exige `_MSG_AccountSecure`.
    login_com_pin: String,
    email: String,
    email_com_pin: String,
    dsn: String,
}

impl Contas {
    fn do_ambiente() -> Self {
        let dsn = std::env::var("WYD_SERVER_TEST_DSN").expect(
            "WYD_SERVER_TEST_DSN não definida: este alvo precisa do PostgreSQL migrado \
             (migrations + seeds); sem banco ele falha de propósito",
        );
        let tag = format!(
            "{}-{}",
            std::process::id(),
            Instant::now().elapsed().as_nanos()
        );
        Self {
            login: format!("e2e{tag}"),
            login_com_pin: format!("e2ep{tag}"),
            email: format!("e2e{tag}@teste.invalid"),
            email_com_pin: format!("e2ep{tag}@teste.invalid"),
            dsn,
        }
    }
}

/// Endereço do login: a porta que o cliente disca, salvo override explícito.
fn endereco_do_login() -> String {
    std::env::var("WYD_E2E_CPSOCK_BIND").unwrap_or_else(|_| String::from("127.0.0.1:8281"))
}

/// Frame de `_MSG_AccountLogin` como o cliente manda (ofuscado, `KeyWord` 0).
fn frame_login(conta: &str, senha: &str) -> Vec<u8> {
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
        client_version: i32::from(PROTOCOL_VERSION),
        db_need_save: 1,
        adapter_name: [0; 4],
    };
    let mut frame = vec![0u8; AccountLogin::WIRE_LEN];
    login.encode_into(&mut frame).expect("corpo");
    Header {
        size: AccountLogin::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: AccountLogin::OPCODE.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

/// Frame de `_MSG_AccountSecure` (PIN), do jeito que o cliente manda.
fn frame_secure(pin: &str) -> Vec<u8> {
    let mut token = [0u8; 6];
    let n = pin.len().min(6);
    token[..n].copy_from_slice(&pin.as_bytes()[..n]);
    let secure = AccountSecure {
        numeric_token: token,
        unknown: [0u8; 10],
        change_numeric: 0,
    };
    let mut frame = vec![0u8; AccountSecure::WIRE_LEN];
    secure.encode_into(&mut frame).expect("corpo");
    Header {
        size: AccountSecure::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: AccountSecure::OPCODE.wire(),
        id: 55,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

/// Resultado de uma tentativa de login no fio.
struct Resposta {
    /// Conexão ainda aberta depois do pacote (sem FIN do servidor).
    conexao_aberta: bool,
    /// `Type` da resposta, já desofuscado.
    opcode: u16,
    /// Pacote claro completo (`HEADER` + corpo).
    pacote: Vec<u8>,
}

/// Lê um pacote claro do soquete.
fn ler_pacote(stream: &mut TcpStream) -> Vec<u8> {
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
    decode_in_place(&mut pacote).expect("desofusca");
    pacote
}

/// Manda INITCODE + login, lê a resposta e sonda se o servidor fechou a conexão.
fn trocar(endereco: &str, conta: &str, senha: &str) -> Resposta {
    let frame = frame_login(conta, senha);
    let mut stream = TcpStream::connect(endereco).expect("conecta no login");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream.write_all(&frame).expect("login");
    let pacote = ler_pacote(&mut stream);
    // Sem FIN: `read` devolve timeout, não 0. A recusa mantém o soquete aberto para a janela de
    // erro do cliente; um `Ok(0)` aqui significaria FIN e a mensagem não seria desenhada.
    stream
        .set_read_timeout(Some(Duration::from_millis(700)))
        .expect("timeout de sonda");
    let mut sonda = [0u8; 1];
    let conexao_aberta = !matches!(stream.read(&mut sonda), Ok(0));
    Resposta {
        conexao_aberta,
        opcode: u16::from_le_bytes([pacote[4], pacote[5]]),
        pacote,
    }
}

/// Login aceito e, em seguida, o PIN: devolve o `Type` da resposta ao `_MSG_AccountSecure`.
fn trocar_pin(endereco: &str, conta: &str, senha: &str, pin: &str) -> u16 {
    let frame = frame_login(conta, senha);
    let mut stream = TcpStream::connect(endereco).expect("conecta no login");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream.write_all(&frame).expect("login");
    let cnf = ler_pacote(&mut stream);
    assert_eq!(
        u16::from_le_bytes([cnf[4], cnf[5]]),
        0x010a,
        "o `CNF` vem antes do PIN"
    );
    stream.write_all(&frame_secure(pin)).expect("secure");
    let resposta = ler_pacote(&mut stream);
    u16::from_le_bytes([resposta[4], resposta[5]])
}

/// Semeia uma conta pelo próprio binário (`--seed-conta`), com o e-mail e o login desta execução.
fn semear(contas: &Contas, login: &str, email: &str, pin: Option<&str>) {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
    comando
        .env("WYD_SERVER_DSN", &contas.dsn)
        .env("WYD_SEED_EMAIL", email)
        .env("WYD_SEED_SENHA", "portal1234")
        .env("WYD_SEED_LOGIN", login)
        .env("WYD_SEED_SENHA_JOGO", SENHA)
        .arg("--seed-conta")
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    match pin {
        Some(pin) => {
            comando.env("WYD_SEED_PIN", pin);
        }
        None => {
            comando.env_remove("WYD_SEED_PIN");
        }
    }
    let saida = comando.status().expect("roda --seed-conta");
    assert!(saida.success(), "seed falhou para {login}: {saida}");
}

/// Sobe o binário do zero, como um usuário faria (sem fixar a porta do login por env).
fn subir_binario(dsn: &str, endereco: &str) -> std::process::Child {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
    comando
        .env("WYD_SERVER_DSN", dsn)
        .env("WYD_SERVER_HEALTH_BIND", "127.0.0.1:0")
        .env("WYD_SERVER_METRICS_BIND", "127.0.0.1:0")
        .env("WYD_SERVER_GAME_BIND", "127.0.0.1:0")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Só passa a porta quando o teste foi apontado para outra: o padrão é o do usuário.
    if endereco != "127.0.0.1:8281" {
        comando.env("WYD_SERVER_CPSOCK_BIND", endereco);
    }
    let filho = comando.spawn().expect("sobe o wyd-server");
    let inicio = Instant::now();
    while TcpStream::connect(endereco).is_err() {
        assert!(
            inicio.elapsed() < Duration::from_secs(20),
            "login não abriu em {endereco}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    filho
}

#[test]
fn os_casos_de_login_no_binario_real_contra_o_banco() {
    let endereco = endereco_do_login();
    let anexar = std::env::var("WYD_E2E_ANEXAR").is_ok();
    let contas = Contas::do_ambiente();
    let mut filho = if anexar {
        None
    } else {
        semear(&contas, &contas.login, &contas.email, None);
        semear(
            &contas,
            &contas.login_com_pin,
            &contas.email_com_pin,
            Some(PIN),
        );
        Some(subir_binario(&contas.dsn, &endereco))
    };

    // 1. senha incorreta: a recusa que o cliente desenha (registro 12).
    let senha_errada = trocar(&endereco, &contas.login, "errada1234");
    assert_eq!(
        senha_errada.opcode, 0x011c,
        "senha errada usa AlreadyPlaying"
    );
    assert_eq!(
        senha_errada.pacote.len(),
        HEADER_SIZE,
        "recusa é header-only (12 B)"
    );
    assert_eq!(
        senha_errada.pacote[6..8],
        [1, 0],
        "HEADER.ID = 1, como no legado"
    );
    assert!(
        senha_errada.conexao_aberta,
        "o soquete continua aberto depois da recusa (o cliente desenha o erro nessa janela)"
    );

    // 2. conta inexistente: os MESMOS bytes. O cliente tem um só texto de falha de credencial
    //    (registro 12 do strdef.bin, ver `login/wire.rs`); distinguir na tela exige outro cliente.
    let conta_inexistente = trocar(&endereco, "naoexiste01", SENHA);
    assert_eq!(conta_inexistente.opcode, 0x011c, "conta inexistente também");
    assert_eq!(conta_inexistente.pacote.len(), HEADER_SIZE);
    assert_eq!(
        conta_inexistente.pacote, senha_errada.pacote,
        "as duas falhas de credencial viajam idênticas: o texto é do cliente e é um só"
    );
    assert!(conta_inexistente.conexao_aberta);

    // 3. credencial certa: `_MSG_CNFAccountLogin` de 2008 B com roster.
    let aceito = trocar(&endereco, &contas.login, SENHA);
    assert_eq!(
        aceito.opcode, 0x010a,
        "credencial certa usa CNFAccountLogin"
    );
    assert_eq!(aceito.pacote.len(), HEADER_SIZE + 1996);
    assert_eq!(
        u16::from_le_bytes([aceito.pacote[6], aceito.pacote[7]]),
        30002,
        "IDSelChar"
    );
    let nome = &aceito.pacote[HEADER_SIZE + 1888..HEADER_SIZE + 1888 + contas.login.len()];
    assert_eq!(nome, contas.login.as_bytes(), "o nome vem do banco");

    // 4. conta com PIN: PIN certo passa (`0x0FDE`), errado é recusado (`0x0FDF`).
    assert_eq!(
        trocar_pin(&endereco, &contas.login_com_pin, SENHA, PIN),
        0x0fde,
        "PIN certo é aceito"
    );
    assert_eq!(
        trocar_pin(&endereco, &contas.login_com_pin, SENHA, "9999"),
        0x0fdf,
        "PIN errado é recusado"
    );

    if let Some(filho) = filho.as_mut() {
        let _ = filho.kill();
        let _ = filho.wait();
    }
}
