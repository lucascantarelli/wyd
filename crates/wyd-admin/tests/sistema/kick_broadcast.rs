#![cfg(feature = "pg")]

//! Integração de kick e broadcast (ADM-08) contra PostgreSQL 17.
//!
//! Exige `WYD_ADMIN_TEST_URL` (superusuário, prepara fixtures) e
//! `WYD_DB_URL_ADMIN` (runtime `wyd_admin`). O `wyd-server` é substituído por
//! um servidor TLS 1.3 local com CA efêmera (`rcgen`) e certificado de cliente
//! obrigatório; os cenários usam o [`ClienteControle`] real com destino
//! `https://`, CA e identidade de cliente, provando o ack, a ausência dele, o
//! timeout, o replay e a concorrência sobre o contrato mTLS da `FATIA-002`.

use async_trait::async_trait;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex as AsyncMutex;
use tokio_rustls::TlsAcceptor;
use wyd_admin::adaptadores::entrada::http::autenticacao::ConfigAuth;
use wyd_admin::adaptadores::entrada::http::despacho::avaliar_com_banco_e_controle;
use wyd_admin::adaptadores::saida::wyd_server::cliente_controle::ClienteControle;
use wyd_admin::adaptadores::saida::wyd_server::configuracao::ConfigControle;
use wyd_admin::aplicacao::porta::controle_remoto::ControleRemoto;
use wyd_admin::bootstrap::banco::{Banco, PedidoBroadcast, PedidoKick, ResultadoAcao};
use wyd_admin::dominio::controle::expulsao::CorpoKick;
use wyd_admin::dominio::controle::transmissao::CorpoBroadcast;
use wyd_admin::dominio::controle::transmissao::EscopoBroadcast;
use wyd_admin::dominio::controle::{ErroControle, ErroTransporteControle};
use wyd_admin::dominio::papel::Papel;

use crate::comum::tls::{configuracao_servidor, MaterialTls};

static SERIAL: AsyncMutex<()> = AsyncMutex::const_new(());
const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ";
const ROTA_KICK: &str = "/sessions/{id}/kick";
const ROTA_BROADCAST: &str = "/broadcasts";
const CORPO_KICK: &str = r#"{"note":"manutenção"}"#;
const CORPO_BROADCAST: &str =
    r#"{"message":"Servidor reinicia em 5 minutos","scope":{"group_id":1,"channel":2}}"#;
const TOKEN_CONTROLE: &str = "segredo-de-teste";

#[derive(Debug, Clone, Copy)]
enum Modo {
    Ok(u32),
    Atrasado(u32, u64),
    Falha,
    Timeout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Comando {
    Kick {
        group_id: i16,
        channel: i16,
        session_id: i64,
    },
    Broadcast {
        escopo: EscopoBroadcast,
        message: String,
    },
}

struct EstadoServidor {
    modo: Mutex<Modo>,
    kicks: AtomicUsize,
    broadcasts: AtomicUsize,
    comandos: Mutex<Vec<Comando>>,
}

impl EstadoServidor {
    fn novo(modo: Modo) -> Self {
        Self {
            modo: Mutex::new(modo),
            kicks: AtomicUsize::new(0),
            broadcasts: AtomicUsize::new(0),
            comandos: Mutex::new(Vec::new()),
        }
    }
}

/// Cliente real do admin apontando para um servidor TLS 1.3 com CA efêmera.
struct ControleTls {
    cliente: ClienteControle,
    estado: Arc<EstadoServidor>,
}

impl ControleTls {
    async fn subir(modo: Modo) -> Self {
        let material = MaterialTls::gerar();
        let estado = Arc::new(EstadoServidor::novo(modo));
        let aceitador = TlsAcceptor::from(configuracao_servidor(&material));
        let url_1_1 =
            iniciar_servidor(aceitador.clone(), Arc::clone(&estado), 1, 1, "canal 1:1").await;
        let url_1_2 = iniciar_servidor(aceitador, Arc::clone(&estado), 1, 2, "canal 1:2").await;
        let config =
            ConfigControle::de_texto(&format!("1:1={url_1_1},1:2={url_1_2}"), TOKEN_CONTROLE)
                .expect("destinos https:// validos")
                .com_tls(material.ca, material.client_cert, material.client_key);
        let cliente = ClienteControle::novo(config).expect("cliente mTLS do controle");
        Self { cliente, estado }
    }

    fn definir_modo(&self, modo: Modo) {
        *self.estado.modo.lock().unwrap() = modo;
    }

    fn kicks(&self) -> usize {
        self.estado.kicks.load(Ordering::SeqCst)
    }

    fn broadcasts(&self) -> usize {
        self.estado.broadcasts.load(Ordering::SeqCst)
    }

    fn comandos(&self) -> Vec<Comando> {
        self.estado.comandos.lock().unwrap().clone()
    }
}

#[async_trait]
impl ControleRemoto for ControleTls {
    async fn kick(
        &self,
        group_id: i16,
        channel: i16,
        session_id: i64,
    ) -> Result<u32, ErroTransporteControle> {
        self.cliente.kick(group_id, channel, session_id).await
    }

    async fn broadcast(
        &self,
        escopo: EscopoBroadcast,
        message: &str,
    ) -> Result<u32, ErroTransporteControle> {
        self.cliente.broadcast(escopo, message).await
    }
}

async fn iniciar_servidor(
    aceitador: TlsAcceptor,
    estado: Arc<EstadoServidor>,
    group_id: i16,
    channel: i16,
    rotulo: &'static str,
) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect(rotulo);
    let endereco = listener.local_addr().expect("endereco");
    tokio::spawn(async move {
        loop {
            let Ok((conexao, _)) = listener.accept().await else {
                break;
            };
            let aceitador = aceitador.clone();
            let estado = Arc::clone(&estado);
            tokio::spawn(async move {
                let _ = atender_requisicao(aceitador, conexao, estado, group_id, channel).await;
            });
        }
    });
    format!("https://{endereco}/internal/v1/control")
}

async fn atender_requisicao(
    aceitador: TlsAcceptor,
    conexao: TcpStream,
    estado: Arc<EstadoServidor>,
    group_id: i16,
    channel: i16,
) -> Result<(), ()> {
    let mut socket = tokio::time::timeout(Duration::from_secs(2), aceitador.accept(conexao))
        .await
        .map_err(|_| {})?
        .map_err(|_| {})?;
    let bruto = ler_requisicao(&mut socket).await.map_err(|_| {})?;
    if !registrar_comando(&bruto, &estado, group_id, channel) {
        responder(&mut socket, 400, 0).await;
        return Err(());
    }
    let modo = *estado.modo.lock().unwrap();
    match modo {
        Modo::Ok(n) => responder(&mut socket, 200, n).await,
        Modo::Atrasado(n, ms) => {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            responder(&mut socket, 200, n).await;
        }
        Modo::Falha => responder(&mut socket, 503, 0).await,
        Modo::Timeout => {
            tokio::time::sleep(Duration::from_millis(1700)).await;
            responder(&mut socket, 200, 0).await;
        }
    }
    Ok(())
}

async fn ler_requisicao<S>(socket: &mut S) -> std::io::Result<String>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut dados = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        let n = socket.read(&mut buffer).await?;
        if n == 0 {
            break;
        }
        dados.extend_from_slice(&buffer[..n]);
        if let Some(fim) = dados.windows(4).position(|janela| janela == b"\r\n\r\n") {
            let cabecalhos = String::from_utf8_lossy(&dados[..fim + 4]).to_string();
            let tamanho = cabecalhos
                .lines()
                .find_map(|linha| {
                    let (nome, valor) = linha.split_once(':')?;
                    nome.trim()
                        .eq_ignore_ascii_case("content-length")
                        .then(|| valor.trim().parse::<usize>().ok())
                        .flatten()
                })
                .unwrap_or(0);
            while dados.len() < fim + 4 + tamanho {
                let n = socket.read(&mut buffer).await?;
                if n == 0 {
                    break;
                }
                dados.extend_from_slice(&buffer[..n]);
            }
            break;
        }
    }
    Ok(String::from_utf8_lossy(&dados).into_owned())
}

fn registrar_comando(bruto: &str, estado: &EstadoServidor, group_id: i16, channel: i16) -> bool {
    let (cabecalhos, corpo) = match bruto.split_once("\r\n\r\n") {
        Some(par) => par,
        None => return false,
    };
    let mut linhas = cabecalhos.lines();
    if linhas.next() != Some("POST /internal/v1/control HTTP/1.1") {
        return false;
    }
    let autorizado = linhas.any(|linha| {
        let Some((nome, valor)) = linha.split_once(':') else {
            return false;
        };
        nome.trim().eq_ignore_ascii_case("authorization")
            && valor.trim() == format!("Bearer {TOKEN_CONTROLE}")
    });
    if !autorizado {
        return false;
    }
    let Ok(valor) = serde_json::from_str::<serde_json::Value>(corpo) else {
        return false;
    };
    match valor.get("action").and_then(serde_json::Value::as_str) {
        Some("kick") => {
            let Some(session_id) = valor.get("session_id").and_then(serde_json::Value::as_i64)
            else {
                return false;
            };
            estado.kicks.fetch_add(1, Ordering::SeqCst);
            estado.comandos.lock().unwrap().push(Comando::Kick {
                group_id,
                channel,
                session_id,
            });
            true
        }
        Some("broadcast") => {
            let Some(message) = valor.get("message").and_then(serde_json::Value::as_str) else {
                return false;
            };
            let Some(scope) = valor.get("scope") else {
                return false;
            };
            let escopo = if scope.get("all").and_then(serde_json::Value::as_bool) == Some(true) {
                EscopoBroadcast::Todos
            } else {
                let Some(grupo_corpo) = scope
                    .get("group_id")
                    .and_then(serde_json::Value::as_i64)
                    .and_then(|valor| i16::try_from(valor).ok())
                else {
                    return false;
                };
                let Some(canal_corpo) = scope
                    .get("channel")
                    .and_then(serde_json::Value::as_i64)
                    .and_then(|valor| i16::try_from(valor).ok())
                else {
                    return false;
                };
                if grupo_corpo != group_id || canal_corpo != channel {
                    return false;
                }
                EscopoBroadcast::Canal {
                    group_id: grupo_corpo,
                    channel: canal_corpo,
                }
            };
            estado.broadcasts.fetch_add(1, Ordering::SeqCst);
            estado.comandos.lock().unwrap().push(Comando::Broadcast {
                escopo,
                message: message.to_string(),
            });
            true
        }
        _ => false,
    }
}

async fn responder<S>(socket: &mut S, status: u16, entregues: u32)
where
    S: AsyncWrite + Unpin,
{
    let razao = match status {
        200 => "OK",
        503 => "Service Unavailable",
        _ => "Bad Request",
    };
    let corpo = if status == 200 {
        format!("{{\"delivered_to\":{entregues}}}")
    } else {
        String::from("{\"erro\":\"falha\"}")
    };
    let resposta = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = socket.write_all(resposta.as_bytes()).await;
    let _ = socket.flush().await;
}

struct Cenario {
    setup: PgPool,
    banco: Banco,
    staff: i64,
    sessao: i64,
}

fn url_setup() -> String {
    std::env::var("WYD_ADMIN_TEST_URL")
        .expect("WYD_ADMIN_TEST_URL (superusuario) precisa estar definida para o alvo pg")
}

fn url_runtime() -> String {
    std::env::var("WYD_DB_URL_ADMIN")
        .expect("WYD_DB_URL_ADMIN (wyd_admin) precisa estar definida para o alvo pg")
}

async fn preparar() -> Cenario {
    let setup = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url_setup())
        .await
        .expect("conectar como superusuario");
    sqlx::query(
        "TRUNCATE game.session, game.server_channel, ops.audit_log,
                  ops.idempotency_record, game.account, portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(&setup)
    .await
    .expect("limpar fixtures");

    let staff: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('staff-controle@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar staff");
    let conta: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, 'jogador-controle', $2) RETURNING id",
    )
    .bind(staff)
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar conta");
    sqlx::query(
        "INSERT INTO game.server_channel
               (group_id, channel, host, max_players, maintenance, role)
         VALUES (1, 1, '127.0.0.1', 1000, false, 'normal'),
                (1, 2, '127.0.0.1', 1000, false, 'normal')",
    )
    .execute(&setup)
    .await
    .expect("criar canais");
    let sessao: i64 = sqlx::query_scalar(
        "INSERT INTO game.session (account_id, group_id, channel, client_version)
         VALUES ($1, 1, 1, 1) RETURNING id",
    )
    .bind(conta)
    .fetch_one(&setup)
    .await
    .expect("criar sessão");

    let banco = Banco::conectar(&url_runtime())
        .await
        .expect("conectar como wyd_admin");
    Cenario {
        setup,
        banco,
        staff,
        sessao,
    }
}

fn pedido_kick(session_id: i64, staff: i64, chave: &str) -> PedidoKick {
    PedidoKick {
        session_id,
        staff_person_id: staff,
        trace_id: "trace-kick".to_string(),
        chave: chave.to_string(),
        corpo_json: CORPO_KICK.to_string(),
        corpo: CorpoKick::de_json(CORPO_KICK).expect("corpo de kick"),
    }
}

fn pedido_broadcast(staff: i64, chave: &str, corpo: &str) -> PedidoBroadcast {
    PedidoBroadcast {
        staff_person_id: staff,
        trace_id: "trace-broadcast".to_string(),
        chave: chave.to_string(),
        corpo_json: corpo.to_string(),
        corpo: CorpoBroadcast::de_json(corpo).expect("corpo de broadcast"),
    }
}

async fn contar(pool: &PgPool, consulta: &'static str) -> i64 {
    sqlx::query_scalar(consulta)
        .fetch_one(pool)
        .await
        .expect("contar linhas")
}

async fn estado_idempotencia(pool: &PgPool, rota: &str, chave: &str) -> Option<String> {
    sqlx::query_scalar(
        "SELECT state FROM ops.idempotency_record
         WHERE caller = 'portal' AND method = 'POST' AND route = $1 AND key = $2",
    )
    .bind(rota)
    .bind(chave)
    .fetch_optional(pool)
    .await
    .expect("estado da chave")
}

async fn liberacao(pool: &PgPool, sessao: i64) -> (Option<String>, Option<String>) {
    sqlx::query_as(
        "SELECT to_char(released_at AT TIME ZONE 'UTC',
                        'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                released_reason
           FROM game.session WHERE id = $1",
    )
    .bind(sessao)
    .fetch_one(pool)
    .await
    .expect("estado da sessão")
}

fn requisicao(metodo_rota: &str, corpo: &str, staff: i64, chave: &str, token: &str) -> String {
    format!(
        "{metodo_rota} HTTP/1.1\r\n\
         Authorization: Bearer {token}\r\n\
         X-Trace-Id: trace-controle-http\r\n\
         X-Staff-Person-Id: {staff}\r\n\
         Idempotency-Key: {chave}\r\n\
         Content-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    )
}

#[tokio::test]
async fn kick_sem_ack_nao_grava_nada() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Falha).await;

    let erro = c
        .banco
        .expulsar_sessao(
            &fake,
            &pedido_kick(c.sessao, c.staff, "chave-kick-teste-0001"),
        )
        .await
        .unwrap_err();
    assert_eq!(erro, ErroControle::ServidorIndisponivel);
    assert_eq!(liberacao(&c.setup, c.sessao).await, (None, None));
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_KICK, "chave-kick-teste-0001").await,
        None,
        "sem ack a chave não pode ficar publicada"
    );

    fake.definir_modo(Modo::Timeout);
    let erro = c
        .banco
        .expulsar_sessao(
            &fake,
            &pedido_kick(c.sessao, c.staff, "chave-kick-teste-0002"),
        )
        .await
        .unwrap_err();
    assert_eq!(erro, ErroControle::ServidorTimeout);
    assert_eq!(liberacao(&c.setup, c.sessao).await, (None, None));
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_KICK, "chave-kick-teste-0002").await,
        None
    );
    assert_eq!(fake.kicks(), 2, "o dublê prova as duas tentativas de envio");
}

#[tokio::test]
async fn kick_com_ack_grava_liberacao_e_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Ok(1)).await;

    let resposta = c
        .banco
        .expulsar_sessao(
            &fake,
            &pedido_kick(c.sessao, c.staff, "chave-kick-teste-0003"),
        )
        .await
        .expect("kick");
    let ResultadoAcao::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert_eq!(resposta.session_id, c.sessao);
    assert!(!resposta.released_at.is_empty());
    assert_eq!(resposta.audit_id, 1);

    let (liberado, motivo) = liberacao(&c.setup, c.sessao).await;
    assert_eq!(liberado.as_deref(), Some(resposta.released_at.as_str()));
    assert_eq!(motivo.as_deref(), Some("admin"));
    assert_eq!(
        fake.comandos(),
        vec![Comando::Kick {
            group_id: 1,
            channel: 1,
            session_id: c.sessao
        }]
    );

    let (actor_kind, actor_id, action, target, detail): (
        String,
        Option<i64>,
        String,
        String,
        String,
    ) = sqlx::query_as(
        "SELECT actor_kind, actor_id, action, target, detail
           FROM ops.audit_log ORDER BY id",
    )
    .fetch_one(&c.setup)
    .await
    .unwrap();
    assert_eq!(actor_kind, "person");
    assert_eq!(actor_id, Some(c.staff));
    assert_eq!(action, "admin.session.kick");
    assert_eq!(target, format!("session:{}", c.sessao));
    let detalhe: serde_json::Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(detalhe["group_id"], 1);
    assert_eq!(detalhe["channel"], 1);
    assert_eq!(detalhe["released_at"], resposta.released_at);
    assert_eq!(detalhe["trace_id"], "trace-kick");
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_KICK, "chave-kick-teste-0003")
            .await
            .as_deref(),
        Some("completed")
    );
}

#[tokio::test]
async fn kick_de_sessao_ausente_e_404_sem_chamar_controle() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Ok(1)).await;

    let erro = c
        .banco
        .expulsar_sessao(&fake, &pedido_kick(9999, c.staff, "chave-kick-teste-0004"))
        .await
        .unwrap_err();
    assert_eq!(erro, ErroControle::SessaoNaoEncontrada);
    assert_eq!(fake.kicks(), 0);
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_KICK, "chave-kick-teste-0004")
            .await
            .as_deref(),
        Some("failed")
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn kick_de_sessao_ja_liberada_e_409_sem_chamar_controle() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    sqlx::query(
        "UPDATE game.session
            SET released_at = now(), released_reason = 'disconnect'
          WHERE id = $1",
    )
    .bind(c.sessao)
    .execute(&c.setup)
    .await
    .unwrap();
    let fake = ControleTls::subir(Modo::Ok(1)).await;

    let erro = c
        .banco
        .expulsar_sessao(
            &fake,
            &pedido_kick(c.sessao, c.staff, "chave-kick-teste-0005"),
        )
        .await
        .unwrap_err();
    assert_eq!(erro, ErroControle::SessaoNaoViva);
    assert_eq!(fake.kicks(), 0);
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_KICK, "chave-kick-teste-0005")
            .await
            .as_deref(),
        Some("failed")
    );
}

#[tokio::test]
async fn kick_http_exige_moderador_e_replay_nao_reenvia() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Ok(1)).await;
    let config = ConfigAuth::com_token("moderator-token", Papel::Moderator);
    let req = requisicao(
        &format!("POST /sessions/{}/kick", c.sessao),
        CORPO_KICK,
        c.staff,
        "chave-kick-teste-0006",
        "moderator-token",
    );

    let primeira = avaliar_com_banco_e_controle(&req, &c.banco, &config, &fake).await;
    assert_eq!(primeira.status, 200);
    let original: serde_json::Value = serde_json::from_str(&primeira.corpo).unwrap();
    let segunda = avaliar_com_banco_e_controle(&req, &c.banco, &config, &fake).await;
    assert_eq!(segunda.status, 200);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&segunda.corpo).unwrap(),
        serde_json::from_str::<serde_json::Value>(&primeira.corpo).unwrap()
    );
    assert_eq!(
        segunda
            .cabecalhos
            .iter()
            .find(|(nome, _)| nome == "Idempotency-Replayed"),
        Some(&("Idempotency-Replayed".to_string(), "true".to_string()))
    );
    assert_eq!(fake.kicks(), 1, "replay não pode reenviar o comando");
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );

    let negado = avaliar_com_banco_e_controle(
        &req.replace("chave-kick-teste-0006", "chave-kick-teste-0007")
            .replace("Bearer moderator-token", "Bearer member-token"),
        &c.banco,
        &ConfigAuth::com_token("member-token", Papel::Member),
        &fake,
    )
    .await;
    assert_eq!(negado.status, 403);
    assert_eq!(fake.kicks(), 1);

    let sem_staff = requisicao(
        &format!("POST /sessions/{}/kick", c.sessao),
        CORPO_KICK,
        c.staff,
        "chave-kick-teste-0008",
        "moderator-token",
    )
    .replace(&format!("X-Staff-Person-Id: {}\r\n", c.staff), "");
    let invalido = avaliar_com_banco_e_controle(&sem_staff, &c.banco, &config, &fake).await;
    assert_eq!(invalido.status, 400);
    assert_eq!(fake.kicks(), 1);
    assert_eq!(original["audit_id"], 1);
}

#[tokio::test]
async fn kick_concorrente_com_mesma_chave_executa_uma_vez() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Atrasado(1, 150)).await;
    let pedido = pedido_kick(c.sessao, c.staff, "chave-kick-teste-0009");

    let (a, b) = tokio::join!(
        c.banco.expulsar_sessao(&fake, &pedido),
        c.banco.expulsar_sessao(&fake, &pedido)
    );
    let executadas = usize::from(matches!(&a, Ok(ResultadoAcao::Executada(_))))
        + usize::from(matches!(&b, Ok(ResultadoAcao::Executada(_))));
    let replays = usize::from(matches!(&a, Ok(ResultadoAcao::Replay { .. })))
        + usize::from(matches!(&b, Ok(ResultadoAcao::Replay { .. })));
    assert_eq!(executadas, 1);
    assert_eq!(replays, 1);
    assert_eq!(fake.kicks(), 1, "a chave deve serializar o envio");
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
}

#[tokio::test]
async fn kick_concorrente_com_chaves_diferentes_deixa_uma_vencer() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Atrasado(1, 150)).await;
    let a = pedido_kick(c.sessao, c.staff, "chave-kick-teste-0010");
    let b = pedido_kick(c.sessao, c.staff, "chave-kick-teste-0011");

    let (ra, rb) = tokio::join!(
        c.banco.expulsar_sessao(&fake, &a),
        c.banco.expulsar_sessao(&fake, &b)
    );
    let vencedores = usize::from(matches!(&ra, Ok(ResultadoAcao::Executada(_))))
        + usize::from(matches!(&rb, Ok(ResultadoAcao::Executada(_))));
    assert_eq!(vencedores, 1);
    assert_eq!(fake.kicks(), 1, "a linha travada evita segundo envio");
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    let (liberado, _) = liberacao(&c.setup, c.sessao).await;
    assert!(liberado.is_some());
}

#[tokio::test]
async fn broadcast_com_ack_audita_e_nao_escreve_tabela_de_jogo() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Ok(2)).await;
    let sessões = contar(&c.setup, "SELECT count(*) FROM game.session").await;
    let canais = contar(&c.setup, "SELECT count(*) FROM game.server_channel").await;

    let resposta = c
        .banco
        .publicar_broadcast(
            &fake,
            &pedido_broadcast(c.staff, "chave-broadcast-0001", CORPO_BROADCAST),
        )
        .await
        .expect("broadcast");
    let ResultadoAcao::Executada(resposta) = resposta else {
        panic!("primeira chamada deve executar");
    };
    assert_eq!(resposta.delivered_to, 2);
    assert_eq!(resposta.audit_id, 1);
    assert_eq!(
        fake.comandos(),
        vec![Comando::Broadcast {
            escopo: EscopoBroadcast::Canal {
                group_id: 1,
                channel: 2,
            },
            message: "Servidor reinicia em 5 minutos".to_string(),
        }]
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.session").await,
        sessões
    );
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM game.server_channel").await,
        canais
    );

    let (action, target, detail): (String, String, String) =
        sqlx::query_as("SELECT action, target, detail FROM ops.audit_log ORDER BY id")
            .fetch_one(&c.setup)
            .await
            .unwrap();
    assert_eq!(action, "admin.broadcast");
    assert_eq!(target, "channel:1:2");
    let detalhe: serde_json::Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(detalhe["delivered_to"], 2);
    assert_eq!(
        detalhe["message_length"],
        "Servidor reinicia em 5 minutos".chars().count()
    );
    assert_eq!(detalhe["scope"]["group_id"], 1);
    assert_eq!(detalhe["scope"]["channel"], 2);
    assert!(
        !detail.contains("Servidor reinicia"),
        "a mensagem não é persistida na auditoria"
    );
}

#[tokio::test]
async fn broadcast_sem_ack_nao_audita() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Falha).await;

    let erro = c
        .banco
        .publicar_broadcast(
            &fake,
            &pedido_broadcast(c.staff, "chave-broadcast-0002", CORPO_BROADCAST),
        )
        .await
        .unwrap_err();
    assert_eq!(erro, ErroControle::ServidorIndisponivel);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_BROADCAST, "chave-broadcast-0002").await,
        None
    );

    fake.definir_modo(Modo::Timeout);
    let erro = c
        .banco
        .publicar_broadcast(
            &fake,
            &pedido_broadcast(c.staff, "chave-broadcast-0003", CORPO_BROADCAST),
        )
        .await
        .unwrap_err();
    assert_eq!(erro, ErroControle::ServidorTimeout);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_BROADCAST, "chave-broadcast-0003").await,
        None
    );
}

#[tokio::test]
async fn broadcast_replay_nao_reenvia_nem_duplica_auditoria() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Ok(3)).await;
    let pedido = pedido_broadcast(c.staff, "chave-broadcast-0004", CORPO_BROADCAST);

    let primeira = c
        .banco
        .publicar_broadcast(&fake, &pedido)
        .await
        .expect("primeira");
    let ResultadoAcao::Executada(original) = primeira else {
        panic!("primeira deve executar");
    };
    let replay = c
        .banco
        .publicar_broadcast(&fake, &pedido)
        .await
        .expect("replay");
    let ResultadoAcao::Replay { status, corpo } = replay else {
        panic!("segunda deve ser replay");
    };
    assert_eq!(status, 200);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&corpo).unwrap(),
        serde_json::from_str::<serde_json::Value>(&original.para_json()).unwrap()
    );
    assert_eq!(fake.broadcasts(), 1);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        1
    );
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_BROADCAST, "chave-broadcast-0004")
            .await
            .as_deref(),
        Some("completed")
    );
}

#[tokio::test]
async fn broadcast_http_recusa_escopo_ou_mensagem_invalidos_sem_chamar_controle() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Ok(1)).await;
    let config = ConfigAuth::com_token("moderator-token", Papel::Moderator);

    for (corpo, chave) in [
        (
            r#"{"message":"","scope":{"all":true}}"#,
            "chave-broadcast-0005",
        ),
        (
            r#"{"message":"x","scope":{"group_id":10,"channel":1}}"#,
            "chave-broadcast-0006",
        ),
        (
            r#"{"message":"x","scope":{"all":true,"group_id":1,"channel":1}}"#,
            "chave-broadcast-0007",
        ),
    ] {
        let req = requisicao("POST /broadcasts", corpo, c.staff, chave, "moderator-token");
        let resposta = avaliar_com_banco_e_controle(&req, &c.banco, &config, &fake).await;
        assert_eq!(resposta.status, 422, "{corpo}");
        assert_eq!(
            estado_idempotencia(&c.setup, ROTA_BROADCAST, chave).await,
            None
        );
    }
    assert_eq!(fake.broadcasts(), 0);
    assert_eq!(
        contar(&c.setup, "SELECT count(*) FROM ops.audit_log").await,
        0
    );
}

#[tokio::test]
async fn broadcast_http_exige_moderador_e_grava_a_rota() {
    let _serial = SERIAL.lock().await;
    let c = preparar().await;
    let fake = ControleTls::subir(Modo::Ok(4)).await;
    let config = ConfigAuth::com_token("moderator-token", Papel::Moderator);
    let req = requisicao(
        "POST /broadcasts",
        CORPO_BROADCAST,
        c.staff,
        "chave-broadcast-0008",
        "moderator-token",
    );

    let negado = avaliar_com_banco_e_controle(
        &req.replace("Bearer moderator-token", "Bearer member-token"),
        &c.banco,
        &ConfigAuth::com_token("member-token", Papel::Member),
        &fake,
    )
    .await;
    assert_eq!(negado.status, 403);
    assert_eq!(fake.broadcasts(), 0);

    let resposta = avaliar_com_banco_e_controle(&req, &c.banco, &config, &fake).await;
    assert_eq!(resposta.status, 200);
    let corpo: serde_json::Value = serde_json::from_str(&resposta.corpo).unwrap();
    assert_eq!(corpo["delivered_to"], 4);
    assert_eq!(corpo["audit_id"], 1);
    assert_eq!(fake.broadcasts(), 1);
    assert_eq!(
        estado_idempotencia(&c.setup, ROTA_BROADCAST, "chave-broadcast-0008")
            .await
            .as_deref(),
        Some("completed")
    );
}
