//! Sync da lista de canais: JSON do portal → `serverlist.bin`/`sn.bin`.
//!
//! Usa arquivo e fonte em memória para provar as regras sem rede nem disco real:
//! canais desabilitados/manutenção ficam de fora, grupo 0 é ignorado, escrita é idempotente,
//! lista inválida ou fonte fora do ar preservam os arquivos anteriores e lista vazia zera a grade.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use wyd_launcher::aplicacao::sincronizar_canais::{sincronizar, CanaisError, RelatorioCanais};
use wyd_launcher::porta::arquivo::Arquivo;
use wyd_launcher::porta::canais::{FonteCanais, RespostaCanais};
use wyd_launcher::serverlist::{decode, parse_sn, BIN_SIZE};

#[derive(Default)]
struct ArquivoMemoria {
    arquivos: RefCell<BTreeMap<PathBuf, Vec<u8>>>,
}

impl Arquivo for ArquivoMemoria {
    fn ler(&self, caminho: &Path) -> io::Result<Option<Vec<u8>>> {
        Ok(self.arquivos.borrow().get(caminho).cloned())
    }

    fn escrever(&self, caminho: &Path, bytes: &[u8]) -> io::Result<()> {
        self.arquivos
            .borrow_mut()
            .insert(caminho.to_path_buf(), bytes.to_vec());
        Ok(())
    }

    fn criar_diretorios(&self, _caminho: &Path) -> io::Result<()> {
        Ok(())
    }

    fn renomear(&self, origem: &Path, destino: &Path) -> io::Result<()> {
        let mut mapa = self.arquivos.borrow_mut();
        let bytes = mapa
            .remove(origem)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "origem ausente"))?;
        mapa.insert(destino.to_path_buf(), bytes);
        Ok(())
    }

    fn substituir(&self, origem: &Path, destino: &Path) -> io::Result<()> {
        self.renomear(origem, destino)
    }

    fn remover(&self, caminho: &Path) -> io::Result<()> {
        self.arquivos.borrow_mut().remove(caminho);
        Ok(())
    }

    fn existe(&self, caminho: &Path) -> bool {
        self.arquivos.borrow().contains_key(caminho)
    }

    fn eh_arquivo(&self, caminho: &Path) -> bool {
        self.arquivos.borrow().contains_key(caminho)
    }
}

struct FonteFixa {
    corpo: Result<String, String>,
}

impl FonteCanais for FonteFixa {
    fn obter(&self, _url: &str) -> io::Result<RespostaCanais> {
        self.corpo
            .clone()
            .map(|corpo| RespostaCanais {
                corpo,
                url_final: "http://127.0.0.1:3000/api/canais".to_string(),
            })
            .map_err(io::Error::other)
    }
}

struct FonteRemota {
    corpo: String,
    url_final: String,
}

impl FonteCanais for FonteRemota {
    fn obter(&self, _url: &str) -> io::Result<RespostaCanais> {
        Ok(RespostaCanais {
            corpo: self.corpo.clone(),
            url_final: self.url_final.clone(),
        })
    }
}

const LISTA_VALIDA: &str = r#"{
  "list_version": "2026-12-29T12:00:00Z",
  "channels": [
    {"group_id":0,"channel":1,"host":"127.0.0.1","status_url":null,"enabled":true,"maintenance":null},
    {"group_id":1,"channel":0,"host":"127.0.0.1","status_url":"http://127.0.0.1/serv00.htm","enabled":true,"maintenance":null},
    {"group_id":1,"channel":1,"host":"127.0.0.1","status_url":"","enabled":true,"maintenance":false},
    {"group_id":1,"channel":2,"host":"127.0.0.2","status_url":"","enabled":true,"maintenance":false},
    {"group_id":1,"channel":3,"host":"127.0.0.3","status_url":"","enabled":true,"maintenance":true},
    {"group_id":1,"channel":4,"host":"127.0.0.4","status_url":"","enabled":false,"maintenance":false}
  ]
}"#;

fn sincronizar_lista(
    dir: &Path,
    arquivo: &ArquivoMemoria,
    corpo: &str,
) -> Result<RelatorioCanais, CanaisError> {
    sincronizar(
        dir,
        arquivo,
        &FonteFixa {
            corpo: Ok(corpo.to_string()),
        },
        "http://127.0.0.1:3000/api/canais",
    )
}

#[test]
fn grava_serverlist_e_sn_somente_com_canais_ativos() {
    let dir = Path::new("/cliente");
    let arquivo = ArquivoMemoria::default();

    let relatorio = sincronizar_lista(dir, &arquivo, LISTA_VALIDA).expect("sync válido");
    assert_eq!(
        relatorio,
        RelatorioCanais {
            canais: 2,
            grupos: 1,
            list_version: "2026-12-29T12:00:00Z".to_string(),
            alterado: true,
        }
    );

    let bin = arquivo
        .ler(&dir.join("serverlist.bin"))
        .expect("lê bin")
        .expect("bin gravado");
    assert_eq!(bin.len(), BIN_SIZE);
    let grid = decode(&bin).expect("decodifica bin");
    assert_eq!(grid[1][0], "http://127.0.0.1/serv00.htm");
    assert_eq!(grid[1][1], "127.0.0.1");
    assert_eq!(grid[1][2], "127.0.0.2");
    assert_eq!(grid[1][3], "");
    assert_eq!(grid[1][4], "");
    assert_eq!(grid[0][1], "", "grupo 0 não é publicado no cliente");

    let sn = arquivo
        .ler(&dir.join("sn.bin"))
        .expect("lê sn")
        .expect("sn gravado");
    let sn = parse_sn(&sn).expect("decodifica sn");
    assert_eq!(sn.names[1], "WYD");
    assert_eq!(sn.names[2], "");
}

#[test]
fn segundo_sync_identico_nao_marca_alterado_e_preserva_nome_do_grupo() {
    let dir = Path::new("/cliente");
    let arquivo = ArquivoMemoria::default();
    sincronizar_lista(dir, &arquivo, LISTA_VALIDA).expect("primeiro sync");

    let relatorio = sincronizar_lista(dir, &arquivo, LISTA_VALIDA).expect("segundo sync");
    assert_eq!(relatorio.canais, 2);
    assert_eq!(relatorio.grupos, 1);
    assert!(!relatorio.alterado);

    let sn = arquivo
        .ler(&dir.join("sn.bin"))
        .expect("lê sn")
        .expect("sn");
    assert_eq!(parse_sn(&sn).expect("sn").names[1], "WYD");
}

#[test]
fn lista_invalida_ou_fonte_fora_do_ar_preservam_os_arquivos_atuais() {
    let dir = Path::new("/cliente");
    let arquivo = ArquivoMemoria::default();
    sincronizar_lista(dir, &arquivo, LISTA_VALIDA).expect("sync inicial");
    let antes = arquivo
        .ler(&dir.join("serverlist.bin"))
        .expect("lê bin")
        .expect("bin");

    let invalida = r#"{"list_version":"x","channels":[
      {"group_id":1,"channel":1,"host":"127.0.0.1:8281","enabled":true,"maintenance":false}
    ]}"#;
    let erro = sincronizar_lista(dir, &arquivo, invalida).expect_err("host com porta");
    assert!(matches!(erro, CanaisError::Lista(_)), "{erro:?}");
    assert_eq!(
        arquivo
            .ler(&dir.join("serverlist.bin"))
            .expect("lê bin")
            .expect("bin"),
        antes
    );

    let erro = sincronizar(
        dir,
        &arquivo,
        &FonteFixa {
            corpo: Err("connection refused".to_string()),
        },
        "http://127.0.0.1:3000/api/canais",
    )
    .expect_err("fonte fora");
    assert!(matches!(erro, CanaisError::Fonte(_)), "{erro:?}");
    assert_eq!(
        arquivo
            .ler(&dir.join("serverlist.bin"))
            .expect("lê bin")
            .expect("bin"),
        antes
    );
}

#[test]
fn portal_alcancado_por_ip_remoto_reescreve_hosts_de_loopback() {
    let dir = Path::new("/cliente");
    let arquivo = ArquivoMemoria::default();
    let fonte = FonteRemota {
        corpo: LISTA_VALIDA.to_string(),
        url_final: "http://172.25.163.142:3000/api/canais".to_string(),
    };

    sincronizar(dir, &arquivo, &fonte, "http://127.0.0.1:3000/api/canais").expect("sync WSL");

    let bin = arquivo
        .ler(&dir.join("serverlist.bin"))
        .expect("lê bin")
        .expect("bin");
    let grid = decode(&bin).expect("decodifica bin");
    assert_eq!(grid[1][0], "http://172.25.163.142/serv00.htm");
    assert_eq!(grid[1][1], "172.25.163.142");
    assert_eq!(grid[1][2], "172.25.163.143");
}

#[test]
fn serverlist_divergente_e_sobrescrito_pela_lista_do_portal() {
    let dir = Path::new("/cliente");
    let arquivo = ArquivoMemoria::default();
    let antiga = r#"{"list_version":"antiga","channels":[
      {"group_id":1,"channel":1,"host":"127.0.0.9","enabled":true,"maintenance":false}
    ]}"#;
    sincronizar_lista(dir, &arquivo, antiga).expect("sync antiga");

    let relatorio = sincronizar_lista(dir, &arquivo, LISTA_VALIDA).expect("sync portal");
    assert!(relatorio.alterado, "lista divergente deve ser sobrescrita");

    let bin = arquivo
        .ler(&dir.join("serverlist.bin"))
        .expect("lê bin")
        .expect("bin");
    let grid = decode(&bin).expect("decodifica bin");
    assert_eq!(grid[1][0], "http://127.0.0.1/serv00.htm");
    assert_eq!(grid[1][1], "127.0.0.1");
    assert_eq!(grid[1][2], "127.0.0.2");
    assert_eq!(grid[1][3], "", "canal removido não permanece na grade");
}

#[test]
fn lista_vazia_zera_serverlist() {
    let dir = Path::new("/cliente");
    let arquivo = ArquivoMemoria::default();
    sincronizar_lista(dir, &arquivo, LISTA_VALIDA).expect("sync inicial");

    let relatorio = sincronizar_lista(dir, &arquivo, r#"{"list_version":"vazia","channels":[]}"#)
        .expect("sync vazia");
    assert_eq!(relatorio.canais, 0);
    assert_eq!(relatorio.grupos, 0);
    assert!(relatorio.alterado);

    let bin = arquivo
        .ler(&dir.join("serverlist.bin"))
        .expect("lê bin")
        .expect("bin");
    assert_eq!(bin, vec![0_u8; BIN_SIZE]);
}
