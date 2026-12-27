//! Testes unitários da CLI `wyd-captura`, divididos por área.

mod canal;
mod fechar;
mod sessao;
mod start;

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::sessao::{hash_cliente, json_str, sha256_arquivo};

/// Cliente mínimo com `serverlist.bin`/`sn.bin` reais do formato do launcher.
fn cliente_para_adaptar(dir: &Path) -> PathBuf {
    use wyd_launcher::serverlist::{build, build_sn, Entrada};
    let cliente_dir = dir.join("cliente");
    std::fs::create_dir_all(&cliente_dir).unwrap();
    let bin = build(&[
        Entrada {
            grupo: 1,
            canal: 0,
            endereco: "http://10.0.0.9/serv00.htm".into(),
        },
        Entrada {
            grupo: 1,
            canal: 1,
            endereco: "10.0.0.9".into(),
        },
        Entrada {
            grupo: 2,
            canal: 1,
            endereco: "10.0.0.8".into(),
        },
    ])
    .unwrap();
    std::fs::write(cliente_dir.join("serverlist.bin"), bin).unwrap();
    let mut nomes = std::collections::BTreeMap::new();
    nomes.insert(1usize, "WYD".to_string());
    std::fs::write(
        cliente_dir.join("sn.bin"),
        build_sn(&[1], None, &nomes).unwrap(),
    )
    .unwrap();
    cliente_dir
}

/// Sessão fechável: `WYD.exe` medido, bruto com `END` e `cli-state.json` com o adaptador.
fn sessao_capturada(dir: &Path, cliente_dir: &Path, control: &str) {
    use wyd_server::adaptador::captura::ecap::{wydcap, Cabecalho, Gravador};

    let cliente = dir.join("WYD.exe");
    std::fs::write(&cliente, b"build-7662").unwrap();
    let (sha, tamanho) = hash_cliente(&cliente).unwrap();
    let caminho = dir.join("capture.wydcap");
    let cabecalho = Cabecalho {
        session_id: "s1".into(),
        scenario: "A1".into(),
        started_at_utc: "2026-12-03T00:00:00Z".into(),
        client_path: cliente.display().to_string(),
        client_sha256: sha.clone(),
        client_size: tamanho,
        ecap_version: "0.1.0".into(),
        peer_kind: "A".into(),
        peer_endpoint: "127.0.0.1:9000".into(),
        listen_endpoint: "127.0.0.1:8281".into(),
        operator: "op".into(),
        capture_tool_version: "0.1.0".into(),
    };
    let mut g = Gravador::criar(&caminho, &cabecalho).unwrap();
    g.marca("capture_start").unwrap();
    g.dado(wydcap::DIR_C2S, b"a").unwrap();
    g.dado(wydcap::DIR_S2C, b"b").unwrap();
    g.marca("capture_stop").unwrap();
    g.fim(true, "stop", &sha).unwrap();
    drop(g);
    let estado_json = format!(
        concat!(
            "{{\"capture\":\"{}\",\"client\":\"{}\",\"client_sha256\":\"{}\",",
            "\"control\":\"{}\",\"client_dir\":\"{}\",",
            "\"peer\":\"127.0.0.1:9000\",\"operator\":\"op\",",
            "\"scenario\":\"A1\",\"started_at_utc\":\"2026-12-04T15:00:00Z\",",
            "\"session_id\":\"s1\"}}"
        ),
        json_str(&caminho.display().to_string()),
        json_str(&cliente.display().to_string()),
        sha,
        json_str(control),
        json_str(&cliente_dir.display().to_string())
    );
    std::fs::write(dir.join("cli-state.json"), estado_json).unwrap();
}

fn argumentos(cmd: &Command) -> Vec<String> {
    cmd.get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect()
}

fn valor_de(args: &[String], nome: &str) -> Option<String> {
    let i = args.iter().position(|a| a == nome)?;
    args.get(i + 1).cloned()
}

fn args_da_sessao(dir: &Path, comando: &str) -> Vec<String> {
    vec![
        "wyd-captura".to_string(),
        comando.to_string(),
        "--session-dir".to_string(),
        dir.display().to_string(),
    ]
}

/// Filho que termina sozinho: é o que o `start` vê quando o ECAP fecha por timeout.
fn filho_que_encerra() -> std::process::Child {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "exit 0"])
            .spawn()
            .unwrap()
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("sh")
            .args(["-c", "exit 0"])
            .spawn()
            .unwrap()
    }
}

fn sha_arquivo(caminho: &Path) -> Result<String, String> {
    sha256_arquivo(caminho).map_err(|e| e.to_string())
}
