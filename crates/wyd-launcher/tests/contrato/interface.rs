//! Contrato da API fina (`L5`): a janela fala só com `wyd_launcher::api`, recebe erro e
//! progresso tipados e pode ser exercitada com dublês de arquivo, processo e fonte.
//!
//! Nada aqui abre socket, processo real ou janela: os dublês vivem em memória e a varredura
//! final lê todos os fontes versionados da UI (`src/**/*.rs`).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::rc::Rc;

use wyd_launcher::api::{
    Api, EntradaConfig, ErroApi, FabricaFonte, JogoAberto, ManifestoLocal, Progresso,
    SituacaoIntegridade,
};
use wyd_launcher::dominio::assinatura::PublicKey;
use wyd_launcher::dominio::integridade::sha256_hex;
use wyd_launcher::modelo::configuracao::ConfigJogo;
use wyd_launcher::modelo::manifesto::FileEntry;
use wyd_launcher::porta::canais::{FonteCanais, RespostaCanais};
use wyd_launcher::porta::fonte_http::Fonte;

use super::aplicacao::{ArquivoMemoria, ProcessoFalso};

const URL_CANAIS_TESTE: &str = "https://canais.invalid/api/canais";

struct FonteCanaisFixa;

impl FonteCanais for FonteCanaisFixa {
    fn obter(&self, _url: &str) -> io::Result<RespostaCanais> {
        Ok(RespostaCanais {
            corpo: r#"{"list_version":"teste","channels":[]}"#.to_string(),
            url_final: URL_CANAIS_TESTE.to_string(),
        })
    }
}

fn config_bytes() -> Vec<u8> {
    ConfigJogo::com_valores([7, 2, 20, 20, -1, 49, 2, 1, 1, 1, 0, 0, 0, 1])
        .expect("fixture")
        .to_bytes()
}

struct FonteFalsa {
    arquivos: BTreeMap<String, Vec<u8>>,
    total: usize,
    indice: usize,
    progresso: Box<dyn FnMut(Progresso)>,
}

impl Fonte for FonteFalsa {
    fn ler(&mut self, arquivo: &FileEntry) -> io::Result<Vec<u8>> {
        let bytes = self.arquivos.get(&arquivo.path).cloned().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("arquivo ausente na fonte falsa: {}", arquivo.path),
            )
        })?;
        self.indice += 1;
        (self.progresso)(Progresso {
            indice: self.indice,
            total: self.total,
            path: arquivo.path.clone(),
            recebidos: bytes.len() as u64,
            bytes: arquivo.size,
        });
        Ok(bytes)
    }
}

struct FabricaFalsa {
    arquivos: BTreeMap<String, Vec<u8>>,
    totais: RefCell<Vec<usize>>,
}

impl FabricaFalsa {
    fn new(arquivos: &[(&str, &[u8])]) -> Self {
        Self {
            arquivos: arquivos
                .iter()
                .map(|(path, bytes)| ((*path).to_string(), bytes.to_vec()))
                .collect(),
            totais: RefCell::new(Vec::new()),
        }
    }
}

impl FabricaFonte for FabricaFalsa {
    fn criar(
        &self,
        total: usize,
        progresso: Box<dyn FnMut(Progresso)>,
    ) -> Result<Box<dyn Fonte>, ErroApi> {
        self.totais.borrow_mut().push(total);
        Ok(Box::new(FonteFalsa {
            arquivos: self.arquivos.clone(),
            total,
            indice: 0,
            progresso,
        }))
    }
}

fn entrada_teste() -> EntradaConfig {
    EntradaConfig {
        modo_video: 9,
        som: 10,
        musica: 20,
        brilho: 30,
        janela: false,
        dxt: true,
        cursor: 1,
        camera_giratoria: true,
    }
}

fn manifesto_json(arquivos: &[(&str, &[u8], &str)]) -> String {
    let files: Vec<String> = arquivos
        .iter()
        .map(|(path, bytes, url)| {
            format!(
                r#"{{"path":"{path}","size":{},"sha256":"{}","url":"{url}"}}"#,
                bytes.len(),
                sha256_hex(bytes)
            )
        })
        .collect();
    format!(
        r#"{{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{}]}}"#,
        files.join(",")
    )
}

fn ler_fixture(nome: &str) -> String {
    let caminho = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/assinatura")
        .join(nome);
    std::fs::read_to_string(&caminho).unwrap_or_else(|erro| panic!("{nome}: {erro}"))
}

fn api_com(
    arquivo: ArquivoMemoria,
    processo: ProcessoFalso,
    fabrica: FabricaFalsa,
    chaves: Vec<PublicKey>,
) -> Api {
    Api::com_portas(
        Box::new(arquivo),
        Box::new(processo),
        Box::new(fabrica),
        chaves,
    )
    .com_fonte_canais(Box::new(FonteCanaisFixa), URL_CANAIS_TESTE)
}

#[test]
fn manifesto_confia_assinatura_valida_e_recusa_assinatura_ruim() {
    let dir = Path::new("/jogo");
    // O manifesto do fixture não traz `key_id`; sem identificador o núcleo usa "default",
    // o mesmo fallback que a janela aplicava antes de delegar a confiança à API fina.
    let chave = PublicKey {
        key_id: "default".to_string(),
        hex: ler_fixture("chave-publica.hex").trim().to_string(),
    };
    let json = ler_fixture("manifest.json");
    let sig = ler_fixture("manifest.json.sig");

    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/manifest.json", json.as_bytes());
    arquivo.guardar("/jogo/manifest.json.sig", sig.as_bytes());
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        vec![chave.clone()],
    );
    match api.manifesto(dir) {
        ManifestoLocal::Confiavel {
            assinado,
            assinatura_ausente,
            ..
        } => {
            assert!(assinado, "chave injetada deve selar como assinado");
            assert!(!assinatura_ausente);
        }
        outro => panic!("assinatura do fixture deveria ser confiável: {outro:?}"),
    }
    assert_eq!(
        api.integridade(dir).situacao,
        SituacaoIntegridade::Divergente,
        "depois de confiar na assinatura, a conferência de hash continua no núcleo"
    );

    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/manifest.json", json.as_bytes());
    let mut corrompida = sig;
    let primeiro = corrompida.remove(0);
    corrompida.insert(0, if primeiro == '0' { '1' } else { '0' });
    arquivo.guardar("/jogo/manifest.json.sig", corrompida.as_bytes());
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        vec![chave.clone()],
    );
    match api.manifesto(dir) {
        ManifestoLocal::Invalido(detalhe) => {
            assert!(detalhe.contains("assinatura inválida"), "{detalhe}");
        }
        outro => panic!("assinatura corrompida deveria reprovar: {outro:?}"),
    }
    let erro = match api.preparar_atualizacao(dir) {
        Err(erro) => erro,
        Ok(_) => panic!("manifesto inválido não prepara atualização"),
    };
    assert!(matches!(erro, ErroApi::ManifestoInvalido { .. }));
    assert!(erro.to_string().starts_with("manifesto reprovado:"));

    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/manifest.json", json.as_bytes());
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        vec![chave.clone()],
    );
    match api.manifesto(dir) {
        ManifestoLocal::Confiavel {
            assinado,
            assinatura_ausente,
            ..
        } => {
            assert!(assinado);
            assert!(assinatura_ausente);
        }
        outro => panic!("manifesto sem .sig deveria ser confiável com aviso: {outro:?}"),
    }
    let plano = api.preparar_atualizacao(dir).expect("plano sem .sig");
    assert!(plano.assinado());
    assert!(plano.assinatura_ausente());
    let integridade = api.integridade(dir);
    assert!(integridade.assinado);
    assert!(integridade.assinatura_ausente);
    assert_eq!(integridade.selo(), "assinado");

    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/manifest.json", &[0xff, 0xfe]);
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        vec![chave.clone()],
    );
    match api.manifesto(dir) {
        ManifestoLocal::Invalido(detalhe) => {
            assert!(detalhe.contains("manifesto ilegível"), "{detalhe}");
        }
        outro => panic!("UTF-8 inválido no manifesto deveria reprovar: {outro:?}"),
    }

    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/manifest.json", json.as_bytes());
    arquivo.guardar("/jogo/manifest.json.sig", &[0xff]);
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        vec![chave],
    );
    match api.manifesto(dir) {
        ManifestoLocal::Invalido(detalhe) => {
            assert!(detalhe.contains("assinatura ilegível"), "{detalhe}");
        }
        outro => panic!("UTF-8 inválido na assinatura deveria reprovar: {outro:?}"),
    }
}

#[test]
fn estado_e_configuracao_passam_pelas_portas_e_tipam_o_erro() {
    let dir = Path::new("/jogo");
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/WYD.exe", b"exe");
    arquivo.guardar("/jogo/Config.bin", &config_bytes());
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        Vec::new(),
    );

    let estado = api.estado(dir, "WYD.exe");
    assert!(estado.executavel_presente);
    assert_eq!(estado.integridade.situacao, SituacaoIntegridade::Ausente);
    assert_eq!(estado.modos.len(), 11);

    let entrada = entrada_teste();
    let primeiro = api.salvar(dir, &entrada).expect("salvar");
    assert!(primeiro.changed);
    let segundo = api.salvar(dir, &entrada).expect("salvar de novo");
    assert!(!segundo.changed);
    let estado = api.estado(dir, "WYD.exe");
    assert!(estado.avisos.is_empty(), "gravação não pode cair no padrão");
    let config = estado.config.expect("config lida");
    assert_eq!(config.modo_video, 9);
    assert_eq!(config.resolucao, "1280×1024");
    assert_eq!((config.som, config.musica, config.brilho), (10, 20, 30));
    assert!(!config.janela);
    assert!(config.dxt);
    assert_eq!(config.cursor, 1);
    assert!(config.camera_giratoria);

    let mut invalida = entrada.clone();
    invalida.som = 101;
    let erro = match api.salvar(dir, &invalida) {
        Err(erro) => erro,
        Ok(_) => panic!("som fora da faixa deveria falhar"),
    };
    assert!(matches!(erro, ErroApi::Configuracao(_)));
}

#[test]
fn jogar_usa_as_portas_e_devolve_erros_tipados() {
    let dir = Path::new("/jogo");
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/WYD.exe", b"exe");
    arquivo.guardar("/jogo/Config.bin", &config_bytes());
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        Vec::new(),
    );
    let observadas = Rc::new(RefCell::new(Vec::new()));
    let destino = Rc::clone(&observadas);
    let aberto: JogoAberto = api
        .jogar_com_observador(dir, "WYD.exe", Some(&entrada_teste()), move |conferencia| {
            destino.borrow_mut().push(conferencia.situacao)
        })
        .expect("abrir");
    assert_eq!(*observadas.borrow(), vec![SituacaoIntegridade::Ausente]);
    assert_eq!(aberto.pid, 4242);
    assert!(aberto.configuracao_aplicada);
    assert_eq!(aberto.dir, Path::new("/jogo"));
    let estado = api.estado(dir, "WYD.exe");
    assert_eq!(
        estado.config.expect("config").modo_video,
        9,
        "Jogar gravou o formulário"
    );

    let arquivo = ArquivoMemoria::default();
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        Vec::new(),
    );
    let erro = match api.jogar(dir, "WYD.exe", Some(&entrada_teste())) {
        Err(erro) => erro,
        Ok(_) => panic!("executável ausente deveria falhar no plano"),
    };
    assert!(matches!(erro, ErroApi::Plano(_)));
    assert!(!api.estado(dir, "WYD.exe").avisos.is_empty());

    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/WYD.exe", b"exe");
    arquivo.guardar(
        "/jogo/manifest.json",
        manifesto_json(&[(
            "faltando.bin",
            b"abc",
            "https://exemplo.invalid/faltando.bin",
        )])
        .as_bytes(),
    );
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        Vec::new(),
    );
    let observadas = Rc::new(RefCell::new(Vec::new()));
    let destino = Rc::clone(&observadas);
    let erro =
        match api.jogar_com_observador(dir, "WYD.exe", Some(&entrada_teste()), move |conferencia| {
            destino.borrow_mut().push(conferencia.situacao)
        }) {
            Err(erro) => erro,
            Ok(_) => panic!("integridade divergente não abre"),
        };
    assert_eq!(
        *observadas.borrow(),
        vec![SituacaoIntegridade::Divergente],
        "a conferência é observada uma única vez antes da recusa"
    );
    match erro {
        ErroApi::IntegridadeDivergente { detalhe } => {
            assert!(detalhe.contains("divergente"), "{detalhe}");
        }
        outro => panic!("erro tipado esperado: {outro}"),
    }

    for (codigo, esperado_elevacao) in [(740, true), (5, false)] {
        let arquivo = ArquivoMemoria::default();
        arquivo.guardar("/jogo/WYD.exe", b"exe");
        let processo = ProcessoFalso::com_erro(codigo);
        let api = api_com(arquivo, processo, FabricaFalsa::new(&[]), Vec::new());
        let erro = match api.jogar(dir, "WYD.exe", None) {
            Err(erro) => erro,
            Ok(_) => panic!("processo com erro {codigo} não abre"),
        };
        if esperado_elevacao {
            assert!(matches!(erro, ErroApi::ElevacaoNecessaria));
            assert!(erro.to_string().contains("elevação"));
        } else {
            assert!(matches!(erro, ErroApi::Abertura(_)));
        }
    }

    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/WYD.exe", b"exe");
    let processo = ProcessoFalso::ok();
    let api = api_com(arquivo, processo, FabricaFalsa::new(&[]), Vec::new());
    api.jogar(dir, "WYD.exe", None).expect("abrir sem config");
}

#[test]
fn atualizacao_emite_progresso_tipado_e_aplica_pela_fonte_falsa() {
    let dir = Path::new("/jogo");
    let bytes = b"conteudo";
    let json = manifesto_json(&[("tabela.bin", bytes, "https://exemplo.invalid/tabela.bin")]);
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/manifest.json", json.as_bytes());
    let fabrica = FabricaFalsa::new(&[("tabela.bin", bytes)]);
    let api = api_com(arquivo, ProcessoFalso::ok(), fabrica, Vec::new());

    let plano = api.preparar_atualizacao(dir).expect("plano");
    assert_eq!(plano.total(), 1);
    assert!(!plano.assinado());

    let vistos: Rc<RefCell<Vec<Progresso>>> = Rc::new(RefCell::new(Vec::new()));
    let destino = Rc::clone(&vistos);
    let aplicado = api
        .aplicar_atualizacao(&plano, dir, move |progresso| {
            destino.borrow_mut().push(progresso);
        })
        .expect("aplicar");
    assert_eq!(aplicado.caminhos, vec!["tabela.bin".to_string()]);
    let vistos = vistos.borrow();
    assert_eq!(vistos.len(), 1);
    assert_eq!(
        (
            vistos[0].indice,
            vistos[0].total,
            vistos[0].path.as_str(),
            vistos[0].recebidos,
            vistos[0].bytes
        ),
        (1, 1, "tabela.bin", bytes.len() as u64, bytes.len() as u64)
    );
    assert_eq!(
        api.integridade(dir).situacao,
        SituacaoIntegridade::Ok,
        "o patch aplicado pela fonte falsa deixou o arquivo íntegro"
    );
}

#[test]
fn atualizacao_tipa_manifesto_ausente_invalido_e_patch() {
    let dir = Path::new("/jogo");
    let arquivo = ArquivoMemoria::default();
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        Vec::new(),
    );
    let erro = match api.preparar_atualizacao(dir) {
        Err(erro) => erro,
        Ok(_) => panic!("sem manifesto não prepara"),
    };
    assert!(matches!(erro, ErroApi::ManifestoAusente { .. }));
    assert_eq!(
        erro.to_string(),
        "sem manifesto para atualizar: sem manifesto local: nada a conferir"
    );

    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/manifest.json", b"{nao json");
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[]),
        Vec::new(),
    );
    let erro = match api.preparar_atualizacao(dir) {
        Err(erro) => erro,
        Ok(_) => panic!("JSON inválido não prepara"),
    };
    assert!(matches!(erro, ErroApi::ManifestoInvalido { .. }));
    assert!(erro
        .to_string()
        .starts_with("manifesto reprovado: manifesto inválido:"));

    let json = manifesto_json(&[(
        "tabela.bin",
        b"conteudo",
        "https://exemplo.invalid/tabela.bin",
    )]);
    let arquivo = ArquivoMemoria::default();
    arquivo.guardar("/jogo/manifest.json", json.as_bytes());
    arquivo.guardar("/jogo/tabela.bin", b"antigo");
    let api = api_com(
        arquivo,
        ProcessoFalso::ok(),
        FabricaFalsa::new(&[("tabela.bin", b"errado")]),
        Vec::new(),
    );
    let plano = api.preparar_atualizacao(dir).expect("plano");
    let erro = match api.aplicar_atualizacao(&plano, dir, |_| {}) {
        Err(erro) => erro,
        Ok(_) => panic!("hash divergente deveria falhar no patch"),
    };
    assert!(matches!(erro, ErroApi::Patch(_)));
    assert_eq!(
        api.integridade(dir).situacao,
        SituacaoIntegridade::Divergente,
        "arquivo antigo permanece quando o patch é recusado"
    );
}

/// Procura o símbolo proibido sem confundir prefixos de outros nomes
/// (`abrir_jogo::` não é o módulo antigo `jogo::`).
fn contem_proibido(codigo: &str, proibido: &str) -> bool {
    codigo.match_indices(proibido).any(|(posicao, _)| {
        let antes = codigo[..posicao].chars().next_back();
        !antes.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

#[test]
fn ui_so_importa_a_api_fina_e_nao_decide_confianca_nem_patch() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ui = raiz.join("../wyd-launcher-ui/src");
    let arquivos = super::modelo_dominio::arquivos_rust(&ui);
    assert!(!arquivos.is_empty(), "esperava fontes da UI");
    let proibidos = [
        "TrustStore",
        "verify::",
        "patch::aplicar",
        "FonteHttp",
        "config_jogo",
        "manifest::",
        "signature::",
        "http::",
        "jogo::",
        "sha256_hex",
    ];
    let mut texto = String::new();
    for arquivo in arquivos {
        let nome = super::modelo_dominio::relativo(raiz, &arquivo);
        let conteudo = std::fs::read_to_string(&arquivo).expect("ler fonte da UI");
        for (numero, linha) in conteudo.lines().enumerate() {
            let codigo = linha.trim();
            if codigo.starts_with("//") {
                continue;
            }
            for proibido in proibidos {
                assert!(
                    !contem_proibido(codigo, proibido),
                    "{nome}:{} usa `{proibido}`: {codigo}",
                    numero + 1
                );
            }
        }
        texto.push_str(&conteudo);
        texto.push('\n');
    }
    assert!(
        texto.contains("Api::local_com_chaves_publicas"),
        "a UI deve obter a API local com as chaves embutidas"
    );
    assert!(
        texto.contains("preparar_atualizacao") && texto.contains("aplicar_atualizacao"),
        "a atualização deve passar pela API fina"
    );
}
