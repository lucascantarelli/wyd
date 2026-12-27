//! Sobe o `wyd-peer-a1` junto do `start` e lê a porta efêmera do `ready`.
//!
//! O operador não abre outra janela nem copia porta: sem `--peer`, o `start` procura o binário do
//! peer (flag `--peer-bin`, `WYD_PEER_BIN` ou o irmão do `--ecap`), sobe com `--listen
//! 127.0.0.1:0` e usa o endereço publicado. Com `--peer`, nada é iniciado — o override continua
//! valendo para um peer já em execução.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Nome do binário do peer, ao lado do `ECAP`.
pub const BIN: &str = "wyd-peer-a1";
/// Variável de ambiente que aponta o binário do peer.
pub const ENV_BIN: &str = "WYD_PEER_BIN";
/// Máximo de linhas lidas do peer antes de desistir do `ready`.
const MAX_LINHAS: usize = 20;

/// Peer iniciado pelo `start`: endereço efetivo e processo filho.
#[derive(Debug)]
pub struct PeerFilho {
    /// Endereço `127.0.0.1:<porta>` publicado no `ready`.
    pub listen: String,
    /// Processo do peer; o `start` o deixa vivo e registra o PID.
    pub child: Child,
}

/// Binário do peer ao lado do `ECAP` (`wyd-capture-endpoint[.exe]` → `wyd-peer-a1[.exe]`).
pub fn binario_ao_lado(ecap: &Path) -> PathBuf {
    let exe = ecap
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("exe"));
    let nome = if exe {
        format!("{BIN}.exe")
    } else {
        BIN.to_string()
    };
    match ecap.parent() {
        Some(dir) => dir.join(nome),
        None => PathBuf::from(nome),
    }
}

/// Sobe o peer em porta efêmera e devolve o endereço lido do `ready`.
pub fn subir(programa: &Path) -> Result<PeerFilho, String> {
    let mut filho = Command::new(programa)
        .arg("--listen")
        .arg("127.0.0.1:0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("{}: {e}", programa.display()))?;
    let stdout = match filho.stdout.take() {
        Some(s) => s,
        None => {
            let _ = filho.kill();
            return Err("peer sem stdout".into());
        }
    };
    let mut leitor = BufReader::new(stdout);
    match ler_pronto(&mut leitor) {
        Ok(listen) => Ok(PeerFilho {
            listen,
            child: filho,
        }),
        Err(e) => {
            let _ = filho.kill();
            Err(format!("{}: {e}", programa.display()))
        }
    }
}

/// Encerra o peer iniciado pelo `start`, pelo PID registrado em `cli-state.json`.
///
/// O `ECAP` fecha a sessão antes, mas o fim do socket nem sempre chega ao peer como EOF (metade de
/// fechamento pode ficar pendente); sem isto, o peer ficaria até a ociosidade de 120 s.
pub fn encerrar(pid: u32) {
    if pid == 0 {
        return;
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill")
            .arg(pid.to_string())
            .stderr(Stdio::null())
            .status();
    }
}

/// Lê linhas até achar o `ready` do peer e devolve o campo `peer`.
fn ler_pronto(leitor: &mut impl BufRead) -> Result<String, String> {
    let mut linha = String::new();
    for _ in 0..MAX_LINHAS {
        linha.clear();
        let n = leitor.read_line(&mut linha).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("peer encerrou sem `ready`".into());
        }
        if linha.contains("\"ready\"") {
            let pares = crate::sessao::estado_de_linha(&linha);
            return crate::sessao::campo(&pares, "peer")
                .filter(|p| !p.is_empty())
                .ok_or_else(|| format!("ready do peer sem `peer`: {}", linha.trim_end()));
        }
    }
    Err(format!("peer não publicou `ready` em {MAX_LINHAS} linhas"))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Cursor;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp(nome: &str) -> PathBuf {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("wyd-peer-process-{nome}-{n}"))
    }

    /// Compila um peer falso de verdade com `rustc`: publica `ready` e fica vivo.
    fn compilar_peer_falso(dir: &Path) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let fonte = dir.join("peer_falso.rs");
        std::fs::write(
            &fonte,
            r#"
fn main() {
    println!("{{\"event\":\"ready\",\"mode\":\"capture\",\"peer\":\"127.0.0.1:45678\",\"hypothesis\":\"H\"}}");
    std::thread::sleep(std::time::Duration::from_secs(30));
}
"#,
        )
        .unwrap();
        let saida = dir.join(if cfg!(windows) {
            "peer_falso.exe"
        } else {
            "peer_falso"
        });
        let status = Command::new("rustc")
            .arg("--edition")
            .arg("2021")
            .arg("-o")
            .arg(&saida)
            .arg(&fonte)
            .status()
            .expect("rustc para o peer falso");
        assert!(status.success(), "rustc falhou ao compilar o peer falso");
        saida
    }

    #[test]
    fn sobe_o_peer_e_le_a_porta_do_ready() {
        let dir = temp("sobe");
        let bin = compilar_peer_falso(&dir);

        let mut peer = subir(&bin).unwrap();
        assert_eq!(peer.listen, "127.0.0.1:45678");
        assert!(peer.child.id() > 0);

        let _ = peer.child.kill();
        let _ = peer.child.wait();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn encerrar_derruba_o_peer_pelo_pid() {
        let dir = temp("encerra");
        let bin = compilar_peer_falso(&dir);
        let mut peer = subir(&bin).unwrap();
        let pid = peer.child.id();

        encerrar(pid);
        let mut saiu = None;
        for _ in 0..50 {
            saiu = peer.child.try_wait().unwrap();
            if saiu.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(
            saiu.is_some(),
            "peer {pid} continuou vivo depois de encerrar"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ready_sem_peer_e_erro_explicito() {
        let mut leitor = Cursor::new(b"{\"event\":\"ready\"}\n");
        let erro = ler_pronto(&mut leitor).unwrap_err();
        assert!(erro.contains("sem `peer`"), "{erro}");

        let mut vazio = Cursor::new(b"");
        assert!(ler_pronto(&mut vazio).is_err());
    }

    #[test]
    fn binario_ao_lado_acompanha_o_ecap() {
        // Caminho construído pela própria plataforma: o teste mede a troca do nome,
        // não a sintaxe de drive/barra de um SO específico.
        let base = std::env::temp_dir().join("wyd-captura-peer");
        assert_eq!(
            binario_ao_lado(&base.join("wyd-capture-endpoint.exe")),
            base.join("wyd-peer-a1.exe")
        );
        assert_eq!(
            binario_ao_lado(&base.join("wyd-capture-endpoint")),
            base.join("wyd-peer-a1")
        );
    }

    #[test]
    fn peer_que_nao_sobe_e_erro_com_caminho() {
        let erro = subir(Path::new("nao-existe-peer-a1")).unwrap_err();
        assert!(erro.contains("nao-existe-peer-a1"), "{erro}");
    }
}
