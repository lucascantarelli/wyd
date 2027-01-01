use super::*;
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};
use wyd_launcher::serverlist::{build_sn, filled, parse_sn, Entrada};

fn temp(nome: &str) -> PathBuf {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("wyd-adapter-{nome}-{n}"))
}

/// Cliente mínimo: a grade do `serverlist.bin` e o `sn.bin` do build 7662.
fn cliente_falso(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    let bin = build(&[
        Entrada {
            grupo: 0,
            canal: 1,
            endereco: "10.0.0.7".into(),
        },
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
            grupo: 1,
            canal: 2,
            endereco: "10.0.0.10".into(),
        },
        Entrada {
            grupo: 1,
            canal: 3,
            endereco: "10.0.0.11".into(),
        },
        Entrada {
            grupo: 2,
            canal: 1,
            endereco: "10.0.0.8".into(),
        },
    ])
    .unwrap();
    fs::write(dir.join(SERVERLIST), bin).unwrap();
    let mut nomes = BTreeMap::new();
    nomes.insert(1usize, "WYD".to_string());
    nomes.insert(2usize, "WYD2".to_string());
    fs::write(dir.join(SN), build_sn(&[1, 2], None, &nomes).unwrap()).unwrap();
}

#[test]
fn aponta_o_canal_para_o_loopback_e_preserva_o_resto() {
    let dir = temp("prepara");
    cliente_falso(&dir);
    let original = fs::read(dir.join(SERVERLIST)).unwrap();

    let p = preparar(&dir, &dir.join("originais"), "127.0.0.1").unwrap();
    assert_eq!(p.serverlist_sha256_antes, hash(&original));
    assert_ne!(p.serverlist_sha256_antes, p.serverlist_sha256_depois);

    let grid = decode(&fs::read(dir.join(SERVERLIST)).unwrap()).unwrap();
    assert_eq!(grid[1][0], "http://127.0.0.1/serv00.htm");
    assert_eq!(grid[1][1], "127.0.0.1");
    assert_eq!(
        grid[1][2], "127.0.0.1",
        "dois canais no grupo, como o legado"
    );
    assert_eq!(grid[1][3], "10.0.0.11");
    assert_eq!(grid[0][1], "10.0.0.7");
    assert_eq!(grid[2][1], "10.0.0.8");

    let sn = parse_sn(&fs::read(dir.join(SN)).unwrap()).unwrap();
    assert_eq!(sn.counters[1], 2);
    assert_eq!(sn.names[1], "WYD");
    assert_eq!(sn.counters[2], 3);
    assert_eq!(sn.names[2], "WYD2");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn recusa_client_dir_ja_adaptado_sem_sobrescrever_o_backup() {
    let dir = temp("ja-adaptado");
    cliente_falso(&dir);
    let backup = dir.join("originais");
    preparar(&dir, &backup, "127.0.0.1").unwrap();
    let adaptado = fs::read(dir.join(SERVERLIST)).unwrap();
    let backup_original = fs::read(backup.join(SERVERLIST)).unwrap();

    let erro = preparar(&dir, &backup, "127.0.0.1").unwrap_err();
    assert!(erro.contains("já adaptado"), "erro: {erro}");
    assert!(erro.contains("loopback"), "erro: {erro}");
    assert_eq!(fs::read(dir.join(SERVERLIST)).unwrap(), adaptado);
    assert_eq!(fs::read(backup.join(SERVERLIST)).unwrap(), backup_original);
    assert_eq!(decode(&backup_original).unwrap()[1][1], "10.0.0.9");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn restaurar_repoe_os_bytes_e_confere_o_hash() {
    let dir = temp("restaura");
    cliente_falso(&dir);
    let bin = fs::read(dir.join(SERVERLIST)).unwrap();
    let sn = fs::read(dir.join(SN)).unwrap();

    let p = preparar(&dir, &dir.join("originais"), "127.0.0.1").unwrap();
    let restaurados = restaurar(&dir, &p.backup_dir).unwrap();
    assert_eq!(restaurados.len(), 2);
    assert_eq!(fs::read(dir.join(SERVERLIST)).unwrap(), bin);
    assert_eq!(fs::read(dir.join(SN)).unwrap(), sn);
    assert_eq!(hash(&bin), p.serverlist_sha256_antes);
    assert!(filled(&decode(&bin).unwrap())
        .iter()
        .any(|l| l.contains("10.0.0.9")));

    fs::write(
        p.backup_dir.join(HASHES),
        format!(
            "{}  ../fora.txt\n{}  {SN}\n",
            p.serverlist_sha256_antes, p.sn_sha256_antes
        ),
    )
    .unwrap();
    let erro = restaurar(&dir, &p.backup_dir).unwrap_err();
    assert!(erro.contains("arquivo inválido no backup"), "erro: {erro}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn listen_precisa_ser_loopback_na_porta_do_cliente() {
    assert!(validar_listen("127.0.0.1:8281").is_ok());
    assert!(validar_listen("127.0.0.2:8281").is_ok());
    assert!(validar_listen("127.0.0.1:0").is_err());
    assert!(validar_listen("127.0.0.1:8299").is_err());
    assert!(validar_listen("0.0.0.0:8281").is_err());
    assert!(validar_listen("localhost:8281").is_err());
    assert!(validar_listen("[::1]:8281").is_err());
    assert_eq!(host_do_listen("127.0.0.1:8281").unwrap(), "127.0.0.1");
    assert_eq!(host_do_listen("127.0.0.2:8281").unwrap(), "127.0.0.2");
    assert!(host_do_listen("127.0.0.1:0").is_err());
    assert!(host_do_listen("[::1]:8281").is_err());
}

#[test]
fn segundo_cliente_grava_outro_loopback_e_status_proprio() {
    let dir = temp("prepara-dois");
    cliente_falso(&dir);
    let original = fs::read(dir.join(SERVERLIST)).unwrap();

    let p = preparar(&dir, &dir.join("originais"), "127.0.0.2").unwrap();
    let grid = decode(&fs::read(dir.join(SERVERLIST)).unwrap()).unwrap();
    assert_eq!(grid[1][0], "http://127.0.0.2/serv00.htm");
    assert_eq!(grid[1][1], "127.0.0.2");
    assert_eq!(grid[1][2], "127.0.0.2");
    assert_eq!(grid[1][3], "10.0.0.11");
    assert_eq!(grid[0][1], "10.0.0.7");
    assert_eq!(grid[2][1], "10.0.0.8");
    assert_eq!(p.serverlist_sha256_antes, hash(&original));
    let sn = parse_sn(&fs::read(dir.join(SN)).unwrap()).unwrap();
    assert_eq!(sn.names[2], "WYD2");
    assert_eq!(sn.counters[2], 3);

    let restaurados = restaurar(&dir, &p.backup_dir).unwrap();
    assert_eq!(restaurados.len(), 2);
    assert_eq!(fs::read(dir.join(SERVERLIST)).unwrap(), original);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dois_canais_grava_canal_1_em_127_0_0_1_e_canal_2_em_127_0_0_2() {
    let dir = temp("prepara-misto");
    cliente_falso(&dir);
    let original = fs::read(dir.join(SERVERLIST)).unwrap();

    let p = preparar_dois_canais(&dir, &dir.join("originais"), "127.0.0.1").unwrap();
    let grid = decode(&fs::read(dir.join(SERVERLIST)).unwrap()).unwrap();
    assert_eq!(grid[1][0], "http://127.0.0.1/serv00.htm");
    assert_eq!(grid[1][1], "127.0.0.1");
    assert_eq!(grid[1][2], "127.0.0.2");
    assert_eq!(grid[1][3], "10.0.0.11");
    assert_eq!(grid[0][1], "10.0.0.7");
    assert_eq!(grid[2][1], "10.0.0.8");
    assert_eq!(p.serverlist_sha256_antes, hash(&original));

    let restaurados = restaurar(&dir, &p.backup_dir).unwrap();
    assert_eq!(restaurados.len(), 2);
    assert_eq!(fs::read(dir.join(SERVERLIST)).unwrap(), original);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dois_canais_do_segundo_cliente_usa_status_proprio_e_canais_mistos() {
    let dir = temp("prepara-misto-b");
    cliente_falso(&dir);

    preparar_dois_canais(&dir, &dir.join("originais"), "127.0.0.2").unwrap();
    let grid = decode(&fs::read(dir.join(SERVERLIST)).unwrap()).unwrap();
    assert_eq!(grid[1][0], "http://127.0.0.2/serv00.htm");
    assert_eq!(grid[1][1], "127.0.0.1");
    assert_eq!(grid[1][2], "127.0.0.2");
    assert_eq!(grid[1][3], "10.0.0.11");
    assert_eq!(grid[0][1], "10.0.0.7");
    assert_eq!(grid[2][1], "10.0.0.8");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn troca_canal_grava_canal_1_no_listen_e_canal_2_no_apoio() {
    let dir = temp("prepara-troca");
    cliente_falso(&dir);
    let original = fs::read(dir.join(SERVERLIST)).unwrap();

    let p = preparar_troca_canal(&dir, &dir.join("originais"), "127.0.0.2", "127.0.0.3").unwrap();
    let grid = decode(&fs::read(dir.join(SERVERLIST)).unwrap()).unwrap();
    assert_eq!(grid[1][0], "http://127.0.0.2/serv00.htm");
    assert_eq!(grid[1][1], "127.0.0.2");
    assert_eq!(grid[1][2], "127.0.0.3");
    assert_eq!(grid[1][3], "10.0.0.11");
    assert_eq!(p.serverlist_sha256_antes, hash(&original));

    let restaurados = restaurar(&dir, &p.backup_dir).unwrap();
    assert_eq!(restaurados.len(), 2);
    assert_eq!(fs::read(dir.join(SERVERLIST)).unwrap(), original);
    let _ = fs::remove_dir_all(&dir);
}

/// Regressão sobre os bytes reais do cliente 7662, quando a árvore local existe.
///
/// A árvore é ignorada pelo git; no CI o teste declara a ausência e não finge
/// ter medido. Na máquina do operador ele copia só os dois arquivos de
/// configuração para um diretório temporário, aplica o adaptador e exige a
/// restauração byte-exata. O cliente original não é tocado.
#[test]
fn adapta_e_restaura_uma_copia_dos_bytes_reais_do_cliente() {
    let origem = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wyd-client/files/client");
    let bin = origem.join(SERVERLIST);
    let sn = origem.join(SN);
    if !bin.is_file() || !sn.is_file() {
        eprintln!("wyd-client/files/client ausente: regressão real não medida");
        return;
    }

    let dir = temp("real");
    fs::create_dir_all(&dir).unwrap();
    fs::copy(&bin, dir.join(SERVERLIST)).unwrap();
    fs::copy(&sn, dir.join(SN)).unwrap();
    let original_bin = fs::read(dir.join(SERVERLIST)).unwrap();
    let original_sn = fs::read(dir.join(SN)).unwrap();
    let grade_original = decode(&original_bin).unwrap();

    let p = preparar(&dir, &dir.join("originais"), "127.0.0.1").unwrap();
    let grade = decode(&fs::read(dir.join(SERVERLIST)).unwrap()).unwrap();
    assert_eq!(grade[GRUPO][0], "http://127.0.0.1/serv00.htm");
    assert_eq!(grade[GRUPO][1], "127.0.0.1");
    assert_eq!(grade[GRUPO][2], "127.0.0.1");
    for grupo in 0..grade.len() {
        if grupo != GRUPO {
            assert_eq!(grade[grupo], grade_original[grupo], "grupo {grupo}");
        }
    }
    for canal in 3..grade[GRUPO].len() {
        assert_eq!(
            grade[GRUPO][canal], grade_original[GRUPO][canal],
            "canal {canal}"
        );
    }
    let sn_adaptado = parse_sn(&fs::read(dir.join(SN)).unwrap()).unwrap();
    let sn_original = parse_sn(&original_sn).unwrap();
    for grupo in 1..sn_original.names.len() {
        if grupo != GRUPO {
            assert_eq!(
                sn_adaptado.names[grupo], sn_original.names[grupo],
                "nome do grupo {grupo}"
            );
            assert_eq!(
                sn_adaptado.counters[grupo], sn_original.counters[grupo],
                "contador do grupo {grupo}"
            );
        }
    }
    assert_eq!(sn_adaptado.names[GRUPO], sn_original.names[GRUPO]);
    assert_eq!(p.serverlist_sha256_antes, hash(&original_bin));
    assert_eq!(p.sn_sha256_antes, hash(&original_sn));

    let restaurados = restaurar(&dir, &p.backup_dir).unwrap();
    assert_eq!(restaurados.len(), 2);
    assert_eq!(fs::read(dir.join(SERVERLIST)).unwrap(), original_bin);
    assert_eq!(fs::read(dir.join(SN)).unwrap(), original_sn);

    let _ = fs::remove_dir_all(&dir);
}
