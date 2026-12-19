//! `start` num diretório de sessão que já tem `capture.wydcap` falha sem tocar no arquivo.

use std::process::Command;

#[test]
fn segundo_start_recusa_sobrescrever_a_captura() {
    let raiz = std::env::temp_dir().join(format!("wyd-captura-duplicado-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    let captura = raiz.join("s1").join("capture.wydcap");
    std::fs::create_dir_all(captura.parent().unwrap()).unwrap();
    let original = b"WYDCAP01\x01\x00\x02\x00{}";
    std::fs::write(&captura, original).unwrap();

    let saida = Command::new(env!("CARGO_BIN_EXE_wyd-captura"))
        .arg("start")
        .arg("--capture-root")
        .arg(&raiz)
        .arg("--session-id")
        .arg("s1")
        .arg("--peer")
        .arg("127.0.0.1:9")
        .arg("--ecap")
        .arg("nao-existe")
        .output()
        .unwrap();

    assert!(!saida.status.success(), "start deveria falhar");
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(erro.contains("já existe"), "stderr: {erro}");
    assert_eq!(std::fs::read(&captura).unwrap(), original);
    let _ = std::fs::remove_dir_all(&raiz);
}

#[test]
fn contas_gera_seed_e_dev_do_env_e_confere() {
    let raiz = std::env::temp_dir().join(format!("wyd-captura-contas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    std::fs::create_dir_all(&raiz).unwrap();
    let env = raiz.join(".env");
    std::fs::write(
        &env,
        concat!(
            "WYD_SERVER_LOGIN_USER=teste01\n",
            "WYD_SERVER_LOGIN_PASSWORD=senha-fixture-1\n",
            "WYD_SERVER_LOGIN_PIN=4321\n",
            "WYD_ADMIN_ACCOUNTS=[\"gm-um\",\"gm-dois\"]\n",
            "WYD_ADMIN_ACCOUNTS_PASSWORD=senha-fixture-2\n",
            "WYD_ADMIN_ACCOUNTS_PIN=9876\n",
        ),
    )
    .unwrap();
    let out = raiz.join("operacao");
    let bin = env!("CARGO_BIN_EXE_wyd-captura");

    let gerar = Command::new(bin)
        .arg("contas")
        .arg("--env")
        .arg(&env)
        .arg("--out-dir")
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        gerar.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&gerar.stderr)
    );
    let saida = String::from_utf8_lossy(&gerar.stdout);
    assert!(!saida.contains("senha-fixture"));
    assert!(!saida.contains("4321"));

    let seed = std::fs::read_to_string(out.join("contas.seed")).unwrap();
    let dev = std::fs::read_to_string(out.join("contas.dev")).unwrap();
    assert_eq!(seed, dev);
    assert_eq!(seed.lines().count(), 3);
    assert!(seed.lines().all(|linha| {
        linha
            .split_once(':')
            .is_some_and(|(login, hash)| !login.is_empty() && hash.starts_with("$argon2id$"))
    }));

    let conferir = Command::new(bin)
        .arg("contas")
        .arg("--env")
        .arg(&env)
        .arg("--out-dir")
        .arg(&out)
        .arg("--check")
        .output()
        .unwrap();
    assert!(
        conferir.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&conferir.stderr)
    );

    std::fs::remove_file(out.join("contas.dev")).unwrap();
    let falta = Command::new(bin)
        .arg("contas")
        .arg("--env")
        .arg(&env)
        .arg("--out-dir")
        .arg(&out)
        .arg("--check")
        .output()
        .unwrap();
    assert!(!falta.status.success());
    let _ = std::fs::remove_dir_all(&raiz);
}
