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

use wyd_protocol::payload::auth::{AccountLogin, AccountSecure};
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::opcode::Opcode;
use wyd_protocol::PROTOCOL_VERSION;

use contas::{Conta, Contas};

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
        /// O PIN foi conferido nesta sessão.
        pin: bool,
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
        &format!("result=listening bind={bind} fonte=game.account versao={PROTOCOL_VERSION}"),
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
            contas.marcar_login(&registro.login);
            log(
                "info",
                "login",
                &format!(
                    "result=aceito account={} pin={}",
                    registro.login,
                    if registro.pin_hash.is_some() {
                        "exigido"
                    } else {
                        "ausente"
                    }
                ),
            );
            let pin_ok = exigir_pin(&mut stream, contas, &registro)?;
            manter_sessao(stream);
            Ok(Desfecho::Aceita {
                login: registro.login.clone(),
                pin: pin_ok,
            })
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

/// Depois do `CNF`, a conta com PIN espera `_MSG_AccountSecure` antes de qualquer pacote de
/// personagem.
///
/// Aceita devolve `true`; recusa manda `_MSG_AccountSecureFail` (o cliente desenha a mensagem) e
/// encerra. Conta sem PIN segue direto: o cliente 7662 vai para a seleção sem segunda senha.
/// Pacote de personagem antes do PIN é recusado quando a conta exige PIN (nunca aceito em
/// silêncio).
fn exigir_pin(stream: &mut TcpStream, contas: &Contas, conta: &Conta) -> Result<bool, Erro> {
    if conta.pin_hash.is_none() {
        return Ok(false);
    }
    stream.set_read_timeout(Some(PRAZO_HANDSHAKE))?;
    loop {
        let pedido = wire::ler_frame(stream)?;
        match pedido.opcode {
            Some(Opcode::AccountSecure) => {
                let seguro = AccountSecure::decode_checked(&pedido.pacote)
                    .map_err(|erro| Erro::Frame(format!("AccountSecure: {erro}")))?;
                if seguro.change_numeric == 0 {
                    return match contas.conferir_pin(conta, &seguro.numeric_token) {
                        Ok(()) => {
                            wire::responder_pin(stream, pedido.key_word)?;
                            log("info", "login", "result=pin_ok");
                            Ok(true)
                        }
                        Err(falha) => {
                            wire::responder_pin_falha(stream, pedido.key_word)?;
                            log(
                                "info",
                                "login",
                                &format!(
                                    "result=recusado account={} reason={}",
                                    conta.login,
                                    falha.como_str()
                                ),
                            );
                            Ok(false)
                        }
                    };
                }
                // Troca de PIN (change_numeric 1/2) ainda não é servida nesta etapa.
                wire::responder_pin_falha(stream, pedido.key_word)?;
                return Ok(false);
            }
            Some(Opcode::CharacterLogin | Opcode::CreateCharacter | Opcode::DeleteCharacter) => {
                wire::responder_pin_falha(stream, pedido.key_word)?;
                log(
                    "info",
                    "login",
                    &format!("result=recusado account={} reason=pin_ausente", conta.login),
                );
                return Ok(false);
            }
            _ => {
                log("info", "login", "result=tolerado camada=pin");
            }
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
        Desfecho::Aceita { login, pin } => {
            format!("result=aceito account={login} pin_conferido={pin}")
        }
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
