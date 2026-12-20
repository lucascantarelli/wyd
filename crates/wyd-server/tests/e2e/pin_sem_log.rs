//! PIN do CPSock real: o valor não pode aparecer em log, resposta nem rótulo de erro.
//!
//! O teste sobe o binário `wyd-server`, captura o stdout do processo durante um PIN errado e
//! um PIN correto, exige as linhas de log dos dois desfechos e varre log, respostas do fio e
//! rótulos de erro atrás dos dígitos configurados ou tentados (`senha-numerica.md` §4.3/§4.7).

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use wyd_protocol::codec::ofuscacao::{decode_in_place, encode_in_place};
use wyd_protocol::payload::autenticacao::AccountSecure;
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;

use super::login_comum::{campo_da_linha, frame_login, ProcessoFilho, ARRANQUE, CONTA, SENHA};
use wyd_server::adaptador::saida::arquivo::{hash_de_pin, hash_de_senha};
use wyd_server::dominio::login::Recusa;
use wyd_server::dominio::pin::{ErroPin, ResultadoPin};

const PIN_CERTO: &str = "918273";
const PIN_ERRADO: &str = "246800";
const PIN_NOVO: &str = "135791";

struct PastaTemporaria(PathBuf);

impl Drop for PastaTemporaria {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct ServidorCpsock {
    filho: ProcessoFilho,
    leitor: Option<JoinHandle<()>>,
    rx: Receiver<String>,
    linhas: Vec<String>,
    endereco: String,
}

impl ServidorCpsock {
    fn subir(contas: &Path) -> Self {
        let _guard = ARRANQUE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
        comando
            .env("WYD_SERVER_GROUP_ID", "1")
            .env("WYD_SERVER_CHANNEL", "1")
            .env("WYD_SERVER_ACCOUNTS", contas)
            .env("WYD_SERVER_HEALTH_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_METRICS_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_GAME_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_CPSOCK_BIND", "127.0.0.1:0")
            .env(
                "WYD_SERVER_FEATURES",
                "login,game,metrics,-delivery,-control",
            )
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut filho = ProcessoFilho::novo(comando.spawn().expect("sobe o wyd-server"));
        let stdout = filho.crianca().stdout.take().expect("stdout");
        let (tx, rx) = mpsc::channel::<String>();
        let leitor = std::thread::spawn(move || {
            for linha in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(linha).is_err() {
                    break;
                }
            }
        });
        let mut servidor = Self {
            filho,
            leitor: Some(leitor),
            rx,
            linhas: Vec::new(),
            endereco: String::new(),
        };
        let prazo = Instant::now() + Duration::from_secs(20);
        loop {
            let Some(restante) = prazo.checked_duration_since(Instant::now()) else {
                panic!("processo não anunciou event=start em 20 s");
            };
            match servidor.rx.recv_timeout(restante) {
                Ok(linha) => {
                    let inicio = linha.contains("event=start");
                    servidor.linhas.push(linha.clone());
                    if inicio {
                        servidor.endereco = campo_da_linha(&linha, "login=");
                        return servidor;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    panic!("processo não anunciou event=start em 20 s")
                }
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("processo encerrou antes de event=start")
                }
            }
        }
    }

    fn aguardar_log(&mut self, rotulo: &str, procurados: &[&str]) {
        let prazo = Instant::now() + Duration::from_secs(10);
        loop {
            if self
                .linhas
                .iter()
                .any(|linha| procurados.iter().all(|termo| linha.contains(termo)))
            {
                return;
            }
            let Some(restante) = prazo.checked_duration_since(Instant::now()) else {
                panic!("log `{rotulo}` não apareceu; linhas: {:?}", self.linhas);
            };
            match self.rx.recv_timeout(restante) {
                Ok(linha) => self.linhas.push(linha),
                Err(RecvTimeoutError::Timeout) => {
                    panic!("log `{rotulo}` não apareceu; linhas: {:?}", self.linhas)
                }
                Err(RecvTimeoutError::Disconnected) => panic!(
                    "processo encerrou antes do log `{rotulo}`; linhas: {:?}",
                    self.linhas
                ),
            }
        }
    }

    fn encerrar(mut self) -> Vec<String> {
        self.filho.encerrar();
        if let Some(leitor) = self.leitor.take() {
            let _ = leitor.join();
        }
        while let Ok(linha) = self.rx.try_recv() {
            self.linhas.push(linha);
        }
        self.linhas
    }
}

fn frame_pin(digitos: &[u8], change: i32) -> Vec<u8> {
    let mut token = [0u8; 6];
    let n = digitos.len().min(6);
    token[..n].copy_from_slice(&digitos[..n]);
    let secure = AccountSecure {
        numeric_token: token,
        unknown: [0u8; 10],
        change_numeric: change,
    };
    let mut frame = vec![0u8; AccountSecure::WIRE_LEN];
    secure.encode_into(&mut frame).expect("corpo AccountSecure");
    Header {
        size: AccountSecure::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::AccountSecure.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

fn ler_resposta(stream: &mut TcpStream) -> (u16, Vec<u8>) {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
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

fn conexao_fecha(stream: &mut TcpStream) -> bool {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    let mut sonda = [0u8; 1];
    matches!(stream.read(&mut sonda), Ok(0))
}

fn contem(pacote: &[u8], texto: &str) -> bool {
    let alvo = texto.as_bytes();
    pacote.windows(alvo.len()).any(|janela| janela == alvo)
}

fn abrir_login(endereco: &str) -> TcpStream {
    let mut stream = TcpStream::connect(endereco).expect("conecta no login");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream.write_all(&frame_login(CONTA, SENHA)).expect("login");
    let (opcode, pacote) = ler_resposta(&mut stream);
    assert_eq!(opcode, Opcode::CNFAccountLogin.wire());
    assert_eq!(pacote.len(), HEADER_SIZE + 1996);
    stream
}

#[test]
fn pin_nao_aparece_em_log_resposta_nem_rotulo() {
    let dir = std::env::temp_dir().join(format!("wyd-pin-log-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp");
    let pasta = PastaTemporaria(dir);
    let contas = pasta.0.join("contas.dev");
    let senha = hash_de_senha(SENHA).expect("hash senha");
    let pin = hash_de_pin(PIN_CERTO).expect("hash pin");
    std::fs::write(&contas, format!("{CONTA}:{senha}:{pin}\n")).expect("contas");
    let mut servidor = ServidorCpsock::subir(&contas);

    let mut errado = abrir_login(&servidor.endereco);
    errado
        .write_all(&frame_pin(PIN_ERRADO.as_bytes(), 0))
        .expect("PIN errado");
    let (opcode_errado, pacote_errado) = ler_resposta(&mut errado);
    assert_eq!(opcode_errado, Opcode::AccountSecureFail.wire());
    assert_eq!(pacote_errado.len(), HEADER_SIZE + 1);
    assert_eq!(pacote_errado[HEADER_SIZE], 2, "PinIncorreto");
    assert!(conexao_fecha(&mut errado), "recusa fecha a conexão");
    servidor.aguardar_log(
        "PIN errado",
        &["event=pin", "result=refused", "reason=pin_incorreto"],
    );

    let mut certo = abrir_login(&servidor.endereco);
    certo
        .write_all(&frame_pin(PIN_CERTO.as_bytes(), 0))
        .expect("PIN correto");
    let (opcode_certo, pacote_certo) = ler_resposta(&mut certo);
    assert_eq!(opcode_certo, Opcode::AccountSecure.wire());
    assert_eq!(pacote_certo.len(), HEADER_SIZE, "aceite header-only");
    certo
        .write_all(&frame_pin(PIN_NOVO.as_bytes(), 1))
        .expect("PIN novo");
    let (opcode_novo, pacote_novo) = ler_resposta(&mut certo);
    assert_eq!(opcode_novo, Opcode::AccountSecure.wire());
    assert_eq!(pacote_novo.len(), HEADER_SIZE, "aceite header-only");
    drop(certo);
    servidor.aguardar_log("PIN correto", &["event=pin", "result=ok", "mode=conferido"]);
    servidor.aguardar_log(
        "troca de PIN",
        &["event=pin", "result=ok", "mode=alterado", "change=1"],
    );

    let linhas = servidor.encerrar();
    assert!(
        linhas
            .iter()
            .any(|linha| linha.contains("event=pin") && linha.contains("result=refused")),
        "linhas de log do CPSock não capturadas: {linhas:?}"
    );
    assert!(
        linhas
            .iter()
            .any(|linha| linha.contains("event=pin") && linha.contains("result=ok")),
        "linhas de log do CPSock não capturadas: {linhas:?}"
    );
    assert!(
        linhas.iter().any(|linha| linha.contains("event=pin")
            && linha.contains("mode=alterado")
            && linha.contains("change=1")),
        "log da troca de PIN não capturado: {linhas:?}"
    );
    for linha in &linhas {
        assert!(
            !linha.contains(PIN_CERTO),
            "PIN configurado vazou no log: {linha}"
        );
        assert!(
            !linha.contains(PIN_ERRADO),
            "PIN tentado vazou no log: {linha}"
        );
        assert!(!linha.contains(PIN_NOVO), "PIN novo vazou no log: {linha}");
    }

    for pacote in [&pacote_errado, &pacote_certo, &pacote_novo] {
        assert!(!contem(pacote, PIN_CERTO), "PIN configurado na resposta");
        assert!(!contem(pacote, PIN_ERRADO), "PIN tentado na resposta");
        assert!(!contem(pacote, PIN_NOVO), "PIN novo na resposta");
        let debug = format!("{pacote:?}");
        assert!(!debug.contains(PIN_CERTO), "PIN configurado na resposta");
        assert!(!debug.contains(PIN_ERRADO), "PIN tentado na resposta");
        assert!(!debug.contains(PIN_NOVO), "PIN novo na resposta");
    }

    let mut rotulos = Vec::new();
    for erro in [
        ErroPin::Formato,
        ErroPin::Incorreto,
        ErroPin::Bloqueado,
        ErroPin::TrocaNaoArmada,
    ] {
        rotulos.push(erro.como_str().to_string());
        rotulos.push(erro.to_string());
        rotulos.push(format!("{erro:?}"));
    }
    for resultado in [
        ResultadoPin::Conferido,
        ResultadoPin::Cadastrado,
        ResultadoPin::Alterado,
    ] {
        rotulos.push(resultado.como_str().to_string());
        rotulos.push(format!("{resultado:?}"));
    }
    for recusa in [
        Recusa::ContaDesconhecida,
        Recusa::SenhaIncorreta,
        Recusa::TrocaInvalida,
        Recusa::PinIncorreto,
        Recusa::PinBloqueado,
    ] {
        rotulos.push(recusa.como_str().to_string());
        rotulos.push(format!("{recusa:?}"));
    }
    for rotulo in &rotulos {
        assert!(
            !rotulo.contains(PIN_CERTO),
            "PIN configurado no rótulo: {rotulo}"
        );
        assert!(
            !rotulo.contains(PIN_ERRADO),
            "PIN tentado no rótulo: {rotulo}"
        );
        assert!(!rotulo.contains(PIN_NOVO), "PIN novo no rótulo: {rotulo}");
    }
}
