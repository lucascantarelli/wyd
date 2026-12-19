//! Adaptador do `serverlist.bin` do cliente 7662 (`LCLI-04`, `endpoint-de-captura.md` §6.2).
//!
//! O cliente disca a porta **8281 fixa** do host da célula do canal (`X11`/`H4`), então o adaptador
//! grava o IP de loopback da escuta (`127.0.0.1` ou `127.0.0.2` para um segundo cliente) nas células
//! de canal do grupo 1 e a mesma URL de status no host (`http://<host>/serv00.htm`). No cenário de
//! dois canais (`--dois-canais`), o canal 1 aponta para `127.0.0.1` e o canal 2 para `127.0.0.2`,
//! permitindo a troca de canal sem substituição manual do `serverlist.bin`.
//!
//! A árvore do cliente tem **366 MB em 7146 arquivos** (medido em 2026-12-03); copiá-la a cada
//! captura é inviável no host de referência. Por isso a gravação é no lugar, com backup byte-exato
//! em `<sessão>/originais/` e hashes `SHA-256` gravados; `restaurar` repõe os dois arquivos e confere
//! o hash de antes. Nenhum conteúdo do cliente é versionado (`LCLI-05`).

use std::fs;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use wyd_launcher::serverlist::{build, decode, parse_sn, Entrada, COUNTER_OFFSET, NAME_LEN};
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
/// Hosts fixos do cenário de dois canais: canal 1 no ECAP A e canal 2 no ECAP B.
const HOST_CANAL_1: &str = "127.0.0.1";
const HOST_CANAL_2: &str = "127.0.0.2";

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

/// Exige `--listen` com IPv4 de loopback e a porta fixa do cliente.
fn ipv4_do_listen(listen: &str) -> Result<Ipv4Addr, String> {
    let addr: SocketAddr = listen
        .parse()
        .map_err(|_| format!("--listen não é IP:porta literal: {listen}"))?;
    let IpAddr::V4(ip) = addr.ip() else {
        return Err(format!(
            "o serverlist do cliente 7662 espera IPv4; --listen IPv6 não é suportado: {listen}"
        ));
    };
    if !ip.is_loopback() {
        return Err(format!("--listen fora de loopback: {addr}"));
    }
    if addr.port() != PORTA_DO_CLIENTE {
        return Err(format!(
            "o cliente 7662 disca {PORTA_DO_CLIENTE} fixo; use {ip}:{PORTA_DO_CLIENTE}"
        ));
    }
    Ok(ip)
}

/// Exige `--listen` com IPv4 de loopback e a porta fixa do cliente.
pub fn validar_listen(listen: &str) -> Result<(), String> {
    ipv4_do_listen(listen).map(|_| ())
}

/// Extrai o host IPv4 de loopback de `--listen`, que é o valor gravado no `serverlist.bin`.
pub fn host_do_listen(listen: &str) -> Result<String, String> {
    ipv4_do_listen(listen).map(|ip| ip.to_string())
}

/// Exige que o host gravado no `serverlist.bin` seja um IPv4 de loopback.
fn validar_host(host: &str) -> Result<(), String> {
    let ip: Ipv4Addr = host
        .parse()
        .map_err(|_| format!("host do adaptador não é IPv4 literal: {host}"))?;
    if !ip.is_loopback() {
        return Err(format!("host do adaptador fora de loopback: {host}"));
    }
    Ok(())
}

fn hash(bytes: &[u8]) -> String {
    sha256_hex(bytes)
}

/// Verdadeiro quando a célula já aponta para um IPv4 de loopback (host puro ou URL de status).
fn aponta_para_loopback(endereco: &str) -> bool {
    let sem_esquema = endereco
        .strip_prefix("http://")
        .or_else(|| endereco.strip_prefix("https://"))
        .unwrap_or(endereco);
    let host = sem_esquema.split(['/', ':']).next().unwrap_or(sem_esquema);
    host.parse::<Ipv4Addr>().is_ok_and(|ip| ip.is_loopback())
}

/// Recusa um cliente cujo `serverlist.bin` já foi adaptado: o backup não pode gravar loopback.
///
/// A checagem cobre as células que o adaptador reescreve no grupo 1 (status e canais 1 e 2).
fn erro_se_ja_adaptado(grid: &[Vec<String>], bin_path: &Path) -> Result<(), String> {
    let adaptado = [0usize, 1, 2].into_iter().any(|canal| {
        grid.get(GRUPO)
            .and_then(|linha| linha.get(canal))
            .is_some_and(|endereco| !endereco.is_empty() && aponta_para_loopback(endereco))
    });
    if adaptado {
        return Err(format!(
            "{}: client-dir já adaptado (serverlist.bin aponta para loopback); restaure o backup antes de iniciar outra sessão — não reutilize um --client-dir compartilhado entre duas sessões",
            bin_path.display()
        ));
    }
    Ok(())
}

/// Valida que `client_dir` tem `serverlist.bin` original, ainda fora de loopback.
pub fn validar_client_dir(client_dir: &Path) -> Result<(), String> {
    let bin_path = client_dir.join(SERVERLIST);
    let bin = fs::read(&bin_path).map_err(|e| format!("{}: {e}", bin_path.display()))?;
    let grid = decode(&bin).map_err(|e| format!("{}: {e}", bin_path.display()))?;
    erro_se_ja_adaptado(&grid, &bin_path)
}

/// Grava `serverlist.bin`/`sn.bin` apontando os canais 1 e 2 do grupo 1 para `host`, guardando os
/// originais.
pub fn preparar(client_dir: &Path, backup_dir: &Path, host: &str) -> Result<Preparo, String> {
    preparar_com_canais(client_dir, backup_dir, host, [host, host])
}

/// Grava o `serverlist.bin` misto do cenário de dois canais: o status (célula 0) fica no IP de
/// escuta do cliente (`host`) e os canais 1 e 2 apontam para `127.0.0.1` e `127.0.0.2`,
/// respectivamente. Preserva os demais grupos e os canais 3..10 do grupo 1.
pub fn preparar_dois_canais(
    client_dir: &Path,
    backup_dir: &Path,
    host: &str,
) -> Result<Preparo, String> {
    preparar_com_canais(client_dir, backup_dir, host, [HOST_CANAL_1, HOST_CANAL_2])
}

fn preparar_com_canais(
    client_dir: &Path,
    backup_dir: &Path,
    host: &str,
    canais: [&str; 2],
) -> Result<Preparo, String> {
    validar_host(host)?;
    for canal in canais {
        validar_host(canal)?;
    }
    let bin_path = client_dir.join(SERVERLIST);
    let bin = fs::read(&bin_path).map_err(|e| format!("{}: {e}", bin_path.display()))?;
    let grid = decode(&bin).map_err(|e| format!("{}: {e}", bin_path.display()))?;
    erro_se_ja_adaptado(&grid, &bin_path)?;

    // Preserva os demais grupos e canais e reescreve as células 0, 1 e 2 do grupo da captura:
    // a URL de status (célula 0), que precisa responder na porta 80 local — apontar para o host
    // antigo faz a coluna Canal desenhar `Inexistente` — e os dois canais (1 e 2), que o cliente
    // disca em 8281.
    let mut entradas: Vec<Entrada> = Vec::new();
    for (grupo, linha) in grid.iter().enumerate() {
        for (canal, endereco) in linha.iter().enumerate() {
            if grupo == GRUPO && canal <= 2 {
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
        endereco: format!("http://{host}/serv00.htm"),
    });
    for (indice, canal) in CANAIS.into_iter().enumerate() {
        entradas.push(Entrada {
            grupo: GRUPO,
            canal,
            endereco: canais[indice].to_string(),
        });
    }
    let novo_bin = build(&entradas).map_err(|e| e.to_string())?;

    let sn_path = client_dir.join(SN);
    let sn = fs::read(&sn_path).map_err(|e| format!("{}: {e}", sn_path.display()))?;
    let info = parse_sn(&sn).map_err(|e| format!("{}: {e}", sn_path.display()))?;
    let nome = info
        .names
        .get(GRUPO)
        .filter(|n| !n.is_empty())
        .cloned()
        .unwrap_or_else(|| "WYD".into());
    if nome.len() > NAME_LEN - 1 {
        return Err(format!("nome do grupo {GRUPO} longo: {nome}"));
    }
    // Atualiza só o grupo 1 no arquivo original: os demais grupos, o slot 0 e os bytes
    // reservados ficam exatamente como estavam.
    let mut novo_sn = sn.clone();
    let inicio = GRUPO * NAME_LEN;
    novo_sn[inicio..inicio + NAME_LEN].fill(0);
    novo_sn[inicio..inicio + nome.len()].copy_from_slice(nome.as_bytes());
    let contador = (GRUPO + 1) as i32;
    let offset = COUNTER_OFFSET + GRUPO * 4;
    novo_sn[offset..offset + 4].copy_from_slice(&contador.to_le_bytes());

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
        if nome != SERVERLIST && nome != SN {
            return Err(format!("arquivo inválido no backup: {nome}"));
        }
        if restaurados.iter().any(|(existente, _)| existente == nome) {
            return Err(format!("arquivo duplicado no backup: {nome}"));
        }
        if partes.next().is_some() {
            return Err(format!("linha de hash inválida: {linha}"));
        }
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
}
