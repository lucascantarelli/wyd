//! Login CPSock do binário real — etapa 0 do `EPROD` (issue `#368`).
//!
//! O que este módulo é: um listener TCP que fala o handshake de login do cliente 7662 e responde
//! com os bytes **medidos** no canal legado — nada inventado. O que ele ainda não é: mundo,
//! personagem e sessão (o cliente chega à seleção e os pacotes seguintes são tolerados, sem
//! resposta).
//!
//! Ordem obrigatória (`docs/arquitetura/protocolo.md` §1):
//! `INITCODE` (4 B) → `HEADER` (12 B, `Size` em claro) → corpo ofuscado → checksum estrito →
//! `_MSG_AccountLogin` (`0x020D`) → gate de versão → senha → resposta.
//!
//! Respostas (contrato medido, ver [`wire`]):
//!
//! | Caso | Pacote | Cliente 7662 desenha |
//! |---|---|---|
//! | conta inexistente | `_MSG_AlreadyPlaying` `0x011C`, 12 B | registro 12 do `strdef.bin` |
//! | senha incorreta | `_MSG_AlreadyPlaying` `0x011C`, 12 B | **o mesmo** registro 12 |
//! | credencial certa | `_MSG_CNFAccountLogin` `0x010A`, 2008 B | a tela de seleção |
//!
//! As duas recusas são **idênticas de propósito**: o estágio de login do cliente só desenha texto
//! por `0x011C`/`0x011D` e os dois braços empurram o mesmo id `0x109aab8` (registro 12), que hoje
//! diz "Usuário ou senha incorretos.". O binário tem **um único** `push` desse id — a prova
//! completa, com endereços, está no cabeçalho de [`wire`]. Distinguir os dois casos na tela
//! exigiria outro cliente; no que o servidor controla, a distinção aparece no log, em
//! `reason=conta_inexistente` ou `reason=senha_incorreta`.
//!
//! "Falha ao tentar conectar." (registro 8, `0x109a8b8`) **não** é resposta de credencial: o
//! cliente a desenha no caminho de conexão (`0x4b383f`/`0x486447`). Se ela aparecer, o problema é
//! de soquete, não de senha.
//!
//! A conexão **continua aberta** depois da recusa (sem FIN) por [`JANELA_DE_ERRO`]: um FIN no
//! instante do pacote apaga a janela de erro do cliente antes de ela ser desenhada (medido em
//! `deprecated/docs/rust/03-progresso.md`, BUG-01).

pub mod contas;
mod wire;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use wyd_protocol::payload::auth::AccountLogin;
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::PROTOCOL_VERSION;

use contas::Contas;

/// Prazo do handshake: conexão muda não segura thread.
pub const PRAZO_HANDSHAKE: Duration = Duration::from_secs(10);
/// Janela em que a conexão fica aberta depois da recusa (o cliente desenha o erro nela).
pub const JANELA_DE_ERRO: Duration = Duration::from_secs(30);
/// Ociosidade da sessão já autenticada antes de o servidor soltar a conexão.
pub const OCIOSIDADE_SESSAO: Duration = Duration::from_secs(120);

/// Falha do listener ou de uma conexão.
#[derive(Debug)]
pub enum Erro {
    /// I/O com o cliente (saída, reset, timeout).
    Io(std::io::Error),
    /// Enquadramento, ofuscação ou checksum inválidos.
    Frame(String),
    /// Primeiros 4 bytes diferentes de `INITCODE`.
    InitCode(u32),
    /// Versão de cliente fora do gate.
    Versao {
        /// Versão que o cliente declarou no `_MSG_AccountLogin`.
        recebida: i32,
        /// Versão do gate (`PROTOCOL_VERSION`).
        esperada: u16,
    },
    /// Opcode que o login não atende.
    Opcode(u16),
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(erro) => write!(f, "io: {erro}"),
            Self::Frame(motivo) => write!(f, "frame inválido: {motivo}"),
            Self::InitCode(recebido) => write!(f, "INITCODE divergente: {recebido:#010x}"),
            Self::Versao { recebida, esperada } => {
                write!(f, "versão {recebida} fora do gate (esperado {esperada})")
            }
            Self::Opcode(opcode) => write!(f, "opcode sem handler no login: {opcode:#06x}"),
        }
    }
}

impl std::error::Error for Erro {}

impl From<std::io::Error> for Erro {
    fn from(erro: std::io::Error) -> Self {
        Self::Io(erro)
    }
}

/// Como a conexão terminou (para log e para teste).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Desfecho {
    /// Credencial aceita: `_MSG_CNFAccountLogin` enviado.
    Aceita {
        /// Login normalizado da conta.
        login: String,
    },
    /// Credencial recusada: `_MSG_AlreadyPlaying` enviado e conexão mantida na janela de erro.
    Recusada {
        /// Login que o cliente mandou.
        login: String,
        /// Motivo estável (`conta_inexistente`/`senha_incorreta`).
        motivo: &'static str,
    },
}

/// Sobe o listener e atende conexões para sempre, uma thread por conexão.
///
/// Erro de bind volta antes de aceitar qualquer conexão; erro de uma conexão é logado e não
/// derruba o processo.
pub fn servir(bind: &str, contas: Arc<Contas>) -> Result<(), Erro> {
    let listener = TcpListener::bind(bind).map_err(Erro::Io)?;
    log(
        "info",
        "login",
        &format!(
            "result=listening bind={bind} contas={} versao={PROTOCOL_VERSION}",
            contas.len()
        ),
    );
    for conexao in listener.incoming() {
        match conexao {
            Ok(stream) => {
                let contas = Arc::clone(&contas);
                std::thread::spawn(move || match atender(stream, &contas) {
                    Ok(desfecho) => log("info", "login", &resumo(&desfecho)),
                    Err(erro) => log("warn", "login", &format!("result=encerrada motivo={erro}")),
                });
            }
            Err(erro) => log(
                "warn",
                "login",
                &format!("result=accept_falhou motivo={erro}"),
            ),
        }
    }
    Ok(())
}

/// Atende **uma** conexão até a recusa, a aceitação ou o fim da sessão.
///
/// Devolve o desfecho do login; conexão que morre no meio volta como [`Erro`].
pub fn atender(mut stream: TcpStream, contas: &Contas) -> Result<Desfecho, Erro> {
    stream.set_read_timeout(Some(PRAZO_HANDSHAKE))?;
    stream.set_nodelay(true).ok();

    let mut init = [0u8; 4];
    stream.read_exact(&mut init)?;
    let recebido = u32::from_le_bytes(init);
    if recebido != INITCODE {
        return Err(Erro::InitCode(recebido));
    }

    let pedido = wire::ler_frame(&mut stream)?;
    if let Some(opcode) = pedido.opcode {
        if opcode != AccountLogin::OPCODE {
            return Err(Erro::Opcode(opcode.wire()));
        }
    }
    let login = AccountLogin::decode_checked(&pedido.pacote)
        .map_err(|erro| Erro::Frame(format!("AccountLogin: {erro}")))?;
    let esperada = PROTOCOL_VERSION;
    if login.client_version != i32::from(esperada) {
        return Err(Erro::Versao {
            recebida: login.client_version,
            esperada,
        });
    }

    let conta = String::from_utf8_lossy(login.account_name_bytes()).to_string();
    match contas.conferir(&conta, &login.account_password) {
        Ok(registro) => {
            let corpo = wire::corpo_cnf(&registro.login);
            wire::responder_cnf(&mut stream, pedido.key_word, &corpo)?;
            let desfecho = Desfecho::Aceita {
                login: registro.login.clone(),
            };
            manter_sessao(stream);
            Ok(desfecho)
        }
        Err(recusa) => {
            wire::responder_recusa(&mut stream, pedido.key_word)?;
            janela_de_erro(&mut stream);
            Ok(Desfecho::Recusada {
                login: conta,
                motivo: recusa.como_str(),
            })
        }
    }
}

/// Drena o soquete por [`JANELA_DE_ERRO`] sem fechar — o cliente desenha o painel nela.
fn janela_de_erro(stream: &mut TcpStream) {
    let _ = stream.flush();
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let prazo = Instant::now() + JANELA_DE_ERRO;
    let mut lixo = [0u8; 512];
    while Instant::now() < prazo {
        match stream.read(&mut lixo) {
            Ok(0) => break,
            Ok(_) => {}
            Err(erro)
                if matches!(
                    erro.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
    }
}

/// Depois do `CNF` a seleção ainda não é servida: consome os frames até o cliente sair e loga o
/// que chegou. Nenhuma resposta é inventada — o passo 0 termina aqui, por contrato.
fn manter_sessao(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(OCIOSIDADE_SESSAO));
    loop {
        let mut head = [0u8; 12];
        match stream.read_exact(&mut head) {
            Ok(()) => {
                // `Type` vem ofuscado (a ofuscação começa em +4): só o `Size` é legível aqui.
                let size = u16::from_le_bytes([head[0], head[1]]);
                log(
                    "info",
                    "login",
                    &format!("result=tolerado camada=selecao size={size}"),
                );
                let mut resto = vec![0u8; usize::from(size).saturating_sub(12)];
                if !resto.is_empty() && stream.read_exact(&mut resto).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

fn resumo(desfecho: &Desfecho) -> String {
    match desfecho {
        Desfecho::Aceita { login } => format!("result=aceito account={login}"),
        // O texto que o jogador vê é do cliente (registro do `strdef.bin`), não do servidor: o log
        // registra qual é, para não parecer que a frase veio daqui.
        Desfecho::Recusada { login, motivo } => format!(
            "result=recusado account={login} reason={motivo} texto_cliente={}",
            wire::REGISTRO_DA_RECUSA
        ),
    }
}

/// Log estruturado de uma linha, mesmo formato do resto do processo.
fn log(nivel: &str, evento: &str, campos: &str) {
    println!("level={nivel} event={evento} {campos}");
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;

    use wyd_protocol::codec::keyword::encode_in_place;
    use wyd_protocol::wire::header::{Header, HEADER_SIZE};

    fn contas_de_teste() -> Arc<Contas> {
        let hash = contas::hash_de_senha("teste1234").expect("hash");
        Arc::new(Contas::de_texto(&format!("teste01:{hash}\n")).expect("fonte"))
    }

    /// Frame de `_MSG_AccountLogin` como o cliente manda: ofuscado com a `KeyWord` 0.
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
        let cabecalho = Header {
            size: AccountLogin::WIRE_LEN as u16,
            key_word: 0,
            checksum: 0,
            message_type: AccountLogin::OPCODE.wire(),
            id: 1,
            client_tick: 0,
        };
        cabecalho.encode(&mut frame).expect("cabeçalho");
        encode_in_place(&mut frame, 0).expect("ofuscação");
        frame
    }

    /// Sobe o listener numa porta efêmera e devolve o endereço.
    fn subir(contas: Arc<Contas>) -> String {
        let sonda = TcpListener::bind("127.0.0.1:0").expect("porta");
        let endereco = sonda.local_addr().expect("endereço");
        drop(sonda);
        let bind = endereco.to_string();
        let alvo = bind.clone();
        std::thread::spawn(move || {
            let _ = servir(&alvo, contas);
        });
        // Espera o bind: o front do listener já está aceitando quando a porta abre.
        let inicio = Instant::now();
        while TcpStream::connect(&bind).is_err() {
            assert!(
                inicio.elapsed() < Duration::from_secs(5),
                "listener não subiu"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        bind
    }

    /// Manda INITCODE + frame e lê a resposta já desofuscada.
    fn trocar(bind: &str, frame: Vec<u8>) -> (u8, u16, Vec<u8>) {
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
        wyd_protocol::codec::keyword::decode_in_place(&mut pacote).expect("desofusca");
        (
            pacote[2],
            u16::from_le_bytes([pacote[4], pacote[5]]),
            pacote,
        )
    }

    #[test]
    fn senha_errada_recebe_already_playing_header_only() {
        let bind = subir(contas_de_teste());
        let (_, opcode, pacote) = trocar(&bind, frame_login("teste01", "errada1234"));
        assert_eq!(
            opcode,
            wyd_protocol::wire::opcode::Opcode::AlreadyPlaying.wire()
        );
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
        assert_eq!(
            opcode,
            wyd_protocol::wire::opcode::Opcode::CNFAccountLogin.wire()
        );
        assert_eq!(opcode, 0x010a);
        assert_eq!(pacote.len(), HEADER_SIZE + wire::CORPO_CNF);
        assert_eq!(u16::from_le_bytes([pacote[6], pacote[7]]), wire::ID_SELCHAR);
        assert_eq!(&pacote[HEADER_SIZE + 1888..HEADER_SIZE + 1895], b"teste01");
    }

    #[test]
    fn initcode_errado_fecha_sem_resposta() {
        let bind = subir(contas_de_teste());
        let mut stream = TcpStream::connect(&bind).expect("conecta");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("timeout");
        stream.write_all(&[0, 0, 0, 0]).expect("initcode errado");
        let mut resposta = [0u8; 1];
        let lidos = stream.read(&mut resposta).expect("leitura");
        assert_eq!(lidos, 0, "socket fechado sem nenhum byte de resposta");
    }
}
