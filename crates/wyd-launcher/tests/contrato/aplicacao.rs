//! Guardas da camada de aplicação (`L3`): casos de uso rodam sobre portas, sem rede, arquivo,
//! processo ou ambiente, e são provados com dublês em memória.
//!
//! A varredura lê os fontes versionados com `std::fs` (o teste é de fora das camadas) e cobre
//! `src/modelo`, `src/dominio` e `src/aplicacao`. Os demais testes injetam [`Arquivo`], [`Fonte`]
//! e [`Processo`] falsos e verificam o comportamento observável de cada caso de uso.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use wyd_launcher::aplicacao::{
    abrir_jogo, aplicar_atualizacao, preparar_configuracao, verificar_manifesto,
};
use wyd_launcher::dominio::integridade::sha256_hex;
use wyd_launcher::dominio::verificacao::Divergence;
use wyd_launcher::modelo::configuracao::{ConfigError, ConfigJogo};
use wyd_launcher::modelo::manifesto::{FileEntry, Manifest};
use wyd_launcher::porta::arquivo::Arquivo;
use wyd_launcher::porta::fonte_http::Fonte;
use wyd_launcher::porta::processo::Processo;

#[derive(Default)]
pub(super) struct ArquivoMemoria {
    arquivos: RefCell<BTreeMap<PathBuf, Vec<u8>>>,
    escritas: RefCell<Vec<PathBuf>>,
    recusar_escrita_em: RefCell<Option<String>>,
    recusar_leitura_em: RefCell<Option<String>>,
}

impl ArquivoMemoria {
    pub(super) fn guardar(&self, caminho: &str, bytes: &[u8]) {
        self.guardar_path(Path::new(caminho), bytes);
    }

    fn guardar_path(&self, caminho: &Path, bytes: &[u8]) {
        self.arquivos
            .borrow_mut()
            .insert(caminho.to_path_buf(), bytes.to_vec());
    }

    fn bytes(&self, caminho: &str) -> Option<Vec<u8>> {
        self.arquivos.borrow().get(Path::new(caminho)).cloned()
    }

    fn escritas(&self) -> Vec<PathBuf> {
        self.escritas.borrow().clone()
    }

    fn recusar_escrita_contendo(&self, trecho: &str) {
        *self.recusar_escrita_em.borrow_mut() = Some(trecho.to_string());
    }

    fn recusar_leitura_contendo(&self, trecho: &str) {
        *self.recusar_leitura_em.borrow_mut() = Some(trecho.to_string());
    }
}

impl Arquivo for ArquivoMemoria {
    fn ler(&self, caminho: &Path) -> io::Result<Option<Vec<u8>>> {
        if let Some(trecho) = self.recusar_leitura_em.borrow().as_deref() {
            if caminho.to_string_lossy().contains(trecho) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "falha simulada de leitura",
                ));
            }
        }
        Ok(self.arquivos.borrow().get(caminho).cloned())
    }

    fn escrever(&self, caminho: &Path, bytes: &[u8]) -> io::Result<()> {
        if let Some(trecho) = self.recusar_escrita_em.borrow().as_deref() {
            if caminho.to_string_lossy().contains(trecho) {
                return Err(io::Error::other("falha simulada de escrita"));
            }
        }
        self.escritas.borrow_mut().push(caminho.to_path_buf());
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

#[derive(Default)]
struct FonteMemoria {
    arquivos: BTreeMap<String, Vec<u8>>,
}

impl FonteMemoria {
    fn guardar(&mut self, path: &str, bytes: &[u8]) {
        self.arquivos.insert(path.to_string(), bytes.to_vec());
    }
}

impl Fonte for FonteMemoria {
    fn ler(&mut self, arquivo: &FileEntry) -> io::Result<Vec<u8>> {
        self.arquivos.get(&arquivo.path).cloned().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("arquivo ausente na fonte: {}", arquivo.path),
            )
        })
    }
}

pub(super) struct ProcessoFalso {
    chamadas: RefCell<Vec<(PathBuf, Vec<String>, PathBuf)>>,
    erro: Option<i32>,
    pid: u32,
}

impl Default for ProcessoFalso {
    fn default() -> Self {
        Self::ok()
    }
}

impl ProcessoFalso {
    pub(super) fn ok() -> Self {
        Self {
            chamadas: RefCell::new(Vec::new()),
            erro: None,
            pid: 4242,
        }
    }

    fn com_falha() -> Self {
        Self {
            chamadas: RefCell::new(Vec::new()),
            erro: Some(1),
            pid: 0,
        }
    }

    pub(super) fn com_erro(codigo: i32) -> Self {
        Self {
            chamadas: RefCell::new(Vec::new()),
            erro: Some(codigo),
            pid: 0,
        }
    }

    fn chamadas(&self) -> Vec<(PathBuf, Vec<String>, PathBuf)> {
        self.chamadas.borrow().clone()
    }
}

impl Processo for ProcessoFalso {
    fn iniciar(&self, programa: &Path, argumentos: &[String], diretorio: &Path) -> io::Result<u32> {
        self.chamadas.borrow_mut().push((
            programa.to_path_buf(),
            argumentos.to_vec(),
            diretorio.to_path_buf(),
        ));
        if let Some(codigo) = self.erro {
            return Err(io::Error::from_raw_os_error(codigo));
        }
        Ok(self.pid)
    }
}

#[test]
fn modelo_dominio_e_aplicacao_nao_chamam_rede_arquivo_processo_ou_ambiente() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (total, violacoes) =
        super::modelo_dominio::violacoes_de_pureza(&raiz, &["modelo", "dominio", "aplicacao"]);
    assert!(
        violacoes.is_empty(),
        "camada de aplicação com I/O ou importação proibida:\n{}",
        violacoes.join("\n")
    );
    assert!(total >= 15, "esperava as três camadas, li {total} arquivos");
}

fn entrada(path: &str, bytes: &[u8]) -> FileEntry {
    FileEntry {
        path: path.to_string(),
        size: bytes.len() as u64,
        sha256: sha256_hex(bytes),
        url: None,
    }
}

fn manifesto(arquivos: Vec<FileEntry>) -> Manifest {
    Manifest {
        schema: 1,
        channel: "stable".to_string(),
        version: "1.0.0".to_string(),
        client_build: sha256_hex(b"cliente"),
        min_version: "0.1.0".to_string(),
        files: arquivos,
        key_id: None,
        published_at: None,
    }
}

#[test]
fn verificar_manifesto_classifica_divergencias_pela_porta_de_arquivo() {
    let raiz = Path::new("/raiz");
    let manifest = manifesto(vec![
        entrada("a.bin", b"abc"),
        entrada("b.bin", b"xyz"),
        entrada("c.bin", b"abc"),
        entrada("d.bin", b"abc"),
    ]);
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/raiz/a.bin", b"abc");
    arquivo.guardar("/raiz/c.bin", b"ab");
    arquivo.guardar("/raiz/d.bin", b"abd");

    let report = verificar_manifesto::verificar(&manifest, &arquivo, raiz).expect("verifica");
    assert_eq!(report.checked, 4);
    assert_eq!(
        report.divergences,
        vec![
            Divergence::Missing {
                path: "b.bin".to_string(),
            },
            Divergence::Size {
                path: "c.bin".to_string(),
                expected: 3,
                actual: 2,
            },
            Divergence::Hash {
                path: "d.bin".to_string(),
                expected: sha256_hex(b"abc"),
                actual: sha256_hex(b"abd"),
            },
        ]
    );
    assert!(arquivo.escritas().is_empty());

    arquivo.recusar_leitura_contendo("a.bin");
    let erro = verificar_manifesto::verificar(&manifest, &arquivo, raiz)
        .expect_err("erro de leitura deve propagar");
    assert_eq!(erro.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn aplicar_atualizacao_confere_grava_e_limpa_backup() {
    let raiz = Path::new("/raiz");
    let a = b"novo a";
    let b = b"novo b";
    let manifest = manifesto(vec![entrada("client/a.txt", a), entrada("sub/b.txt", b)]);
    let mut fonte = FonteMemoria::default();
    fonte.guardar("client/a.txt", a);
    fonte.guardar("sub/b.txt", b);
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/raiz/client/a.txt", b"antigo");

    let aplicado =
        aplicar_atualizacao::aplicar(&manifest, &mut fonte, &arquivo, raiz).expect("aplica");
    assert_eq!(aplicado.caminhos, vec!["client/a.txt", "sub/b.txt"]);
    assert_eq!(arquivo.bytes("/raiz/client/a.txt"), Some(a.to_vec()));
    assert_eq!(arquivo.bytes("/raiz/sub/b.txt"), Some(b.to_vec()));
    assert!(!arquivo.existe(Path::new("/raiz/client/a.txt.wyd-bak")));
    assert!(!arquivo.existe(Path::new("/raiz/client/.a.txt.0.wyd-tmp")));
    assert!(!arquivo.existe(Path::new("/raiz/sub/.b.txt.1.wyd-tmp")));

    let vazio = aplicar_atualizacao::aplicar(
        &manifesto(Vec::new()),
        &mut FonteMemoria::default(),
        &ArquivoMemoria::default(),
        raiz,
    )
    .expect("manifesto vazio");
    assert!(vazio.is_empty());
}

#[test]
fn aplicar_atualizacao_recusa_divergencia_ou_caminho_fora_sem_escrever() {
    let raiz = Path::new("/raiz");
    let arquivo = ArquivoMemoria::default();

    let tamanho = manifesto(vec![entrada("a.txt", b"abc")]);
    let mut fonte = FonteMemoria::default();
    fonte.guardar("a.txt", b"ab");
    assert!(matches!(
        aplicar_atualizacao::aplicar(&tamanho, &mut fonte, &arquivo, raiz),
        Err(aplicar_atualizacao::PatchError::Size { .. })
    ));

    let hash = manifesto(vec![entrada("a.txt", b"abc")]);
    let mut fonte = FonteMemoria::default();
    fonte.guardar("a.txt", b"abd");
    assert!(matches!(
        aplicar_atualizacao::aplicar(&hash, &mut fonte, &arquivo, raiz),
        Err(aplicar_atualizacao::PatchError::Hash { .. })
    ));

    let fora = manifesto(vec![entrada("../fora.txt", b"abc")]);
    let mut fonte = FonteMemoria::default();
    fonte.guardar("../fora.txt", b"abc");
    assert!(matches!(
        aplicar_atualizacao::aplicar(&fora, &mut fonte, &arquivo, raiz),
        Err(aplicar_atualizacao::PatchError::ForaDaRaiz { .. })
    ));

    let ausente = manifesto(vec![entrada("sumiu.txt", b"abc")]);
    let mut fonte = FonteMemoria::default();
    assert!(matches!(
        aplicar_atualizacao::aplicar(&ausente, &mut fonte, &arquivo, raiz),
        Err(aplicar_atualizacao::PatchError::Fonte { .. })
    ));

    assert!(
        arquivo.escritas().is_empty(),
        "recusa não pode escrever na raiz"
    );
}

#[test]
fn aplicar_atualizacao_desfaz_no_meio_da_escrita() {
    let raiz = Path::new("/raiz");
    let manifest = manifesto(vec![
        entrada("a.txt", b"novo a"),
        entrada("b.txt", b"novo b"),
    ]);
    let mut fonte = FonteMemoria::default();
    fonte.guardar("a.txt", b"novo a");
    fonte.guardar("b.txt", b"novo b");
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/raiz/a.txt", b"antigo");
    arquivo.recusar_escrita_contendo(".b.txt.");

    let erro = aplicar_atualizacao::aplicar(&manifest, &mut fonte, &arquivo, raiz)
        .expect_err("segundo arquivo deve falhar");
    assert!(matches!(
        erro,
        aplicar_atualizacao::PatchError::Destino { ref path, .. } if path == "b.txt"
    ));
    assert_eq!(
        arquivo.bytes("/raiz/a.txt"),
        Some(b"antigo".to_vec()),
        "arquivo anterior restaurado"
    );
    assert!(!arquivo.existe(Path::new("/raiz/b.txt")));
    assert!(!arquivo.existe(Path::new("/raiz/a.txt.wyd-bak")));
    assert!(!arquivo.existe(Path::new("/raiz/.a.txt.0.wyd-tmp")));
}

#[test]
fn preparar_configuracao_le_grava_e_guarda_backup_pela_porta() {
    let raiz = Path::new("/raiz");
    let arquivo = ArquivoMemoria::default();

    assert!(matches!(
        preparar_configuracao::ler(raiz, &arquivo),
        Err(ConfigError::Ausente(_))
    ));
    let (padrao, motivo) = preparar_configuracao::ler_ou_padrao(raiz, &arquivo);
    assert_eq!(padrao, ConfigJogo::padrao());
    assert!(motivo.unwrap_or_default().contains("ainda não existe"));

    let mut cfg = ConfigJogo::padrao();
    cfg.definir_som(70).expect("som");
    let primeiro = preparar_configuracao::salvar(raiz, &cfg, &arquivo).expect("salva");
    assert!(primeiro.changed);
    assert!(primeiro.backup.is_none());
    assert_eq!(preparar_configuracao::ler(raiz, &arquivo).expect("lê"), cfg);

    let escritas_antes = arquivo.escritas().len();
    let igual = preparar_configuracao::salvar(raiz, &cfg, &arquivo).expect("regrava");
    assert!(!igual.changed);
    assert!(igual.backup.is_none());
    assert_eq!(
        arquivo.escritas().len(),
        escritas_antes,
        "conteúdo idêntico não é reescrito"
    );

    let mut novo = cfg;
    novo.definir_som(5).expect("som novo");
    let troca = preparar_configuracao::salvar(raiz, &novo, &arquivo).expect("troca");
    assert!(troca.changed);
    let backup = troca.backup.expect("backup");
    assert_eq!(
        arquivo.bytes(&backup.to_string_lossy()),
        Some(cfg.to_bytes()),
        "backup guarda o conteúdo anterior"
    );
    assert_eq!(
        preparar_configuracao::ler(raiz, &arquivo).expect("lê"),
        novo
    );

    let escritas_antes = arquivo.escritas().len();
    arquivo.recusar_leitura_contendo(preparar_configuracao::FILE_NAME);
    assert!(matches!(
        preparar_configuracao::ler(raiz, &arquivo),
        Err(ConfigError::Io(_))
    ));
    let (padrao, motivo) = preparar_configuracao::ler_ou_padrao(raiz, &arquivo);
    assert_eq!(padrao, ConfigJogo::padrao());
    assert!(motivo.unwrap_or_default().contains("recusado"));
    let mut outro = ConfigJogo::padrao();
    outro.definir_som(33).expect("som");
    assert!(matches!(
        preparar_configuracao::salvar(raiz, &outro, &arquivo),
        Err(ConfigError::Io(_))
    ));
    assert_eq!(
        arquivo.escritas().len(),
        escritas_antes,
        "falha de leitura não pode reescrever o arquivo"
    );
}

#[test]
fn preparar_configuracao_corrompida_cai_no_padrao_com_motivo() {
    let raiz = Path::new("/raiz");
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar_path(
        &raiz.join(preparar_configuracao::FILE_NAME),
        &[0xff, 0x00, 0x01],
    );
    let (cfg, motivo) = preparar_configuracao::ler_ou_padrao(raiz, &arquivo);
    assert_eq!(cfg, ConfigJogo::padrao());
    assert!(motivo.unwrap_or_default().contains("recusado"));
}

#[test]
fn abrir_jogo_planeja_e_inicia_pelas_portas() {
    let raiz = Path::new("/jogo");
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/WYD.exe", b"exe");
    let extras = vec!["--mensagem".to_string(), "&&".to_string()];

    let plano =
        abrir_jogo::planejar(&arquivo, raiz, abrir_jogo::EXE_PADRAO, &extras).expect("plano");
    assert_eq!(plano.dir(), raiz);
    assert_eq!(plano.exe(), raiz.join(abrir_jogo::EXE_PADRAO));
    assert_eq!(plano.extras(), extras.as_slice());
    let aparado = abrir_jogo::planejar(&arquivo, raiz, "  WYD.exe  ", &[]).expect("aparado");
    assert_eq!(aparado.exe(), raiz.join(abrir_jogo::EXE_PADRAO));

    let processo = ProcessoFalso::default();
    let aberto = abrir_jogo::abrir(&processo, &plano).expect("abre");
    assert_eq!(
        (aberto.pid, aberto.exe, aberto.dir),
        (4242, raiz.join(abrir_jogo::EXE_PADRAO), raiz.to_path_buf())
    );
    let chamadas = processo.chamadas();
    assert_eq!(chamadas.len(), 1);
    assert_eq!(chamadas[0].0, raiz.join(abrir_jogo::EXE_PADRAO));
    assert_eq!(chamadas[0].1, extras);
    assert_eq!(chamadas[0].2, raiz);

    let direto = abrir_jogo::iniciar(&arquivo, &processo, raiz, abrir_jogo::EXE_PADRAO, &[])
        .expect("inicia");
    assert_eq!(direto.pid, 4242);
    assert_eq!(processo.chamadas().len(), 2);
}

#[test]
fn abrir_jogo_recusa_nome_invalido_ausente_e_falha_de_processo() {
    let raiz = Path::new("/jogo");
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/WYD.exe", b"exe");
    for ruim in ["../WYD.exe", "sub/WYD.exe", "C:\\WYD.exe", "..", "a..b", ""] {
        assert!(
            matches!(
                abrir_jogo::planejar(&arquivo, raiz, ruim, &[]),
                Err(abrir_jogo::JogoError::NomeInvalido(_))
            ),
            "`{ruim}` deveria ser recusado"
        );
    }
    assert!(matches!(
        abrir_jogo::planejar(&arquivo, raiz, "Outro.exe", &[]),
        Err(abrir_jogo::JogoError::Ausente(_))
    ));
    let plano = abrir_jogo::planejar(&arquivo, raiz, abrir_jogo::EXE_PADRAO, &[]).expect("plano");
    let processo = ProcessoFalso::com_falha();
    assert!(matches!(
        abrir_jogo::abrir(&processo, &plano),
        Err(abrir_jogo::JogoError::Io(_))
    ));
    assert!(matches!(
        abrir_jogo::iniciar(
            &ArquivoMemoria::default(),
            &ProcessoFalso::ok(),
            raiz,
            abrir_jogo::EXE_PADRAO,
            &[]
        ),
        Err(abrir_jogo::JogoError::Ausente(_))
    ));
    assert!(matches!(
        abrir_jogo::iniciar(
            &arquivo,
            &ProcessoFalso::com_falha(),
            raiz,
            abrir_jogo::EXE_PADRAO,
            &[]
        ),
        Err(abrir_jogo::JogoError::Io(_))
    ));
}
