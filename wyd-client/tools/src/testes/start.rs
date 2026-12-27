use super::*;
use crate::adapters;
use crate::fechar::{restaurar, verificar};
use crate::sessao::{hash_cliente, json_str};
use crate::start::iniciar;

#[test]
fn start_exige_raiz_e_ecap_antes_de_tocar_em_processo() {
    let sem_raiz = vec!["wyd-captura".to_string(), "start".to_string()];
    let erro = iniciar(&sem_raiz).unwrap_err();
    assert!(erro.contains("--capture-root"), "erro: {erro}");

    let sem_ecap = vec![
        "wyd-captura".to_string(),
        "start".to_string(),
        "--capture-root".to_string(),
        std::env::temp_dir().display().to_string(),
    ];
    let erro = iniciar(&sem_ecap).unwrap_err();
    assert!(erro.contains("--ecap"), "erro: {erro}");
}

#[test]
fn start_recusa_captura_existente_e_cliente_ausente() {
    let raiz = std::env::temp_dir().join(format!("wyd-captura-start-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    std::fs::create_dir_all(raiz.join("sessao")).unwrap();

    let args = vec![
        "wyd-captura".to_string(),
        "start".to_string(),
        "--capture-root".to_string(),
        raiz.display().to_string(),
        "--ecap".to_string(),
        "/bin/ecap".to_string(),
    ];
    let erro = iniciar(&args).unwrap_err();
    assert!(erro.contains("--client é obrigatório"), "erro: {erro}");

    std::fs::write(raiz.join("sessao/capture.wydcap"), b"antigo").unwrap();
    let erro = iniciar(&args).unwrap_err();
    assert!(erro.contains("já existe captura"), "erro: {erro}");
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn start_recusa_client_dir_ja_adaptado_ou_compartilhado_entre_sessoes() {
    let raiz = std::env::temp_dir().join(format!("wyd-captura-clientdir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    std::fs::create_dir_all(&raiz).unwrap();
    let cliente_dir = cliente_para_adaptar(&raiz);
    let cliente = cliente_dir.join("WYD.exe");
    std::fs::write(&cliente, b"build-7662").unwrap();
    let base = |sessao: &str| {
        vec![
            "wyd-captura".to_string(),
            "start".to_string(),
            "--capture-root".to_string(),
            raiz.display().to_string(),
            "--session-id".to_string(),
            sessao.to_string(),
            "--client".to_string(),
            cliente.display().to_string(),
            "--client-dir".to_string(),
            cliente_dir.display().to_string(),
            "--adapter".to_string(),
            adapters::ADAPTADOR.to_string(),
            "--peer".to_string(),
            "127.0.0.1:9".to_string(),
            "--ecap".to_string(),
            "nao-existe".to_string(),
        ]
    };

    let sessao_aberta = raiz.join("s1");
    std::fs::create_dir_all(&sessao_aberta).unwrap();
    std::fs::write(
        sessao_aberta.join("cli-state.json"),
        format!(
            "{{\"session_id\":\"s1\",\"client_dir\":\"{}\"}}",
            json_str(&cliente_dir.display().to_string())
        ),
    )
    .unwrap();
    let erro = iniciar(&base("s2")).unwrap_err();
    assert!(
        erro.contains("compartilhado entre duas sessões"),
        "erro: {erro}"
    );

    adapters::preparar(&cliente_dir, &raiz.join("originais"), "127.0.0.1").unwrap();
    let erro = iniciar(&base("s3")).unwrap_err();
    assert!(erro.contains("já adaptado"), "erro: {erro}");
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn start_recusa_adaptador_desconhecido_e_listen_fora_do_padrao() {
    let raiz = std::env::temp_dir().join(format!("wyd-captura-adapter-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    std::fs::create_dir_all(&raiz).unwrap();
    let cliente = raiz.join("WYD.exe");
    std::fs::write(&cliente, b"build-7662").unwrap();
    let base = vec![
        "wyd-captura".to_string(),
        "start".to_string(),
        "--capture-root".to_string(),
        raiz.display().to_string(),
        "--ecap".to_string(),
        "/bin/ecap".to_string(),
        "--client".to_string(),
        cliente.display().to_string(),
    ];

    let mut desconhecido = base.clone();
    desconhecido.push("--adapter".to_string());
    desconhecido.push("outro".to_string());
    let erro = iniciar(&desconhecido).unwrap_err();
    assert!(erro.contains("adaptador desconhecido"), "erro: {erro}");

    let mut porta_errada = base.clone();
    porta_errada.push("--adapter".to_string());
    porta_errada.push(adapters::ADAPTADOR.to_string());
    porta_errada.push("--listen".to_string());
    porta_errada.push("127.0.0.1:9999".to_string());
    let erro = iniciar(&porta_errada).unwrap_err();
    assert!(erro.contains("8281"), "erro: {erro}");
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn verify_aceita_bruto_completo_e_reprova_arquivo_ausente() {
    let dir = std::env::temp_dir().join(format!("wyd-captura-verify-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cliente = dir.join("WYD.exe");
    std::fs::write(&cliente, b"build-7662").unwrap();
    let (sha, tamanho) = hash_cliente(&cliente).unwrap();
    let caminho = dir.join("capture.wydcap");
    {
        use wyd_server::adaptador::captura::ecap::{Cabecalho, Gravador};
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
        g.marca("capture_stop").unwrap();
        g.fim(true, "stop", &sha).unwrap();
    }

    let args = vec![
        "wyd-captura".to_string(),
        "verify".to_string(),
        "--capture".to_string(),
        caminho.display().to_string(),
    ];
    assert!(verificar(&args).unwrap());

    let ausente = vec![
        "wyd-captura".to_string(),
        "verify".to_string(),
        "--capture".to_string(),
        dir.join("nao-existe.wydcap").display().to_string(),
    ];
    assert!(!verificar(&ausente).unwrap());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn restore_recusa_sessao_sem_adaptador() {
    let dir = std::env::temp_dir().join(format!("wyd-captura-restore-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("cli-state.json"),
        "{\"session_id\":\"s1\",\"capture\":\"/cap/capture.wydcap\"}",
    )
    .unwrap();

    let erro = restaurar(&args_da_sessao(&dir, "restore")).unwrap_err();
    assert!(erro.contains("sem adaptador"), "erro: {erro}");
    let _ = std::fs::remove_dir_all(&dir);
}
