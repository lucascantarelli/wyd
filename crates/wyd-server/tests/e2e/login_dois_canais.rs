//! Login real e prova de ponta a ponta nos dois canais: sobe dois processos `wyd-server`, um por
//! canal (`WYD_SERVER_CHANNEL=1` e `2`), com binds `:0` e o mesmo arquivo de contas.
//!
//! Prova os critérios C7/R1 e R6 sem Docker: cada processo aceita credencial correta, recusa senha
//! errada e conta inexistente com o mesmo `_MSG_AlreadyPlaying` header-only, tolera a seleção
//! sem resposta depois do `CNFAccountLogin`, e recusa estado inválido (versão fora do gate,
//! INITCODE errado, checksum adulterado, opcode estranho e `Size` abaixo do mínimo) fechando a
//! conexão sem enviar resposta. Os dois processos seguem vivos depois das recusas.
//!
//! Em cada canal também prova `GET /health` e `GET /ready` com 200, `GET /metrics` com 200 e as
//! métricas Prometheus, e `POST /internal/v1/control` de `kick` e `broadcast` com 200 e
//! `delivered_to:1` sobre mTLS; token errado recebe 401. O controle roda em bind TLS próprio
//! (`ADR-OPS-0022`) e o bind das sondas devolve 404 para o caminho do controle.
//!
//! A espera de subida usa a linha `event=start` do stdout, que só sai depois do bind síncrono dos
//! listeners e publica os endereços efetivamente vinculados; os testes consomem esses endereços,
//! sem adivinhar portas livres. Não há `sleep` de sincronização.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use wyd_protocol::payload::autenticacao::AccountLogin;
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;
use wyd_protocol::PROTOCOL_VERSION;

use super::login_comum::{
    abrir_pool, campo_da_linha, enviar_sonda_selecao_sem_resposta, frame_login,
    limpar_conta_no_banco, montar_login, preparar_conta_no_banco, runtime, trocar, trocar_e_manter,
    url_setup, url_wyd_game, ARRANQUE, CONTA, CORPO_CNF, SENHA,
};
use super::tls_comum::{configuracao_padrao, requisitar_tls, CaminhosTls, MaterialTls};

const SEGREDO_CONTROLE: &str = "segredo-e2e-controle";

struct Servidor {
    filho: Child,
    login: String,
    health: String,
    metrics: String,
    control: String,
    material: MaterialTls,
    leitor_stdout: Option<JoinHandle<()>>,
    leitor_stderr: Option<JoinHandle<()>>,
    stderr: Arc<Mutex<String>>,
}

impl Servidor {
    fn subir(canal: i16, dsn: &str, tls: &CaminhosTls, material: &MaterialTls) -> Self {
        let _guard = ARRANQUE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
        comando
            .env("WYD_SERVER_GROUP_ID", "1")
            .env("WYD_SERVER_CHANNEL", canal.to_string())
            .env("WYD_SERVER_HEALTH_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_METRICS_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_GAME_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_CPSOCK_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_CONTROL_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_CONTROL_TLS_CERT", &tls.server_cert)
            .env("WYD_SERVER_CONTROL_TLS_KEY", &tls.server_key)
            .env("WYD_SERVER_CONTROL_TLS_CA", &tls.ca)
            .env("WYD_DB_URL_GAME", dsn)
            .env(
                "WYD_SERVER_FEATURES",
                "login,game,metrics,control,-delivery",
            )
            .env("WYD_SERVER_CONTROL_TOKEN", SEGREDO_CONTROLE)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut filho = comando.spawn().expect("sobe o wyd-server");
        let stdout = filho.stdout.take().expect("stdout");
        let stderr = filho.stderr.take().expect("stderr");
        let (tx, rx) = mpsc::channel::<String>();
        let leitor_stdout = std::thread::spawn(move || {
            for linha in BufReader::new(stdout).lines() {
                let Ok(linha) = linha else { break };
                if tx.send(linha).is_err() {
                    // Continua drenando para o processo não bloquear no pipe.
                }
            }
        });
        let buffer_stderr = Arc::new(Mutex::new(String::new()));
        let buffer_clone = Arc::clone(&buffer_stderr);
        let leitor_stderr = std::thread::spawn(move || {
            let mut leitor = BufReader::new(stderr);
            let mut linha = String::new();
            loop {
                linha.clear();
                match leitor.read_line(&mut linha) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if let Ok(mut texto) = buffer_clone.lock() {
                            texto.push_str(&linha);
                        }
                    }
                }
            }
        });
        let mut servidor = Self {
            filho,
            login: String::new(),
            health: String::new(),
            metrics: String::new(),
            control: String::new(),
            material: material.clone(),
            leitor_stdout: Some(leitor_stdout),
            leitor_stderr: Some(leitor_stderr),
            stderr: buffer_stderr,
        };
        esperar_inicio(&rx, &mut servidor, canal);
        servidor
    }

    fn stderr(&self) -> String {
        self.stderr
            .lock()
            .map(|texto| texto.clone())
            .unwrap_or_default()
    }

    fn esta_vivo(&mut self, rotulo: &str) {
        assert!(
            self.filho.try_wait().expect("try_wait").is_none(),
            "{rotulo} encerrou durante o teste; stderr: {}",
            self.stderr()
        );
    }
}

impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.filho.kill();
        let _ = self.filho.wait();
        if let Some(leitor) = self.leitor_stdout.take() {
            let _ = leitor.join();
        }
        if let Some(leitor) = self.leitor_stderr.take() {
            let _ = leitor.join();
        }
    }
}

fn esperar_inicio(rx: &Receiver<String>, servidor: &mut Servidor, canal: i16) {
    let prazo = Instant::now() + Duration::from_secs(20);
    loop {
        let restante = prazo
            .checked_duration_since(Instant::now())
            .expect("processo não anunciou event=start em 20 s");
        match rx.recv_timeout(restante) {
            Ok(linha) if linha.contains("event=start") => {
                assert!(
                    linha.contains(&format!("channel={canal} ")),
                    "linha de início sem channel={canal}: {linha}"
                );
                servidor.login = campo_da_linha(&linha, "login=");
                servidor.health = campo_da_linha(&linha, "bind=");
                servidor.metrics = campo_da_linha(&linha, "metrics=");
                servidor.control = campo_da_linha(&linha, "control=");
                assert_ne!(servidor.control, "off", "controle desligado: {linha}");
                return;
            }
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => panic!(
                "canal {canal} não anunciou início em 20 s; stderr: {}",
                servidor.stderr()
            ),
            Err(RecvTimeoutError::Disconnected) => panic!(
                "processo do canal {canal} encerrou antes de anunciar início; stderr: {}",
                servidor.stderr()
            ),
        }
    }
}

struct PastaTemporaria(PathBuf);

impl Drop for PastaTemporaria {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn provar_credenciais(endereco: &str, canal: &str, conta: &str) {
    let senha_errada = trocar(endereco, conta, "errada1234");
    assert_eq!(
        senha_errada.opcode,
        Opcode::AlreadyPlaying.wire(),
        "{canal}: senha errada deve usar AlreadyPlaying"
    );
    assert_eq!(senha_errada.pacote.len(), HEADER_SIZE, "{canal}");
    assert_eq!(senha_errada.pacote[6..8], [1, 0], "{canal}: HEADER.ID");
    assert!(
        senha_errada.conexao_aberta,
        "{canal}: recusa mantém conexão"
    );

    let conta_inexistente = trocar(endereco, "naoexiste01", SENHA);
    assert_eq!(
        conta_inexistente.opcode,
        Opcode::AlreadyPlaying.wire(),
        "{canal}"
    );
    assert_eq!(conta_inexistente.pacote.len(), HEADER_SIZE, "{canal}");
    assert_eq!(
        conta_inexistente.pacote, senha_errada.pacote,
        "{canal}: conta inexistente e senha errada viajam idênticas"
    );
    assert!(conta_inexistente.conexao_aberta, "{canal}");

    let (aceito, mut sessao) = trocar_e_manter(endereco, conta, SENHA);
    assert_eq!(
        aceito.opcode,
        Opcode::CNFAccountLogin.wire(),
        "{canal}: credencial certa usa CNFAccountLogin"
    );
    assert_eq!(aceito.pacote.len(), HEADER_SIZE + CORPO_CNF, "{canal}");
    assert_eq!(
        u16::from_le_bytes([aceito.pacote[6], aceito.pacote[7]]),
        30002,
        "{canal}: IDSelChar"
    );
    assert_eq!(
        &aceito.pacote[HEADER_SIZE + 1888..HEADER_SIZE + 1895],
        conta.as_bytes(),
        "{canal}: nome da conta no corpo medido"
    );
    assert!(
        aceito.conexao_aberta,
        "{canal}: sessão aceita continua aberta"
    );

    enviar_sonda_selecao_sem_resposta(&mut sessao, Duration::from_millis(600), canal);
}

fn requisitar_http(
    endereco: &str,
    metodo: &str,
    rota: &str,
    cabecalhos: &str,
    corpo: Option<&str>,
) -> String {
    let corpo = corpo.unwrap_or("");
    let requisicao = format!(
        "{metodo} {rota} HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n{cabecalhos}\r\n{corpo}",
        corpo.len()
    );
    let mut conexao = TcpStream::connect(endereco)
        .unwrap_or_else(|erro| panic!("conecta HTTP em {endereco}: {erro}"));
    conexao
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout HTTP");
    conexao
        .set_write_timeout(Some(Duration::from_secs(5)))
        .expect("timeout de escrita HTTP");
    conexao
        .write_all(requisicao.as_bytes())
        .expect("envia HTTP");
    let mut resposta = String::new();
    conexao.read_to_string(&mut resposta).expect("lê HTTP");
    resposta
}

fn get(endereco: &str, rota: &str) -> String {
    requisitar_http(endereco, "GET", rota, "", None)
}

fn post_controle(servidor: &Servidor, token: Option<&str>, corpo: &str) -> String {
    let cabecalhos = token
        .map(|token| format!("Authorization: Bearer {token}\r\nX-Trace-Id: r6-e2e\r\n"))
        .unwrap_or_default();
    let requisicao = format!(
        "POST /internal/v1/control HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n{cabecalhos}\r\n{corpo}",
        corpo.len()
    );
    requisitar_tls(
        &servidor.control,
        configuracao_padrao(&servidor.material),
        "localhost",
        &requisicao,
    )
    .unwrap_or_else(|erro| panic!("controle TLS em {}: {erro}", servidor.control))
}

fn provar_sondas_e_controle(servidor: &Servidor, canal: &str) {
    let health = get(&servidor.health, "/health");
    assert!(
        health.starts_with("HTTP/1.1 200 OK"),
        "{canal}: /health: {health}"
    );
    assert!(health.ends_with("{\"ok\":true}"), "{canal}: corpo /health");

    let ready = get(&servidor.health, "/ready");
    assert!(
        ready.starts_with("HTTP/1.1 200 OK"),
        "{canal}: /ready: {ready}"
    );
    assert!(
        ready.ends_with("{\"pronto\":true}"),
        "{canal}: corpo /ready"
    );

    let serv00 = get(&servidor.health, "/serv00.htm");
    assert!(
        serv00.starts_with("HTTP/1.1 200 OK"),
        "{canal}: /serv00.htm: {serv00}"
    );
    assert!(
        serv00.ends_with("0\n0\n") && !serv00.contains(','),
        "{canal}: corpo /serv00.htm sem vírgula e um contador por canal: {serv00}"
    );

    let metrics = get(&servidor.metrics, "/metrics");
    assert!(
        metrics.starts_with("HTTP/1.1 200 OK"),
        "{canal}: /metrics: {metrics}"
    );
    assert!(
        metrics.contains("wyd_server_uptime_seconds"),
        "{canal}: /metrics sem uptime"
    );
    assert!(
        metrics.contains("wyd_server_channels_published 2"),
        "{canal}: /metrics sem canais publicados"
    );

    let nao_servido = requisitar_http(&servidor.health, "GET", "/internal/v1/control", "", None);
    assert!(
        nao_servido.starts_with("HTTP/1.1 404 Not Found"),
        "{canal}: controle nao pode existir no bind das sondas: {nao_servido}"
    );

    let kick = post_controle(
        servidor,
        Some(SEGREDO_CONTROLE),
        "{\"action\":\"kick\",\"session_id\":7}",
    );
    assert!(kick.starts_with("HTTP/1.1 200 OK"), "{canal}: kick: {kick}");
    assert!(
        kick.ends_with("{\"delivered_to\":1}"),
        "{canal}: ack do kick: {kick}"
    );

    let broadcast = post_controle(
        servidor,
        Some(SEGREDO_CONTROLE),
        "{\"action\":\"broadcast\",\"message\":\"prova R6\",\"scope\":{\"all\":true}}",
    );
    assert!(
        broadcast.starts_with("HTTP/1.1 200 OK"),
        "{canal}: broadcast: {broadcast}"
    );
    assert!(
        broadcast.ends_with("{\"delivered_to\":1}"),
        "{canal}: ack do broadcast: {broadcast}"
    );

    let negado = post_controle(
        servidor,
        Some("token-errado"),
        "{\"action\":\"kick\",\"session_id\":7}",
    );
    assert!(
        negado.starts_with("HTTP/1.1 401 Unauthorized"),
        "{canal}: token errado deveria ser 401: {negado}"
    );
    assert!(
        negado.ends_with("{\"erro\":\"token\"}"),
        "{canal}: corpo do 401: {negado}"
    );
}

fn fechar_sem_resposta(canal: &str, endereco: &str, caso: &str, initcode: &[u8; 4], frame: &[u8]) {
    let mut stream = TcpStream::connect(endereco)
        .unwrap_or_else(|erro| panic!("{canal}: {caso}: conecta: {erro}"));
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    stream.write_all(initcode).expect("initcode");
    if !frame.is_empty() {
        stream.write_all(frame).expect("frame");
    }
    let mut resposta = Vec::new();
    let mut bloco = [0u8; 64];
    loop {
        match stream.read(&mut bloco) {
            Ok(0) => break,
            Ok(n) => resposta.extend_from_slice(&bloco[..n]),
            Err(erro)
                if matches!(
                    erro.kind(),
                    std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
                ) =>
            {
                break;
            }
            Err(erro)
                if matches!(
                    erro.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                panic!("{canal}: {caso}: servidor manteve conexão aberta sem resposta")
            }
            Err(erro) => panic!("{canal}: {caso}: erro de leitura: {erro}"),
        }
    }
    assert!(
        resposta.is_empty(),
        "{canal}: {caso}: resposta inesperada: {resposta:?}"
    );
}

fn provar_estados_invalidos(endereco: &str, canal: &str) {
    let initcode = INITCODE.to_le_bytes();
    let versao_invalida = montar_login(
        CONTA,
        SENHA,
        i32::from(PROTOCOL_VERSION) - 1,
        AccountLogin::OPCODE.wire(),
    );
    fechar_sem_resposta(canal, endereco, "versão", &initcode, &versao_invalida);

    let mut checksum = frame_login(CONTA, SENHA);
    checksum[3] ^= 0xff;
    fechar_sem_resposta(canal, endereco, "checksum", &initcode, &checksum);

    let opcode_estranho = montar_login(
        CONTA,
        SENHA,
        i32::from(PROTOCOL_VERSION),
        Opcode::AlreadyPlaying.wire(),
    );
    fechar_sem_resposta(canal, endereco, "opcode", &initcode, &opcode_estranho);

    let mut tamanho_curto = vec![0u8; HEADER_SIZE];
    tamanho_curto[..2].copy_from_slice(&5u16.to_le_bytes());
    fechar_sem_resposta(canal, endereco, "Size 5", &initcode, &tamanho_curto);

    fechar_sem_resposta(canal, endereco, "INITCODE", &[0, 0, 0, 0], &[]);
}

#[test]
fn cliente_completa_login_nos_dois_canais_e_recusa_invalidos() {
    let Some(base) = url_setup() else {
        eprintln!(
            "WYD_SERVER_TEST_URL/WYD_DB_TEST_DSN ausente: e2e login dois canais não executado"
        );
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let dsn = url_wyd_game(&base);
    let senha_hash = wyd_server::adaptador::saida::arquivo::hash_de_senha(SENHA).expect("hash");
    let contas = [
        preparar_conta_no_banco(&runtime, &pool, CONTA, &senha_hash, None),
        preparar_conta_no_banco(&runtime, &pool, "teste02", &senha_hash, None),
    ];
    let material = MaterialTls::padrao();
    let certs =
        PastaTemporaria(std::env::temp_dir().join(format!("wyd-login-tls-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&certs.0);
    let tls = material.escrever_em(&certs.0);
    let mut canal_1 = Servidor::subir(1, &dsn, &tls, &material);
    let mut canal_2 = Servidor::subir(2, &dsn, &tls, &material);

    for (rotulo, endereco, conta) in [
        ("canal 1", &canal_1.login, contas[0].login.as_str()),
        ("canal 2", &canal_2.login, contas[1].login.as_str()),
    ] {
        provar_credenciais(endereco, rotulo, conta);
        provar_estados_invalidos(endereco, rotulo);
    }
    provar_sondas_e_controle(&canal_1, "canal 1");
    provar_sondas_e_controle(&canal_2, "canal 2");

    canal_1.esta_vivo("canal 1");
    canal_2.esta_vivo("canal 2");
    drop(canal_1);
    drop(canal_2);
    for conta in &contas {
        limpar_conta_no_banco(&runtime, &pool, conta);
    }
}
