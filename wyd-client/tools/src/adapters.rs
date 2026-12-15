//! Adaptador do `serverlist.bin` do cliente 7662 (`LCLI-04`, `endpoint-de-captura.md` §6.2).
//!
//! O cliente disca a porta **8281 fixa** do host da célula do canal (`X11`/`H4`), então o adaptador
//! grava apenas `127.0.0.1` na célula 1 do grupo 1 e o ECAP escuta em `127.0.0.1:8281`.
//!
//! A árvore do cliente tem **366 MB em 7146 arquivos** (medido em 2026-12-03); copiá-la a cada
//! captura é inviável no host de referência. Por isso a gravação é no lugar, com backup byte-exato
//! em `<sessão>/originais/` e hashes `SHA-256` gravados; `restaurar` repõe os dois arquivos e confere
//! o hash de antes. Nenhum conteúdo do cliente é versionado (`LCLI-05`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use wyd_launcher::serverlist::{build, build_sn, decode, parse_sn, Entrada};
use wyd_server::adaptador::captura::ecap::sha256_hex;

/// Nome do adaptador aceito por `--adapter`.
pub const ADAPTADOR: &str = "serverlist-7662";
/// Porta que o cliente 7662 disca, fixa, na célula do canal.
pub const PORTA_DO_CLIENTE: u16 = 8281;
/// Arquivo de servidores do cliente.
const SERVERLIST: &str = "serverlist.bin";
/// Contadores/identidade de servidor do cliente.
const SN: &str = "sn.bin";
/// Hashes dos originais, gravados junto do backup.
const HASHES: &str = "sha256.txt";
/// Grupo (servidor) que a captura usa na tela do cliente.
const GRUPO: usize = 1;
/// Canais conectáveis do grupo, como no legado (dois canais na mesma instalação).
const CANAIS: [usize; 2] = [1, 2];

/// Resultado do preparo: o que foi gravado e os hashes antes/depois.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preparo {
    /// Pasta do cliente adaptada.
    pub client_dir: PathBuf,
    /// Pasta dos originais.
    pub backup_dir: PathBuf,
    /// `SHA-256` do `serverlist.bin` original.
    pub serverlist_sha256_antes: String,
    /// `SHA-256` do `serverlist.bin` gravado.
    pub serverlist_sha256_depois: String,
    /// `SHA-256` do `sn.bin` original.
    pub sn_sha256_antes: String,
    /// `SHA-256` do `sn.bin` gravado.
    pub sn_sha256_depois: String,
}

/// Exige `--listen` com a porta fixa do cliente e IP de loopback.
pub fn validar_listen(listen: &str) -> Result<(), String> {
    let addr: std::net::SocketAddr = listen
        .parse()
        .map_err(|_| format!("--listen não é IP:porta literal: {listen}"))?;
    if !addr.ip().is_loopback() {
        return Err(format!("--listen fora de loopback: {addr}"));
    }
    if addr.port() != PORTA_DO_CLIENTE {
        return Err(format!(
            "o cliente 7662 disca {PORTA_DO_CLIENTE} fixo; use {}:{PORTA_DO_CLIENTE}",
            addr.ip()
        ));
    }
    Ok(())
}

fn hash(bytes: &[u8]) -> String {
    sha256_hex(bytes)
}

/// Grava `serverlist.bin`/`sn.bin` apontando os canais 1 e 2 do grupo 1 para `host`, guardando os
/// originais.
pub fn preparar(client_dir: &Path, backup_dir: &Path, host: &str) -> Result<Preparo, String> {
    let bin_path = client_dir.join(SERVERLIST);
    let bin = fs::read(&bin_path).map_err(|e| format!("{}: {e}", bin_path.display()))?;
    let grid = decode(&bin).map_err(|e| format!("{}: {e}", bin_path.display()))?;

    // Preserva os outros grupos/canais e troca as duas células do grupo da captura: o host do canal
    // (o cliente disca 8281 nele) e a URL de status, que precisa responder na porta 80 local —
    // apontar para o host antigo faz a coluna Canal desenhar `Inexistente`.
    let mut entradas: Vec<Entrada> = Vec::new();
    for (grupo, linha) in grid.iter().enumerate() {
        for (canal, endereco) in linha.iter().enumerate() {
            if grupo == GRUPO {
                continue;
            }
            if endereco.is_empty() {
                continue;
            }
            entradas.push(Entrada {
                grupo,
                canal,
                endereco: endereco.clone(),
            });
        }
    }
    entradas.push(Entrada {
        grupo: GRUPO,
        canal: 0,
        endereco: "http://127.0.0.1/serv00.htm".into(),
    });
    for canal in CANAIS {
        entradas.push(Entrada {
            grupo: GRUPO,
            canal,
            endereco: host.to_string(),
        });
    }
    let novo_bin = build(&entradas).map_err(|e| e.to_string())?;

    let sn_path = client_dir.join(SN);
    let sn = fs::read(&sn_path).map_err(|e| format!("{}: {e}", sn_path.display()))?;
    let info = parse_sn(&sn).map_err(|e| format!("{}: {e}", sn_path.display()))?;
    let mut nomes = BTreeMap::new();
    let nome = info
        .names
        .get(GRUPO)
        .filter(|n| !n.is_empty())
        .cloned()
        .unwrap_or_else(|| "WYD".into());
    nomes.insert(GRUPO, nome);
    let novo_sn = build_sn(&[GRUPO], Some(&info), &nomes).map_err(|e| e.to_string())?;

    fs::create_dir_all(backup_dir).map_err(|e| format!("{}: {e}", backup_dir.display()))?;
    fs::write(backup_dir.join(SERVERLIST), &bin).map_err(|e| e.to_string())?;
    fs::write(backup_dir.join(SN), &sn).map_err(|e| e.to_string())?;

    let preparo = Preparo {
        client_dir: client_dir.to_path_buf(),
        backup_dir: backup_dir.to_path_buf(),
        serverlist_sha256_antes: hash(&bin),
        serverlist_sha256_depois: hash(&novo_bin),
        sn_sha256_antes: hash(&sn),
        sn_sha256_depois: hash(&novo_sn),
    };
    fs::write(
        backup_dir.join(HASHES),
        format!(
            "{}  {SERVERLIST}\n{}  {SN}\n",
            preparo.serverlist_sha256_antes, preparo.sn_sha256_antes
        ),
    )
    .map_err(|e| e.to_string())?;

    fs::write(&bin_path, &novo_bin).map_err(|e| e.to_string())?;
    fs::write(&sn_path, &novo_sn).map_err(|e| e.to_string())?;
    Ok(preparo)
}

/// Repõe os originais do backup e confere o `SHA-256` gravado no preparo.
pub fn restaurar(client_dir: &Path, backup_dir: &Path) -> Result<Vec<(String, String)>, String> {
    let hashes = fs::read_to_string(backup_dir.join(HASHES))
        .map_err(|e| format!("{}: {e}", backup_dir.join(HASHES).display()))?;
    let mut restaurados = Vec::new();
    for linha in hashes.lines().filter(|l| !l.trim().is_empty()) {
        let mut partes = linha.split_whitespace();
        let esperado = partes.next().ok_or("linha de hash vazia")?;
        let nome = partes.next().ok_or("linha de hash sem arquivo")?;
        let bytes = fs::read(backup_dir.join(nome))
            .map_err(|e| format!("{}: {e}", backup_dir.join(nome).display()))?;
        if hash(&bytes) != esperado {
            return Err(format!("backup corrompido: {nome}"));
        }
        fs::write(client_dir.join(nome), &bytes).map_err(|e| e.to_string())?;
        let gravado = fs::read(client_dir.join(nome)).map_err(|e| e.to_string())?;
        if hash(&gravado) != esperado {
            return Err(format!("restauração divergente: {nome}"));
        }
        restaurados.push((nome.to_string(), esperado.to_string()));
    }
    if restaurados.len() != 2 {
        return Err(format!(
            "backup incompleto: {} arquivo(s), esperado 2",
            restaurados.len()
        ));
    }
    Ok(restaurados)
}

#[cfg(test)]
mod testes {
    use super::*;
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
                grupo: 2,
                canal: 1,
                endereco: "10.0.0.8".into(),
            },
        ])
        .unwrap();
        fs::write(dir.join(SERVERLIST), bin).unwrap();
        let mut nomes = BTreeMap::new();
        nomes.insert(1usize, "WYD".to_string());
        fs::write(dir.join(SN), build_sn(&[1], None, &nomes).unwrap()).unwrap();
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
        assert_eq!(grid[1][3], "");
        assert_eq!(grid[0][1], "10.0.0.7");
        assert_eq!(grid[2][1], "10.0.0.8");

        let sn = parse_sn(&fs::read(dir.join(SN)).unwrap()).unwrap();
        assert_eq!(sn.counters[1], 2);
        assert_eq!(sn.names[1], "WYD");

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

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn listen_precisa_ser_loopback_na_porta_do_cliente() {
        assert!(validar_listen("127.0.0.1:8281").is_ok());
        assert!(validar_listen("127.0.0.1:0").is_err());
        assert!(validar_listen("127.0.0.1:8299").is_err());
        assert!(validar_listen("0.0.0.0:8281").is_err());
        assert!(validar_listen("localhost:8281").is_err());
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
        assert_eq!(p.serverlist_sha256_antes, hash(&original_bin));
        assert_eq!(p.sn_sha256_antes, hash(&original_sn));

        let restaurados = restaurar(&dir, &p.backup_dir).unwrap();
        assert_eq!(restaurados.len(), 2);
        assert_eq!(fs::read(dir.join(SERVERLIST)).unwrap(), original_bin);
        assert_eq!(fs::read(dir.join(SN)).unwrap(), original_sn);

        let _ = fs::remove_dir_all(&dir);
    }
}
