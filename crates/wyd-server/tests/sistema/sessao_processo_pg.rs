#![cfg(feature = "pg")]

//! Processo real do `wyd-server` + PostgreSQL 17 + cliente CPSock via TCP.
//!
//! Prova o caminho de produção completo que o teste de biblioteca não cobria: sobe o binário
//! com `WYD_DB_URL_GAME`, conecta um cliente TCP, faz o login CPSock, confere a linha em
//! `game.session` e a liberação com `released_reason = 'disconnect'` ao fechar o socket. Também
//! prova que banco indisponível e gravação recusada fecham a conexão sem publicar
//! `CNFAccountLogin`. A sincronização usa as linhas de log do processo e o socket, sem `sleep`.
//!
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, retorna sem rodar; o comando com PostgreSQL
//! descartável é o que prova o fluxo.

use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::PROTOCOL_VERSION;

use super::login_comum::{enviar_login_e_ler_ate_fechar, trocar_e_manter, SENHA};
use super::sessao_pg::{limpar, semear, url_setup, url_wyd_game, Cenario};

struct PastaTemporaria(PathBuf);

impl Drop for PastaTemporaria {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn preparar_contas(login: &str) -> (PastaTemporaria, PathBuf) {
    let dir = std::env::temp_dir().join(format!("wyd-sessao-proc-{}-{login}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp");
    let contas = dir.join("contas.dev");
    let hash = wyd_server::adaptador::saida::arquivo::hash_de_senha(SENHA).expect("hash");
    std::fs::write(&contas, format!("{login}:{hash}\n")).expect("contas");
    (PastaTemporaria(dir), contas)
}

fn porta_fechada() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta efêmera");
    listener.local_addr().expect("endereço").port()
}

struct Processo {
    filho: Child,
    linhas: Receiver<String>,
    stderr: Arc<Mutex<String>>,
    login: String,
    leitor_stdout: Option<JoinHandle<()>>,
    leitor_stderr: Option<JoinHandle<()>>,
}

impl Processo {
    fn subir(contas: &Path, dsn: &str) -> Self {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
        comando
            .env("WYD_SERVER_GROUP_ID", "1")
            .env("WYD_SERVER_CHANNEL", "1")
            .env("WYD_SERVER_HEALTH_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_METRICS_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_GAME_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_CPSOCK_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_ACCOUNTS", contas)
            .env(
                "WYD_SERVER_FEATURES",
                "login,game,metrics,-control,-delivery",
            )
            .env("WYD_DB_URL_GAME", dsn)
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
                    // Drena o pipe até o processo encerrar.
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
        let mut processo = Self {
            filho,
            linhas: rx,
            stderr: buffer_stderr,
            login: String::new(),
            leitor_stdout: Some(leitor_stdout),
            leitor_stderr: Some(leitor_stderr),
        };
        processo.login = processo.esperar_listening();
        processo
    }

    fn stderr(&self) -> String {
        self.stderr
            .lock()
            .map(|texto| texto.clone())
            .unwrap_or_default()
    }

    fn esperar_listening(&self) -> String {
        let linha = self.esperar_linha("result=listening");
        linha
            .split_whitespace()
            .find_map(|token| token.strip_prefix("bind="))
            .map(str::to_owned)
            .unwrap_or_else(|| panic!("linha de escuta sem bind=: {linha}"))
    }

    fn esperar_linha(&self, alvo: &str) -> String {
        let prazo = Instant::now() + Duration::from_secs(20);
        loop {
            let restante = prazo
                .checked_duration_since(Instant::now())
                .unwrap_or_else(|| panic!("processo não emitiu '{alvo}' em 20 s"));
            match self.linhas.recv_timeout(restante) {
                Ok(linha) if linha.contains(alvo) => return linha,
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => panic!(
                    "processo não emitiu '{alvo}' em 20 s; stderr: {}",
                    self.stderr()
                ),
                Err(RecvTimeoutError::Disconnected) => panic!(
                    "processo encerrou antes de '{alvo}'; stderr: {}",
                    self.stderr()
                ),
            }
        }
    }
}

impl Drop for Processo {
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

type LinhaSessao = (i64, i64, i16, i16, i32, bool, Option<String>, Option<i64>);

async fn sessao_por_conta(pool: &PgPool, account_id: i64) -> LinhaSessao {
    sqlx::query_as(
        "SELECT id, account_id, group_id, channel, client_version,
                released_at IS NOT NULL, released_reason, character_id
           FROM game.session
          WHERE account_id = $1
          ORDER BY id DESC
          LIMIT 1",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .expect("linha de game.session")
}

async fn sessoes_vivas(pool: &PgPool, account_id: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM game.session WHERE account_id = $1 AND released_at IS NULL",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .expect("contagem de sessões vivas")
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime de teste")
}

fn abrir_pool(runtime: &tokio::runtime::Runtime, base: &str) -> PgPool {
    runtime.block_on(async {
        PgPoolOptions::new()
            .max_connections(2)
            .connect(base)
            .await
            .expect("conectar como superusuario")
    })
}

fn conferir_conta_e_personagem(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    cenario: &Cenario,
) {
    let (login, personagem) = runtime.block_on(async {
        let login: String = sqlx::query_scalar(
            "SELECT login FROM game.account WHERE id = $1 AND status = 'active'",
        )
        .bind(cenario.account_id)
        .fetch_one(setup)
        .await
        .expect("conta ativa");
        let personagem: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM game.character
              WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
        )
        .bind(cenario.character_id)
        .bind(cenario.account_id)
        .fetch_optional(setup)
        .await
        .expect("personagem da conta");
        (login, personagem)
    });
    assert_eq!(login, cenario.login);
    assert_eq!(personagem, Some(cenario.character_id));
}

#[test]
fn processo_real_persiste_sessao_e_libera_com_disconnect() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_processo_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir(&contas, &url_wyd_game(&base));

    let (aceito, stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(
        aceito.opcode, 0x010a,
        "login real deve emitir CNFAccountLogin"
    );
    assert_eq!(aceito.pacote.len(), HEADER_SIZE + 1996);

    let (id, account_id, group_id, channel, client_version, released, motivo, character_id) =
        runtime.block_on(sessao_por_conta(&setup, cenario.account_id));
    assert_eq!(account_id, cenario.account_id);
    assert_eq!(
        (group_id, channel, client_version),
        (1, 1, i32::from(PROTOCOL_VERSION))
    );
    assert!(!released, "sessão recém-aberta está viva");
    assert!(motivo.is_none());
    assert!(
        character_id.is_none(),
        "passo 0 não escolhe personagem no fio"
    );
    conferir_conta_e_personagem(&runtime, &setup, &cenario);

    drop(stream);
    processo.esperar_linha(&format!("result=aceito account={}", cenario.login));
    let (id_final, _, _, _, _, released, motivo, _) =
        runtime.block_on(sessao_por_conta(&setup, cenario.account_id));
    assert_eq!(id_final, id);
    assert!(released, "release grava released_at");
    assert_eq!(motivo.as_deref(), Some("disconnect"));
    drop(processo);
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_com_gravacao_recusada_nao_publica_cnf() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_processo_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir(&contas, &url_wyd_game(&base));

    let (aceito, stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, 0x010a);
    let resposta = enviar_login_e_ler_ate_fechar(&processo.login, &cenario.login, SENHA);
    assert!(
        resposta.is_empty(),
        "gravação recusada não pode publicar CNF ({} byte(s))",
        resposta.len()
    );
    let linha = processo.esperar_linha("result=encerrada motivo=persistência de sessão");
    assert!(linha.contains("persistência de sessão"), "{linha}");
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        1
    );

    drop(stream);
    processo.esperar_linha(&format!("result=aceito account={}", cenario.login));
    let (_, _, _, _, _, released, motivo, _) =
        runtime.block_on(sessao_por_conta(&setup, cenario.account_id));
    assert!(released);
    assert_eq!(motivo.as_deref(), Some("disconnect"));
    drop(processo);
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_com_banco_indisponivel_nao_publica_cnf() {
    let marca = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    let login = format!(
        "nd{:08x}",
        (marca ^ u64::from(std::process::id())) & 0xffff_ffff
    );
    let (_pasta, contas) = preparar_contas(&login);
    let dsn = format!("postgres://wyd_game:test@127.0.0.1:{}/wyd", porta_fechada());
    let processo = Processo::subir(&contas, &dsn);

    let resposta = enviar_login_e_ler_ate_fechar(&processo.login, &login, SENHA);
    assert!(
        resposta.is_empty(),
        "banco indisponível não pode publicar CNF ({} byte(s))",
        resposta.len()
    );
    let linha = processo.esperar_linha("result=encerrada motivo=persistência de sessão");
    assert!(linha.contains("persistência de sessão"), "{linha}");
}
