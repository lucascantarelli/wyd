use super::*;
use std::time::{SystemTime, UNIX_EPOCH};

fn cabecalho() -> Cabecalho {
    Cabecalho {
        session_id: "s1".into(),
        scenario: "A1".into(),
        started_at_utc: "2026-12-03T00:00:00Z".into(),
        client_path: "C:\\WYD.exe".into(),
        client_sha256: "abc".into(),
        client_size: 1,
        ecap_version: "0.1.0".into(),
        peer_kind: "A".into(),
        peer_endpoint: "127.0.0.1:9000".into(),
        listen_endpoint: "127.0.0.1:1234".into(),
        operator: "op".into(),
        capture_tool_version: "0.1.0".into(),
    }
}

fn temp(nome: &str) -> PathBuf {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("wydcap-{nome}-{n}.wydcap"))
}

#[test]
fn grava_e_verifica() {
    let caminho = temp("ok");
    let mut g = Gravador::criar(&caminho, &cabecalho()).unwrap();
    g.marca("capture_start").unwrap();
    g.dado(DIR_C2S, b"hello").unwrap();
    g.dado(DIR_S2C, b"world").unwrap();
    g.marca("handshake_end").unwrap();
    g.marca("capture_stop").unwrap();
    g.fim(true, "stop", "abc").unwrap();
    let r = verificar(&caminho).unwrap();
    assert!(r.completo);
    assert_eq!(r.bytes_c2s, 5);
    assert_eq!(r.bytes_s2c, 5);
    assert_eq!(
        r.marcas,
        vec!["capture_start", "handshake_end", "capture_stop"]
    );
    assert_eq!(r.registros, 6);
    let _ = std::fs::remove_file(&caminho);
}

#[test]
fn ler_fluxo_entrega_bytes_por_sentido_e_resumo() {
    let caminho = temp("fluxo");
    let mut g = Gravador::criar(&caminho, &cabecalho()).unwrap();
    g.dado(DIR_C2S, b"abc").unwrap();
    g.dado(DIR_S2C, b"de").unwrap();
    g.marca("capture_stop").unwrap();
    g.fim(true, "stop", "abc").unwrap();
    let fluxo = ler_fluxo(&caminho).unwrap();
    assert_eq!(fluxo.bytes_c2s, b"abc");
    assert_eq!(fluxo.bytes_s2c, b"de");
    assert!(fluxo.resumo.completo);
    assert_eq!(fluxo.resumo.bytes_c2s, 3);
    assert_eq!(fluxo.resumo.bytes_s2c, 2);
    let _ = std::fs::remove_file(&caminho);
}

#[test]
fn nao_sobrescreve_captura_existente() {
    let caminho = temp("existe");
    let mut g = Gravador::criar(&caminho, &cabecalho()).unwrap();
    g.dado(DIR_C2S, b"original").unwrap();
    g.fim(false, "stop", "").unwrap();
    drop(g);
    let antes = std::fs::read(&caminho).unwrap();
    assert!(matches!(
        Gravador::criar(&caminho, &cabecalho()),
        Err(ErroCap::JaExiste)
    ));
    assert_eq!(std::fs::read(&caminho).unwrap(), antes);
    let _ = std::fs::remove_file(&caminho);
}

#[test]
fn arquivo_sem_end_falha() {
    let caminho = temp("semfim");
    let mut g = Gravador::criar(&caminho, &cabecalho()).unwrap();
    g.dado(DIR_C2S, b"x").unwrap();
    drop(g);
    assert!(matches!(verificar(&caminho), Err(ErroCap::SemFim)));
    let _ = std::fs::remove_file(&caminho);
}

#[test]
fn magic_errado_falha() {
    let caminho = temp("magic");
    std::fs::write(&caminho, b"NOPE!!!!\0\0\0\0").unwrap();
    assert!(matches!(verificar(&caminho), Err(ErroCap::Magic)));
    let _ = std::fs::remove_file(&caminho);
}

#[test]
fn versao_errada_falha() {
    let caminho = temp("versao");
    let g = Gravador::criar(&caminho, &cabecalho()).unwrap();
    drop(g);
    let mut bytes = std::fs::read(&caminho).unwrap();
    bytes[8..10].copy_from_slice(&2u16.to_le_bytes());
    std::fs::write(&caminho, bytes).unwrap();
    assert!(matches!(verificar(&caminho), Err(ErroCap::Versao(2))));
    let _ = std::fs::remove_file(&caminho);
}

#[test]
fn cabecalho_truncado_falha() {
    let caminho = temp("cabecalho-truncado");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&MAGIC);
    bytes.extend_from_slice(&VERSAO.to_le_bytes());
    bytes.extend_from_slice(&8u16.to_le_bytes());
    std::fs::write(&caminho, bytes).unwrap();
    assert!(matches!(verificar(&caminho), Err(ErroCap::Truncado)));
    let _ = std::fs::remove_file(&caminho);
}

#[test]
fn registro_truncado_falha() {
    let caminho = temp("registro-truncado");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&MAGIC);
    bytes.extend_from_slice(&VERSAO.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 20]);
    std::fs::write(&caminho, bytes).unwrap();
    assert!(matches!(verificar(&caminho), Err(ErroCap::Truncado)));
    let _ = std::fs::remove_file(&caminho);
}

#[test]
fn crc_adulterado_falha() {
    let caminho = temp("crc");
    let mut g = Gravador::criar(&caminho, &cabecalho()).unwrap();
    g.dado(DIR_C2S, b"abc").unwrap();
    drop(g);
    let mut bytes = std::fs::read(&caminho).unwrap();
    let cabecalho_len = u16::from_le_bytes([bytes[10], bytes[11]]) as usize;
    bytes[12 + cabecalho_len + 32] ^= 0xff;
    std::fs::write(&caminho, bytes).unwrap();
    assert!(matches!(verificar(&caminho), Err(ErroCap::Crc { seq: 0 })));
    let _ = std::fs::remove_file(&caminho);
}
