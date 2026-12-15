//! Login do binário real: sobe `wyd-server` do zero e manda os quatro casos de `_MSG_AccountLogin`
//! pelo socket que o cliente 7662 disca (`127.0.0.1:8281`, o padrão do processo).
//!
//! Isto exercita o processo inteiro (binário + `contas.dev` + listener), não só a biblioteca: é a
//! prova de que a fiação do `main` está certa e de que as respostas são as que o cliente desenha.
//!
//! O que fica travado aqui:
//!
//! - senha errada → `_MSG_AlreadyPlaying` (`0x011C`) header-only, 12 B;
//! - conta inexistente → **os mesmos 12 bytes** da senha errada (o cliente só tem um texto de
//!   falha de credencial: registro 12 do `strdef.bin`, ver `login/wire.rs`);
//! - credencial certa → `_MSG_CNFAccountLogin` (`0x010A`) de 2008 B com `IDSelChar` e o nome;
//! - depois da recusa a conexão **continua aberta** (sem FIN): é o que deixa o cliente desenhar a
//!   mensagem de erro.
//!
//! `WYD_E2E_CPSOCK_BIND` muda a porta (nenhuma outra instância pode estar escutando nela).
//! `WYD_E2E_ANEXAR=1` não sobe binário nenhum: verifica um processo já rodando naquele
//! endereço — é assim que a instância subida "como um usuário" com `contas.dev` é conferida.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use wyd_protocol::wire::header::HEADER_SIZE;

use super::login_comum::{trocar, trocar_e_manter, CONTA, SENHA};

/// Endereço do login: a porta que o cliente disca, salvo override explícito.
fn endereco_do_login() -> String {
    std::env::var("WYD_E2E_CPSOCK_BIND").unwrap_or_else(|_| String::from("127.0.0.1:8281"))
}

/// Sobe o binário do zero, como um usuário faria (sem fixar a porta do login por env).
fn subir_binario(contas: &std::path::Path, endereco: &str) -> std::process::Child {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
    comando
        .env("WYD_SERVER_ACCOUNTS", contas)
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

/// A seleção pós-`CNF` não é respondida: o passo 0 termina no login.
fn selecao_nao_e_respondida(endereco: &str) {
    // 4. depois do `CNF`, a seleção é tolerada e NÃO respondida: o passo 0 termina no login.
    let (aceito2, mut sessao) = trocar_e_manter(endereco, CONTA, SENHA);
    assert_eq!(aceito2.opcode, 0x010a);
    sessao
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout da seleção");
    // `HEADER` de 12 B com `Size = 12`: o formato que `manter_sessao` consome (não decodifica opcode).
    sessao
        .write_all(&[12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
        .expect("frame de seleção");
    let mut sonda = [0u8; 1];
    match sessao.read(&mut sonda) {
        Ok(0) => panic!("o servidor fechou a sessão depois do login"),
        Ok(n) => panic!("o passo 0 respondeu {n} byte(s) à seleção; ele não serve seleção"),
        Err(erro)
            if matches!(
                erro.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ) => {}
        Err(erro) => panic!("erro inesperado depois do login: {erro}"),
    }
}

#[test]
fn os_quatro_casos_de_login_no_binario_real() {
    let endereco = endereco_do_login();
    let anexar = std::env::var("WYD_E2E_ANEXAR").is_ok();
    // Instância de fora: não cria arquivo, não sobe filho e não mata nada.
    let dir = std::env::temp_dir().join(format!("wyd-login-{}", std::process::id()));
    let mut filho = if anexar {
        None
    } else {
        std::fs::create_dir_all(&dir).expect("temp");
        let contas = dir.join("contas.dev");
        let hash = wyd_server::adaptador::saida::arquivo::hash_de_senha(SENHA).expect("hash");
        std::fs::write(&contas, format!("{CONTA}:{hash}\n")).expect("contas");
        Some(subir_binario(&contas, &endereco))
    };

    // 1. senha incorreta: a recusa que o cliente desenha (registro 12).
    let senha_errada = trocar(&endereco, CONTA, "errada1234");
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
    let aceito = trocar(&endereco, CONTA, SENHA);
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
    assert_eq!(
        &aceito.pacote[HEADER_SIZE + 1888..HEADER_SIZE + 1895],
        b"teste01"
    );

    // 4. depois do `CNF`, a seleção é tolerada e NÃO respondida: o passo 0 termina no login.
    selecao_nao_e_respondida(&endereco);

    if let Some(filho) = filho.as_mut() {
        let _ = filho.kill();
        let _ = filho.wait();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
