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
