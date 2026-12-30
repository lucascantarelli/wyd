//! Parsing, recusa, página e corpos dos comandos da janela sem WebView (`U1`–`U3`).
//!
//! O parser do formulário é o `serde` que a borda Tauri usa para `EntradaConfig`: aqui se
//! prova o campo obrigatório, o campo extra e o erro de entrada. Os corpos dos cinco comandos
//! são chamados direto para provar que usam o estado, chamam o núcleo e recusam valor inválido
//! sem gravar arquivo, sem depender de WebView nem de `tauri::State`.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use wyd_launcher::adaptador::arquivo::ArquivoLocal;
use wyd_launcher::api::{
    self, Api, EntradaConfig, ErroApi, FabricaFonte, ManifestoLocal, Progresso,
    SituacaoIntegridade, EXE_PADRAO,
};
use wyd_launcher::modelo::manifesto::FileEntry;
use wyd_launcher::porta::canais::{FonteCanais, RespostaCanais};
use wyd_launcher::porta::fonte_http::Fonte;
use wyd_launcher::porta::processo::Processo;
use wyd_launcher_ui::adaptador::caminho::{
    arg_valor, pasta_padrao, registrar_log, resolver_exe, resolver_pasta,
};
use wyd_launcher_ui::adaptador::tauri::{jogar_fechando, jogar_fechando_com};
use wyd_launcher_ui::api_local;
use wyd_launcher_ui::comandos::abrir_jogo::{
    jogar_da_tela, jogar_em, jogar_em_com, jogar_em_com_aviso,
};
use wyd_launcher_ui::comandos::atualizar::{atualizar_em_com, atualizar_em_com_aviso};
use wyd_launcher_ui::comandos::configurar::{salvar_da_tela, salvar_em};
use wyd_launcher_ui::comandos::escolher_pasta::{escolher_pasta_em, escolher_pasta_em_com_aviso};
use wyd_launcher_ui::comandos::verificar::{
    estado_do_dir, estado_em, estado_em_com_aviso, logar_integridade, resultado_check,
    sincronizar_canais_na_abertura, AvisoCanais, AVISO_SEM_SIG,
};
use wyd_launcher_ui::erro::MensagemDeErro;
use wyd_launcher_ui::estado::{integridade_dto, EstadoDaTela, IntegridadeDto};

fn tmpdir(tag: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "wyd-ui-comando-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("tmp");
    dir
}

/// `Config.bin` de fixture com versão 7649 e valores explícitos de teste.
const CONFIG_BASE: [u8; 30] = [
    0xe1, 0x1d, 0x07, 0x00, 0x02, 0x00, 0x14, 0x00, 0x14, 0x00, 0xff, 0xff, 0x31, 0x00, 0x02, 0x00,
    0x01, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
];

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

struct FonteCanaisFalha;

impl FonteCanais for FonteCanaisFalha {
    fn obter(&self, _url: &str) -> io::Result<RespostaCanais> {
        Err(io::Error::other("portal fora do ar"))
    }
}

fn gravar_config(dir: &Path) {
    fs::write(dir.join("Config.bin"), CONFIG_BASE).expect("Config.bin");
}

struct FonteFalsa {
    arquivos: BTreeMap<String, Vec<u8>>,
    total: usize,
    indice: usize,
    progresso: Box<dyn FnMut(Progresso)>,
}

impl Fonte for FonteFalsa {
    fn ler(&mut self, arquivo: &FileEntry) -> io::Result<Vec<u8>> {
        let path = &arquivo.path;
        let bytes = self.arquivos.get(path).cloned().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("arquivo ausente na fonte falsa: {path}"),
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

struct ProcessoFalso {
    pid: u32,
}

impl Processo for ProcessoFalso {
    fn iniciar(
        &self,
        _programa: &Path,
        _argumentos: &[String],
        _diretorio: &Path,
    ) -> io::Result<u32> {
        Ok(self.pid)
    }
}

fn api_com_processo_falso(pid: u32) -> Api {
    Api::com_portas(
        Box::new(ArquivoLocal),
        Box::new(ProcessoFalso { pid }),
        Box::new(FabricaFalsa::new(&[])),
        Vec::new(),
    )
    .com_fonte_canais(Box::new(FonteCanaisFixa), URL_CANAIS_TESTE)
}

struct FabricaFalsa {
    arquivos: BTreeMap<String, Vec<u8>>,
}

impl FabricaFalsa {
    fn new(arquivos: &[(&str, &[u8])]) -> Self {
        Self {
            arquivos: arquivos
                .iter()
                .map(|(path, bytes)| ((*path).to_string(), bytes.to_vec()))
                .collect(),
        }
    }
}

impl FabricaFonte for FabricaFalsa {
    fn criar(
        &self,
        total: usize,
        progresso: Box<dyn FnMut(Progresso)>,
    ) -> Result<Box<dyn Fonte>, ErroApi> {
        Ok(Box::new(FonteFalsa {
            arquivos: self.arquivos.clone(),
            total,
            indice: 0,
            progresso,
        }))
    }
}

/// Lê `Config[i]` do `Config.bin` (`short Version; short Config[14]`, 30 bytes).
fn valores(dir: &Path) -> Vec<i16> {
    let bytes = fs::read(dir.join("Config.bin")).expect("config");
    assert_eq!(bytes.len(), 30, "o cliente lê exatamente 30 bytes");
    (0..14)
        .map(|i| i16::from_le_bytes([bytes[2 + i * 2], bytes[3 + i * 2]]))
        .collect()
}

fn integridade(dir: &Path) -> IntegridadeDto {
    let conferencia = api_local().integridade(dir);
    logar_integridade(dir, &conferencia);
    integridade_dto(&conferencia)
}

fn json_valido() -> serde_json::Value {
    serde_json::json!({
        "modo_video": 9,
        "som": 10,
        "musica": 20,
        "brilho": 30,
        "janela": true,
        "dxt": false,
        "cursor": 1,
        "camera_giratoria": true
    })
}

fn entrada_teste() -> EntradaConfig {
    serde_json::from_value(json_valido()).expect("entrada válida")
}

#[test]
fn entrada_config_aceita_os_oito_campos() {
    let entrada = entrada_teste();

    assert_eq!(entrada.modo_video, 9);
    assert_eq!((entrada.som, entrada.musica, entrada.brilho), (10, 20, 30));
    assert!(entrada.janela);
    assert!(!entrada.dxt);
    assert_eq!(entrada.cursor, 1);
    assert!(entrada.camera_giratoria);
}

#[test]
fn campo_obrigatorio_ausente_e_recusado() {
    let mut json = json_valido();
    json.as_object_mut().expect("objeto").remove("som");

    let erro = serde_json::from_value::<EntradaConfig>(json).expect_err("sem som");

    assert!(
        erro.to_string().contains("som"),
        "o erro deve nomear o campo obrigatório: {erro}"
    );
}

#[test]
fn campo_extra_no_formulario_e_recusado() {
    let mut json = json_valido();
    json["teclado"] = serde_json::json!(1);

    let erro = serde_json::from_value::<EntradaConfig>(json).expect_err("campo a mais");

    assert!(
        erro.to_string().contains("teclado"),
        "o erro deve nomear o campo extra: {erro}"
    );
}

#[test]
fn erro_de_entrada_em_campo_conhecido_e_recusado() {
    let mut json = json_valido();
    json["janela"] = serde_json::json!("sim");

    let erro = serde_json::from_value::<EntradaConfig>(json).expect_err("tipo inválido");

    assert!(
        erro.to_string().contains("invalid type") && erro.to_string().contains("boolean"),
        "o erro deve explicar a entrada inválida: {erro}"
    );
}

#[test]
fn comando_salvar_chama_o_nucleo_e_grava_no_disk() {
    let dir = tmpdir("salvar");
    gravar_config(&dir);

    let primeiro = salvar_em(&dir, &entrada_teste()).expect("salvar");
    assert!(primeiro.contains("configuração salva em"), "{primeiro}");
    let bytes = fs::read(dir.join("Config.bin")).expect("Config.bin");
    assert_eq!(bytes.len(), 30);
    assert_eq!(
        i16::from_le_bytes([bytes[2], bytes[3]]),
        9,
        "modo de vídeo na posição que o cliente lê"
    );

    let segundo = salvar_em(&dir, &entrada_teste()).expect("salvar de novo");
    assert!(segundo.contains("nada foi reescrito"), "{segundo}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn comando_salvar_recusa_campo_invalido_sem_gravar() {
    let dir = tmpdir("salvar-invalido");
    gravar_config(&dir);
    let mut entrada = entrada_teste();
    entrada.som = 101;

    let erro = salvar_em(&dir, &entrada).expect_err("som fora da faixa");

    assert!(erro.contains("som"), "o erro deve nomear o campo: {erro}");
    assert!(
        erro.contains("fora da faixa"),
        "o erro deve explicar a recusa: {erro}"
    );
    assert_eq!(
        fs::read(dir.join("Config.bin")).expect("Config.bin"),
        CONFIG_BASE,
        "valor recusado não pode alterar Config.bin"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn salvar_grava_cada_campo_na_posicao_que_o_cliente_le() {
    // `WYD.exe` lê: [0] modo (`0x54a59e`), [2] som (`0x54a365`), [3] música (`0x54a378`),
    // [5] brilho (`0x54a4e2`), [6] cursor (`0x54a52c`), [8] janela (`0x54a3dd`),
    // [10] câmera giratória (`0x54a43d`), [11] DXT (`0x54a4b9`, 0 liga).
    // O que a janela não oferece fica como está no arquivo — inclusive [1], [9] e [13],
    // que o cliente sobrescreve por conta própria.
    let dir = tmpdir("salvar-posicoes");
    let mut base = [0u8; 30];
    base[0] = 0xe1;
    base[1] = 0x1d; // versão 7649, a do cliente medido
    for (indice, valor) in [(1usize, 2i16), (6, 2), (9, 1), (12, 2), (13, 1)] {
        base[2 + indice * 2..4 + indice * 2].copy_from_slice(&valor.to_le_bytes());
    }
    fs::write(dir.join("Config.bin"), base).expect("base");

    let entrada = EntradaConfig {
        modo_video: 9,
        som: 10,
        musica: 20,
        brilho: 30,
        janela: false,
        dxt: true,
        cursor: 1,
        camera_giratoria: true,
    };
    salvar_em(&dir, &entrada).expect("salvar");
    let v = valores(&dir);
    assert_eq!(v[0], 9, "resolução é o índice da tabela do cliente");
    assert_eq!((v[2], v[3]), (10, 20), "som e música");
    assert_eq!(v[5], 30, "brilho");
    assert_eq!(v[8], 0, "tela cheia (o cliente escolhe WS_POPUP com 0)");
    assert_eq!(v[11], 0, "DXT ligado: o cliente liga com 0");
    assert_eq!(v[6], 1, "cursor do sistema");
    assert_eq!(v[10], 1, "câmera giratória ligada");
    assert_eq!((v[1], v[9], v[12], v[13]), (2, 1, 2, 1), "preservados");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn salvar_e_reler_devolve_exatamente_o_que_a_tela_escolheu() {
    // O ciclo do jogador: o formulário escolhe, `salvar_em` grava e a leitura de volta —
    // pelos getters que espelham o que `WYD.exe` aplica — devolve o mesmo escolhido.
    let dir = tmpdir("ida-volta");
    gravar_config(&dir);
    let entrada = EntradaConfig {
        modo_video: 10,
        som: 7,
        musica: 88,
        brilho: 100,
        janela: true,
        dxt: false,
        cursor: 1,
        camera_giratoria: true,
    };
    salvar_em(&dir, &entrada).expect("salvar");

    let estado = estado_do_dir(&dir, EXE_PADRAO);
    assert!(
        estado.avisos.is_empty(),
        "gravado não pode cair no padrão: {:?}",
        estado.avisos
    );
    let config = estado.config.expect("config lida");
    assert_eq!(config.modo_video, 10);
    assert_eq!(config.resolucao, "1600×1200");
    assert_eq!((config.som, config.musica, config.brilho), (7, 88, 100));
    assert!(config.janela);
    assert!(!config.dxt, "desmarcado grava 1, que é DXT desligado");
    assert_eq!(config.cursor, 1, "cursor do sistema");
    assert!(config.camera_giratoria, "câmera giratória ligada");

    // Salvar de novo com a mesma tela não reescreve o arquivo nem mexe no backup.
    let segundo = salvar_em(&dir, &entrada).expect("salvar de novo");
    assert!(segundo.contains("nada foi reescrito"), "{segundo}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn jogar_recusa_cliente_ausente_sem_criar_config() {
    let dir = tmpdir("jogar-sem-exe");
    let erro = jogar_em(&dir, EXE_PADRAO, Some(&entrada_teste())).expect_err("sem exe");
    assert!(erro.contains("cliente não encontrado"), "{erro}");
    assert!(erro.contains(EXE_PADRAO), "{erro}");
    assert!(
        !dir.join("Config.bin").exists(),
        "plano recusado não pode deixar Config.bin na pasta errada"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn jogar_recusa_nome_fora_da_pasta() {
    let dir = tmpdir("jogar-nome");
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let erro = jogar_em(&dir, "../WYD.exe", None).expect_err("nome fora");
    assert!(erro.contains("recusado"), "{erro}");
    assert!(!dir.join("Config.bin").exists());
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn jogar_aplica_a_configuracao_antes_de_abrir() {
    // O arquivo existe mas não é executável: o plano passa, a configuração é gravada e a
    // abertura falha com erro legível — sem panic e sem silêncio.
    let dir = tmpdir("jogar-aplica");
    gravar_config(&dir);
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    fs::write(dir.join("tabela.bin"), b"conteudo").expect("arquivo");
    fs::write(
        dir.join("manifest.json"),
        r#"{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{"path":"tabela.bin","size":8,"sha256":"92359bb294288000958de4f1f20d5778681b14bfe2f0868104f79230942a6984"}]}"#,
    )
    .expect("manifesto");
    let entrada = EntradaConfig {
        modo_video: 8,
        som: 30,
        musica: 40,
        brilho: 55,
        janela: false,
        dxt: false,
        cursor: 2,
        camera_giratoria: false,
    };
    let erro = jogar_em(&dir, EXE_PADRAO, Some(&entrada)).expect_err("não é executável");
    assert!(erro.contains("não foi possível abrir o cliente"), "{erro}");

    let v = valores(&dir);
    assert_eq!(
        (v[0], v[2], v[3], v[5]),
        (8, 30, 40, 55),
        "formulário aplicado"
    );
    assert_eq!(v[8], 0, "janela desmarcada = tela cheia");
    assert_eq!(v[11], 1, "DXT desmarcado = 1 (0 é ligado)");
    assert_eq!(v[6], 2, "cursor do jogo");
    assert_eq!(v[10], 0, "câmera giratória desligada");
    let log = fs::read_to_string(dir.join("WYDLauncher.log")).expect("log");
    assert!(log.contains("jogar:"), "a falha fica registrada: {log}");
    assert!(
        log.contains("integridade: ok (1 arquivo(s), não assinado)"),
        "o Jogar registra a integridade conferida: {log}"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn jogar_com_sucesso_registra_pid_e_configuracao_aplicada() {
    let dir = tmpdir("jogar-ok-config");
    gravar_config(&dir);
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let api = api_com_processo_falso(4242);

    let resposta = jogar_em_com(&api, &dir, EXE_PADRAO, Some(&entrada_teste())).expect("abrir");

    assert_eq!(
        resposta,
        format!(
            "cliente iniciado (PID 4242) em {} — configuração da janela aplicada",
            dir.display()
        )
    );
    assert_eq!(valores(&dir)[0], 9, "formulário gravado antes de abrir");
    let log = fs::read_to_string(dir.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains("jogar: cliente iniciado PID 4242"),
        "o Jogar registra o PID iniciado: {log}"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn jogar_com_sucesso_sem_entrada_nao_aplica_configuracao() {
    let dir = tmpdir("jogar-ok-sem-config");
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let api = api_com_processo_falso(5151);

    let resposta = jogar_em_com(&api, &dir, EXE_PADRAO, None).expect("abrir");

    assert_eq!(
        resposta,
        format!("cliente iniciado (PID 5151) em {}", dir.display())
    );
    assert!(
        !dir.join("Config.bin").exists(),
        "sem formulário o Jogar não grava Config.bin"
    );
    let log = fs::read_to_string(dir.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains("jogar: cliente iniciado PID 5151"),
        "o Jogar registra o PID iniciado: {log}"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn jogar_nao_abre_com_integridade_divergente() {
    let dir = tmpdir("jogar-divergente");
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    fs::write(
        dir.join("manifest.json"),
        r#"{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{"path":"faltando.bin","size":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]}"#,
    )
    .expect("manifesto");
    let erro = jogar_em(&dir, EXE_PADRAO, Some(&entrada_teste())).expect_err("divergente");
    assert!(erro.contains("não abre"), "{erro}");
    assert!(
        !dir.join("Config.bin").exists(),
        "integridade reprovada não grava configuração"
    );
    let log = fs::read_to_string(dir.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains("integridade: divergente (1 de 1)"),
        "o Jogar registra a divergência conferida: {log}"
    );
    fs::remove_dir_all(&dir).ok();
}

/// A página é estática (`web/`, sem bundler): HTML, CSS e JS são arquivos separados.
/// Sem estes testes, um campo, id, rótulo ou comando poderia divergir entre os três
/// arquivos e passaria despercebido sem uma WebView.
const PAGINA: &str = include_str!("../web/index.html");
const ESTILO: &str = include_str!("../web/estilo.css");
const TELA_JS: &str = include_str!("../web/tela.js");

/// Chaves do objeto que `entradaDaTela()` devolve, na ordem em que aparecem.
fn chaves_do_formulario(fonte: &str) -> Vec<String> {
    let inicio = fonte.find("function entradaDaTela()").expect("função");
    let corpo_inicio = inicio + fonte[inicio..].find('{').expect("chave") + 1;
    let corpo_fim = corpo_inicio + fonte[corpo_inicio..].find("\n  }").expect("fim");
    let mut chaves: Vec<String> = fonte[corpo_inicio..corpo_fim]
        .lines()
        .filter_map(|linha| {
            let linha = linha.trim();
            let (chave, _) = linha.split_once(':')?;
            let chave = chave.trim();
            // A última propriedade do objeto não tem vírgula final.
            let valida =
                !chave.is_empty() && chave.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            valida.then(|| chave.to_string())
        })
        .collect();
    chaves.sort();
    chaves
}

fn ids_no_html(html: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut resto = html;
    while let Some(pos) = resto.find("id=\"") {
        let depois = &resto[pos + 4..];
        let Some(fim) = depois.find('"') else {
            break;
        };
        ids.push(depois[..fim].to_string());
        resto = &depois[fim + 1..];
    }
    ids.sort();
    ids.dedup();
    ids
}

fn ids_usados_pelo_js(js: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut resto = js;
    while let Some(pos) = resto.find("$(\"") {
        let depois = &resto[pos + 3..];
        let Some(fim) = depois.find('"') else {
            break;
        };
        ids.push(depois[..fim].to_string());
        resto = &depois[fim + 1..];
    }
    ids.sort();
    ids.dedup();
    ids
}

#[test]
fn pagina_envia_exatamente_os_oito_campos_do_comando() {
    // O conjunto da tela e o do `EntradaConfig` são o mesmo, campo a campo: o que a
    // página não manda fica como está no `Config.bin` e o que ela mandar a mais é recusado.
    let mut esperado = vec![
        "brilho".to_string(),
        "camera_giratoria".to_string(),
        "cursor".to_string(),
        "dxt".to_string(),
        "janela".to_string(),
        "modo_video".to_string(),
        "musica".to_string(),
        "som".to_string(),
    ];
    esperado.sort();
    assert_eq!(chaves_do_formulario(TELA_JS), esperado);

    // Cada chave tem um controle na página (ids diferentes dos nomes do DTO: `modo_video`
    // é o `<select id="modo">`).
    for id in [
        "modo",
        "som",
        "musica",
        "brilho",
        "janela",
        "dxt",
        "cursor",
        "camera-giratoria",
    ] {
        assert!(
            PAGINA.contains(&format!("id=\"{id}\"")),
            "a página não tem o controle {id}"
        );
    }
}

#[test]
fn pagina_nao_oferece_campo_que_o_cliente_forca_ou_ignora() {
    // `Config[1]`, `[9]` e `[13]` o cliente sobrescreve; `[4]`, `[7]` e `[12]` não são
    // oferecidos (`[12]`, teclado, tem faixa provada mas não significado). Nenhum vira controle.
    for id in [
        "suavizacao",
        "interface",
        "camera",
        "teclado",
        "demo",
        "efeitos",
    ] {
        assert!(
            !PAGINA.contains(&format!("id=\"{id}\"")),
            "a página oferece {id}, que o cliente não aceita como escolha"
        );
    }
}

#[test]
fn faixa_dos_controles_bate_com_a_faixa_que_o_comando_aceita() {
    // Slider fora da faixa do cliente faria o `definir_*` recusar no clique de Salvar.
    for id in ["som", "musica", "brilho"] {
        assert!(
            PAGINA.contains(&format!("id=\"{id}\" type=\"range\" min=\"0\" max=\"100\"")),
            "o slider {id} não declara a faixa 0..100 do cliente"
        );
    }
    // A lista de resolução é a tabela do cliente, entregue pelo `estado` — não uma lista
    // fixa na página.
    assert!(TELA_JS.contains("(estado.modos || [])"));
    // O cursor só tem os dois valores que o cliente distingue (`1` sistema, `2` jogo).
    assert!(
        PAGINA.contains("Cursor do sistema") && PAGINA.contains("Cursor do jogo"),
        "o select de cursor não oferece as duas opções que o cliente distingue"
    );
}

#[test]
fn pagina_separa_estrutura_estilo_e_comportamento() {
    assert!(PAGINA.contains("<link rel=\"stylesheet\" href=\"estilo.css\">"));
    assert!(PAGINA.contains("<script src=\"tela.js\" defer></script>"));
    assert_eq!(
        PAGINA.matches("<script").count(),
        1,
        "um único script externo"
    );
    assert!(PAGINA.find("<style").is_none(), "CSS inline proibido");
    assert!(PAGINA.find("style=\"").is_none(), "estilo inline proibido");
    for evento in ["onclick=", "oninput=", "onchange=", "onsubmit="] {
        assert!(
            !PAGINA.contains(evento),
            "evento inline {evento} impede separar o comportamento"
        );
    }
    let inicio = PAGINA.find("<script").expect("script");
    let apos_tag = inicio + PAGINA[inicio..].find('>').expect("tag") + 1;
    let fim = PAGINA.find("</script>").expect("fim do script");
    assert!(
        PAGINA[apos_tag..fim].trim().is_empty(),
        "o conteúdo do script deve estar em tela.js"
    );
    assert!(ESTILO.contains(":root") && ESTILO.contains(".jogar"));
    assert!(TELA_JS.contains("async function carregar()"));
    assert!(TELA_JS.contains("function entradaDaTela()"));
}

#[test]
fn pagina_usa_ids_existentes_e_rotulos_nos_controles() {
    let ids = ids_no_html(PAGINA);
    let usados = ids_usados_pelo_js(TELA_JS);
    assert!(!usados.is_empty(), "o JS deve buscar elementos da página");
    for id in &usados {
        assert!(
            ids.contains(id),
            "tela.js usa o id {id}, que não existe no HTML"
        );
    }
    for id in [
        "modo",
        "som",
        "musica",
        "brilho",
        "cursor",
        "janela",
        "dxt",
        "camera-giratoria",
    ] {
        assert!(ids.contains(&id.to_string()), "controle ausente: {id}");
        assert!(
            PAGINA.contains(&format!("for=\"{id}\"")),
            "o controle {id} não tem rótulo associado"
        );
    }
    assert!(PAGINA.contains("<main id=\"conteudo\" tabindex=\"-1\""));
}

#[test]
fn acessibilidade_de_foco_status_e_movimento() {
    assert!(PAGINA.contains("lang=\"pt-BR\""));
    assert!(PAGINA.contains("href=\"#conteudo\""), "link para pular");
    assert!(PAGINA.contains("aria-describedby=\"pasta\""));
    assert!(PAGINA.contains("aria-label=\"Progresso do download do patch\""));
    assert!(
        PAGINA.matches("role=\"status\"").count() >= 4,
        "selo, integridade, progresso e status anunciam mudanças"
    );
    assert!(
        PAGINA.matches("aria-live=\"polite\"").count() >= 4,
        "as regiões dinâmicas precisam de aria-live"
    );
    assert!(ESTILO.contains(":focus-visible"));
    assert!(ESTILO.contains(".pular:focus"));
    assert!(ESTILO.contains("@media (prefers-reduced-motion: reduce)"));
    assert!(TELA_JS.contains("aria-busy"));
    assert!(TELA_JS.contains("aria-valuetext"));
}

#[test]
fn pagina_chama_os_cinco_comandos_e_nao_expoe_credencial() {
    for comando in ["estado", "salvar", "jogar", "atualizar", "escolher_pasta"] {
        assert!(
            TELA_JS.contains(&format!("IPC(\"{comando}\"")),
            "a página não chama o comando {comando}"
        );
    }
    assert!(TELA_JS.contains("\"patch-progresso\""));
    let fontes = format!("{PAGINA}\n{ESTILO}\n{TELA_JS}").to_lowercase();
    for proibido in ["token", "senha", "password", "secret", "chave privada"] {
        assert!(
            !fontes.contains(proibido),
            "a página contém termo sensível: {proibido}"
        );
    }
}

#[test]
fn campo_a_mais_no_formulario_e_recusado() {
    let extra = serde_json::json!({
        "modo_video": 3,
        "som": 10,
        "musica": 20,
        "brilho": 30,
        "janela": true,
        "dxt": false,
        "teclado": 1
    });
    let erro = serde_json::from_value::<EntradaConfig>(extra).expect_err("campo a mais");
    assert!(erro.to_string().contains("teclado"), "{erro}");
}

#[test]
fn argumento_vem_depois_da_flag() {
    let args = vec![
        "WYDLauncher".to_string(),
        "--dir".to_string(),
        "C:/jogo".to_string(),
    ];
    assert_eq!(arg_valor(&args, "--dir").as_deref(), Some("C:/jogo"));
    assert_eq!(arg_valor(&args, "--exe"), None);
}

#[test]
fn flag_sem_valor_nao_engole_a_proxima_flag() {
    let args = vec![
        "WYDLauncher".to_string(),
        "--exe".to_string(),
        "--check".to_string(),
    ];
    assert_eq!(arg_valor(&args, "--exe"), None);
}

#[test]
fn registrar_log_ignora_pasta_inexistente() {
    let base = tmpdir("log-sem-pasta");
    let inexistente = base.join("nao-existe");

    registrar_log(&inexistente, "mensagem sem pasta");

    assert!(!inexistente.exists());
    fs::remove_dir_all(&base).ok();
}

#[test]
fn pasta_padrao_e_a_pasta_do_executavel_atual() {
    let exe = std::env::current_exe().expect("executável de teste");
    let pai = exe.parent().expect("pai do executável");

    assert_eq!(pasta_padrao(), pai);
}

#[test]
fn resolver_pasta_e_exe_leem_os_argumentos() {
    let args = vec![
        "WYDLauncher".to_string(),
        "--dir".to_string(),
        "C:/jogo".to_string(),
        "--exe".to_string(),
        "Outro.exe".to_string(),
    ];

    assert_eq!(resolver_pasta(&args), PathBuf::from("C:/jogo"));
    assert_eq!(resolver_exe(&args), "Outro.exe");
}

#[test]
fn resolver_pasta_e_exe_caem_no_padrao_com_valor_vazio_ou_ausente() {
    let pasta_esperada = match std::env::var("WYD_LAUNCHER_DIR") {
        Ok(valor) if !valor.is_empty() => PathBuf::from(valor),
        _ => pasta_padrao(),
    };
    let exe_esperado = match std::env::var("WYD_LAUNCHER_EXE") {
        Ok(valor) if !valor.is_empty() => valor,
        _ => EXE_PADRAO.to_string(),
    };
    let sem_flag = vec!["WYDLauncher".to_string(), "--check".to_string()];
    let vazio = vec![
        "WYDLauncher".to_string(),
        "--dir".to_string(),
        String::new(),
    ];
    let flag_no_fim = vec!["WYDLauncher".to_string(), "--dir".to_string()];
    let exe_vazio = vec![
        "WYDLauncher".to_string(),
        "--exe".to_string(),
        String::new(),
    ];
    let exe_flag = vec![
        "WYDLauncher".to_string(),
        "--exe".to_string(),
        "--check".to_string(),
    ];

    assert_eq!(resolver_pasta(&sem_flag), pasta_esperada);
    assert_eq!(resolver_pasta(&vazio), pasta_esperada);
    assert_eq!(resolver_pasta(&flag_no_fim), pasta_esperada);
    assert_eq!(arg_valor(&flag_no_fim, "--dir"), None);
    assert_eq!(resolver_exe(&sem_flag), exe_esperado);
    assert_eq!(resolver_exe(&exe_vazio), exe_esperado);
    assert_eq!(resolver_exe(&exe_flag), exe_esperado);
}

#[test]
fn modos_do_dto_seguem_a_tabela_do_cliente() {
    // A lista da janela é a tabela do `WYD.exe` (`0x54a062`–`0x54a1a2`): o índice 2 pede
    // 1600×900 com 255 bits (a descrição avisa) e o 6 é o primeiro de 32 bits.
    let dir = tmpdir("modos");
    let estado = estado_do_dir(&dir, EXE_PADRAO);
    assert_eq!(estado.modos.len(), 11);
    assert_eq!(estado.modos[1].descricao, "1600×900 · padrão do desktop");
    assert_eq!(estado.modos[5].descricao, "640×480 · 32 bits");
    assert_eq!(estado.modos[0].descricao, "640×480 · 16 bits");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn estado_de_pasta_nova_nao_inventa_config_e_avisa() {
    let dir = tmpdir("novo");
    let estado = estado_do_dir(&dir, EXE_PADRAO);
    assert!(!estado.executavel_presente);
    assert_eq!(estado.integridade.estado, "ausente");
    assert_eq!(estado.modos.len(), 11);
    assert!(
        estado.config.is_none(),
        "o launcher não traz config do cliente"
    );
    assert!(
        estado.avisos.iter().any(|a| a.contains("Config.bin")),
        "avisos: {:?}",
        estado.avisos
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn estado_mostra_config_real_e_executavel_presente() {
    let dir = tmpdir("com-cliente");
    gravar_config(&dir);
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    salvar_em(
        &dir,
        &EntradaConfig {
            modo_video: 3,
            som: 90,
            musica: 20,
            brilho: 30,
            janela: true,
            dxt: false,
            cursor: 1,
            camera_giratoria: false,
        },
    )
    .expect("config");

    let estado = estado_do_dir(&dir, EXE_PADRAO);
    assert!(estado.executavel_presente);
    let config = estado.config.expect("config lida");
    assert_eq!(config.resolucao, "1024×768");
    assert_eq!(config.som, 90);
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn integridade_legada_nao_duplica_o_aviso_na_pagina() {
    // O detalhe da integridade tem etiqueta própria; repeti-lo em `avisos` fazia a página
    // desenhar a mesma frase duas vezes (visto na captura de 2026-12-05).
    let dir = tmpdir("aviso-sem-duplicata");
    fs::write(dir.join("manifest.txt"), b"legado").expect("manifest.txt");
    let estado = estado_do_dir(&dir, EXE_PADRAO);
    assert!(
        estado.integridade.detalhe.contains("formato legado"),
        "detalhe: {}",
        estado.integridade.detalhe
    );
    assert!(
        !estado.avisos.iter().any(|a| a.contains("formato legado")),
        "avisos repetem a integridade: {:?}",
        estado.avisos
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn manifesto_em_formato_legado_nao_reprova_o_jogador() {
    let dir = tmpdir("manifesto-legado");
    fs::write(dir.join("manifest.txt"), "build 7662\nprotocol 12000\n").expect("manifesto");
    let conferencia = integridade(&dir);
    assert_eq!(conferencia.estado, "ausente");
    assert!(conferencia.detalhe.contains("legado"));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn manifesto_json_invalido_retorna_invalido() {
    let dir = tmpdir("manifesto-json-invalido");
    fs::write(dir.join("manifest.json"), "{nao json").expect("manifesto");
    let conferencia = integridade(&dir);
    assert_eq!(conferencia.estado, "invalido");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn manifesto_json_com_arquivo_ausente_retorna_divergente() {
    let dir = tmpdir("manifesto-json-divergente");
    fs::write(
        dir.join("manifest.json"),
        r#"{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{"path":"faltando.bin","size":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]}"#,
    )
    .expect("manifesto");
    let conferencia = integridade(&dir);
    assert_eq!(conferencia.estado, "divergente");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn manifesto_valido_vira_confiavel_para_atualizar() {
    // O botão Atualizar depende deste contrato: só manifesto aprovado na forma (e, quando
    // há chave embutida, na assinatura) chega à API fina de atualização.
    let dir = tmpdir("manifesto-confiavel");
    let bytes = b"conteudo";
    fs::write(dir.join("tabela.bin"), bytes).expect("arquivo");
    let json = format!(
        r#"{{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{{"path":"tabela.bin","size":{},"sha256":"{}","url":"https://exemplo.invalid/tabela.bin"}}]}}"#,
        bytes.len(),
        "92359bb294288000958de4f1f20d5778681b14bfe2f0868104f79230942a6984"
    );
    fs::write(dir.join("manifest.json"), &json).expect("manifesto");

    match api_local().manifesto(&dir) {
        ManifestoLocal::Confiavel {
            manifesto,
            assinado,
            ..
        } => {
            assert!(!assinado, "build dev não embute chave pública");
            assert_eq!(manifesto.files.len(), 1);
            assert_eq!(manifesto.files[0].path, "tabela.bin");
            assert!(manifesto.files[0].url.is_some(), "o patch precisa da url");
        }
        _ => panic!("manifesto válido deveria ser confiável"),
    }
    assert_eq!(integridade(&dir).estado, "ok");
    fs::remove_dir_all(&dir).ok();

    // O log do Atualizar cobre manifesto inválido e `.sig` ausente sem reler o arquivo.
    let dir_invalido = tmpdir("atualizar-log-invalido");
    fs::write(dir_invalido.join("manifest.json"), "{nao json").expect("manifesto");
    let erro = atualizar_em_com(&api_local(), &dir_invalido, |_| {}).expect_err("inválido");
    assert!(erro.starts_with("manifesto reprovado:"), "{erro}");
    let log = fs::read_to_string(dir_invalido.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains("integridade: manifesto inválido:"),
        "o Atualizar registra o manifesto inválido: {log}"
    );
    fs::remove_dir_all(&dir_invalido).ok();

    let dir_sem_sig = tmpdir("atualizar-log-sem-sig");
    let json = r#"{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{"path":"tabela.bin","size":8,"sha256":"92359bb294288000958de4f1f20d5778681b14bfe2f0868104f79230942a6984"}]}"#;
    fs::write(dir_sem_sig.join("manifest.json"), json).expect("manifesto");
    let chave = api::PublicKey {
        key_id: "default".to_string(),
        hex: include_str!("../../wyd-launcher/tests/fixtures/assinatura/chave-publica.hex")
            .trim()
            .to_string(),
    };
    let api_assinada = Api::com_portas(
        Box::new(ArquivoLocal),
        Box::new(ProcessoFalso { pid: 0 }),
        Box::new(FabricaFalsa::new(&[])),
        vec![chave],
    )
    .com_fonte_canais(Box::new(FonteCanaisFixa), URL_CANAIS_TESTE);
    let erro = atualizar_em_com(&api_assinada, &dir_sem_sig, |_| {})
        .expect_err("manifesto sem url falha antes de baixar");
    assert!(erro.contains("fonte do patch falhou"), "{erro}");
    let log = fs::read_to_string(dir_sem_sig.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains(AVISO_SEM_SIG),
        "o aviso de .sig ausente fica no log do Atualizar: {log}"
    );
    assert!(
        log.contains("atualizar: 1 arquivo(s) declarados (assinado)"),
        "o Atualizar registra o manifesto confiável sem .sig: {log}"
    );
    fs::remove_dir_all(&dir_sem_sig).ok();
}

#[test]
fn atualizar_aplica_patch_registra_progresso_e_log() {
    let dir = tmpdir("atualizar-sucesso");
    let bytes: &[u8] = b"conteudo";
    let json = r#"{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{"path":"tabela.bin","size":8,"sha256":"92359bb294288000958de4f1f20d5778681b14bfe2f0868104f79230942a6984","url":"https://exemplo.invalid/tabela.bin"}]}"#;
    fs::write(dir.join("manifest.json"), json).expect("manifesto");
    let api = Api::com_portas(
        Box::new(ArquivoLocal),
        Box::new(ProcessoFalso { pid: 0 }),
        Box::new(FabricaFalsa::new(&[("tabela.bin", bytes)])),
        Vec::new(),
    )
    .com_fonte_canais(Box::new(FonteCanaisFixa), URL_CANAIS_TESTE);
    let vistos: Rc<RefCell<Vec<api::Progresso>>> = Rc::new(RefCell::new(Vec::new()));
    let destino = Rc::clone(&vistos);

    let resposta = atualizar_em_com(&api, &dir, move |progresso| {
        destino.borrow_mut().push(progresso);
    })
    .expect("patch aplicado");

    assert_eq!(resposta, "patch aplicado: 1 arquivo(s) — tabela.bin");
    assert_eq!(
        fs::read(dir.join("tabela.bin"))
            .expect("tabela.bin")
            .as_slice(),
        bytes
    );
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
    let log = fs::read_to_string(dir.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains("atualizar: 1 arquivo(s) declarados (não assinado)"),
        "{log}"
    );
    assert!(log.contains("atualizar: 1 arquivo(s) aplicado(s)"), "{log}");
    assert!(!log.contains(AVISO_SEM_SIG), "{log}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn atualizar_sem_manifesto_nao_registra_integridade() {
    let dir = tmpdir("atualizar-sem-manifesto");

    let erro = atualizar_em_com(&api_local(), &dir, |_| {}).expect_err("sem manifesto");

    assert!(erro.starts_with("sem manifesto para atualizar:"), "{erro}");
    assert!(
        !dir.join("WYDLauncher.log").exists(),
        "erro sem registro de integridade não cria log"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn manifesto_json_sem_chave_retorna_nao_assinado() {
    // Sem WYD_MANIFEST_PUBLIC_KEY embutida, a conferência cai em "não assinado"
    // mas ainda tenta hashes (aqui o arquivo está ausente → divergente, não ok).
    // Apenas garante que a ausência de chave não derruba o launcher.
    let dir = tmpdir("manifesto-json-nao-assinado");
    fs::remove_dir_all(&dir).ok();
    fs::create_dir_all(&dir).expect("tmp");
    let conferencia = integridade(&dir);
    assert_eq!(conferencia.estado, "ausente");
    fs::remove_dir_all(&dir).ok();

    // Com chave embutida e `.sig` ausente, o aviso continua no log da UI.
    let dir = tmpdir("assinatura-ausente-log");
    logar_integridade(
        &dir,
        &api::Integridade {
            situacao: SituacaoIntegridade::Ok,
            detalhe: "1 arquivo(s) íntegro(s) (assinado)".to_string(),
            arquivos: 1,
            divergencias: 0,
            assinado: true,
            assinatura_ausente: true,
        },
    );
    let log = fs::read_to_string(dir.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains("integridade: manifest.json sem .sig (não assinado)"),
        "o aviso de .sig ausente fica registrado: {log}"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn captura_ecap_preserva_serverlist_e_sn_sem_sincronizar_canais() {
    let dir = tmpdir("captura-ecap");
    gravar_config(&dir);
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let serverlist = vec![0x5a; 7040];
    let sn = b"sn-ecap".to_vec();
    fs::write(dir.join("serverlist.bin"), &serverlist).expect("serverlist");
    fs::write(dir.join("sn.bin"), &sn).expect("sn");
    let api = api_com_processo_falso(8181).sem_sincronizacao_canais();
    assert!(!api.sincronizacao_canais_ativa());

    let aviso = sincronizar_canais_na_abertura(&api, &dir);
    assert!(aviso.is_none());
    assert_eq!(
        fs::read(dir.join("serverlist.bin")).expect("serverlist"),
        serverlist
    );
    assert_eq!(fs::read(dir.join("sn.bin")).expect("sn"), sn);
    let log = fs::read_to_string(dir.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains("sincronização preservada"),
        "o log deve registrar a preservação: {log}"
    );

    let resposta = jogar_em_com(&api, &dir, EXE_PADRAO, None).expect("jogar");
    assert!(resposta.contains("PID 8181"), "{resposta}");
    assert_eq!(
        fs::read(dir.join("serverlist.bin")).expect("serverlist"),
        serverlist
    );
    assert_eq!(fs::read(dir.join("sn.bin")).expect("sn"), sn);
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn falha_de_canais_na_abertura_vira_aviso_do_estado() {
    let dir = tmpdir("canais-abertura");
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let api =
        api_com_processo_falso(1).com_fonte_canais(Box::new(FonteCanaisFalha), URL_CANAIS_TESTE);

    let aviso = sincronizar_canais_na_abertura(&api, &dir).expect("falha deve gerar aviso");
    assert!(aviso.contains("portal fora do ar"), "{aviso}");
    let log = fs::read_to_string(dir.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains(&aviso),
        "o aviso fica registrado no log: {log}"
    );

    let guardado = AvisoCanais::novo(Some(aviso.clone()));
    let texto = guardado.texto().expect("aviso guardado");
    let mut tela = EstadoDaTela::carregando(&dir, EXE_PADRAO);
    let estado = estado_em_com_aviso(&mut tela, Some(&texto)).expect("estado da janela");
    assert!(
        estado.avisos.iter().any(|a| a == &aviso),
        "avisos: {:?}",
        estado.avisos
    );
    assert!(
        tela.estado()
            .expect("pronta")
            .avisos
            .iter()
            .any(|a| a == &aviso),
        "o DTO concluído guarda o aviso"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn trocar_de_pasta_limpa_aviso_de_canais_da_pasta_anterior() {
    let dir1 = tmpdir("aviso-pasta-1");
    let dir2 = tmpdir("aviso-pasta-2");
    fs::write(dir1.join(EXE_PADRAO), b"exe falso").expect("exe");
    fs::write(dir2.join(EXE_PADRAO), b"exe falso").expect("exe");
    let mut tela = EstadoDaTela::carregando(&dir1, EXE_PADRAO);
    estado_em(&mut tela).expect("estado");
    let aviso = AvisoCanais::novo(Some(
        "canais: sincronização falhou: portal fora do ar".to_string(),
    ));

    let dto = escolher_pasta_em_com_aviso(&mut tela, Some(dir2.clone()), Some(&aviso))
        .expect("trocar pasta");

    assert!(
        aviso.texto().is_none(),
        "o aviso não pode ficar preso à pasta antiga"
    );
    assert!(
        !dto.avisos.iter().any(|a| a.starts_with("canais:")),
        "o estado da nova pasta não pode repetir o aviso antigo: {:?}",
        dto.avisos
    );

    let aviso_cancelado = AvisoCanais::novo(Some(
        "canais: sincronização falhou: portal fora do ar".to_string(),
    ));
    let dto = escolher_pasta_em_com_aviso(&mut tela, None, Some(&aviso_cancelado))
        .expect("cancelar pasta");
    assert!(
        aviso_cancelado.texto().is_some(),
        "cancelar o diálogo preserva o aviso da pasta atual"
    );
    assert!(
        dto.avisos.iter().any(|a| a.starts_with("canais:")),
        "o aviso da pasta atual continua no estado: {:?}",
        dto.avisos
    );
    fs::remove_dir_all(&dir1).ok();
    fs::remove_dir_all(&dir2).ok();
}

#[test]
fn sync_posterior_limpa_aviso_de_canais() {
    let dir = tmpdir("sync-posterior");
    gravar_config(&dir);
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let aviso = AvisoCanais::novo(Some(
        "canais: sincronização falhou: portal fora do ar".to_string(),
    ));
    let api_falha =
        api_com_processo_falso(7000).com_fonte_canais(Box::new(FonteCanaisFalha), URL_CANAIS_TESTE);
    let _ = jogar_em_com_aviso(&api_falha, &dir, EXE_PADRAO, None, Some(&aviso))
        .expect_err("sync falho");
    assert!(aviso.texto().is_some(), "sync que falha não limpa o aviso");

    let api = api_com_processo_falso(7171);
    jogar_em_com_aviso(&api, &dir, EXE_PADRAO, Some(&entrada_teste()), Some(&aviso))
        .expect("jogar sincroniza canais");
    assert!(aviso.texto().is_none(), "o sync do Jogar limpa o aviso");
    fs::remove_dir_all(&dir).ok();

    let dir = tmpdir("sync-posterior-atualizar");
    let bytes: &[u8] = b"conteudo";
    let json = r#"{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{"path":"tabela.bin","size":8,"sha256":"92359bb294288000958de4f1f20d5778681b14bfe2f0868104f79230942a6984","url":"https://exemplo.invalid/tabela.bin"}]}"#;
    fs::write(dir.join("manifest.json"), json).expect("manifesto");
    let api = Api::com_portas(
        Box::new(ArquivoLocal),
        Box::new(ProcessoFalso { pid: 0 }),
        Box::new(FabricaFalsa::new(&[("tabela.bin", bytes)])),
        Vec::new(),
    )
    .com_fonte_canais(Box::new(FonteCanaisFixa), URL_CANAIS_TESTE);
    let aviso = AvisoCanais::novo(Some(
        "canais: sincronização falhou: portal fora do ar".to_string(),
    ));
    atualizar_em_com_aviso(&api, &dir, Some(&aviso), |_| {}).expect("atualizar");
    assert!(aviso.texto().is_none(), "o sync do Atualizar limpa o aviso");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn comando_estado_transiciona_e_recarrega_config_real() {
    let dir = tmpdir("estado-em");
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let mut tela = EstadoDaTela::carregando(&dir, EXE_PADRAO);

    let inicial = estado_em(&mut tela).expect("carga inicial");
    assert!(
        inicial.config.is_none(),
        "sem Config.bin não inventa padrão"
    );
    assert!(
        inicial.avisos.iter().any(|a| a.contains("Config.bin")),
        "avisos: {:?}",
        inicial.avisos
    );
    assert!(inicial.executavel_presente);
    assert!(!tela.esta_carregando());
    assert_eq!(tela.dir(), dir.as_path());
    assert_eq!(tela.exe(), EXE_PADRAO);

    gravar_config(&dir);
    salvar_em(&dir, &entrada_teste()).expect("salvar por fora");
    let recarregado = estado_em(&mut tela).expect("recarregar");
    assert_eq!(recarregado.config.as_ref().expect("config").modo_video, 9);
    assert_eq!(tela.estado(), Some(&recarregado));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn comando_escolher_pasta_troca_pasta_e_preserva_exe() {
    let dir1 = tmpdir("escolher-1");
    fs::write(dir1.join(EXE_PADRAO), b"exe falso").expect("exe");
    let mut tela = EstadoDaTela::carregando(&dir1, EXE_PADRAO);
    estado_em(&mut tela).expect("pronta");

    let dir2 = tmpdir("escolher-2");
    let dto = escolher_pasta_em(&mut tela, Some(dir2.clone())).expect("trocar pasta");

    assert_eq!(dto.pasta, dir2.display().to_string());
    assert!(!dto.executavel_presente);
    assert!(!tela.esta_carregando());
    assert_eq!(tela.dir(), dir2.as_path());
    assert_eq!(tela.exe(), EXE_PADRAO, "preserva o executável");
    let log = fs::read_to_string(dir2.join("WYDLauncher.log")).expect("log");
    assert!(
        log.contains(&format!("pasta do jogo alterada para {}", dir2.display())),
        "{log}"
    );
    fs::remove_dir_all(&dir1).ok();
    fs::remove_dir_all(&dir2).ok();
}

#[test]
fn comando_escolher_pasta_cancelado_recarrega_pasta_atual() {
    let dir = tmpdir("escolher-cancelado");
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let mut tela = EstadoDaTela::carregando(&dir, EXE_PADRAO);
    let inicial = estado_em(&mut tela).expect("estado");
    assert!(inicial.config.is_none());

    gravar_config(&dir);
    salvar_em(&dir, &entrada_teste()).expect("salvar por fora");
    let atualizado = escolher_pasta_em(&mut tela, None).expect("cancelado recarrega");

    assert_eq!(atualizado.config.as_ref().expect("config").modo_video, 9);
    assert_eq!(atualizado.pasta, dir.display().to_string());
    assert_eq!(tela.dir(), dir.as_path());
    assert_eq!(tela.estado(), Some(&atualizado));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn comando_escolher_pasta_recusa_troca_durante_carga() {
    let dir1 = tmpdir("escolher-carga-1");
    let dir2 = tmpdir("escolher-carga-2");
    let mut tela = EstadoDaTela::carregando(&dir1, EXE_PADRAO);

    let erro = escolher_pasta_em(&mut tela, Some(dir2.clone())).expect_err("durante carga");

    assert!(erro.contains("não é possível trocar a pasta"), "{erro}");
    assert!(tela.esta_carregando());
    assert_eq!(tela.dir(), dir1.as_path());
    assert!(
        !dir2.join("WYDLauncher.log").exists(),
        "recusa não registra troca"
    );
    fs::remove_dir_all(&dir1).ok();
    fs::remove_dir_all(&dir2).ok();
}

#[test]
fn comando_salvar_usa_pasta_do_estado() {
    let dir = tmpdir("salvar-da-tela");
    gravar_config(&dir);
    let mut tela = EstadoDaTela::carregando(&dir, EXE_PADRAO);
    estado_em(&mut tela).expect("estado");

    let resposta = salvar_da_tela(&tela, &entrada_teste()).expect("salvar da tela");

    assert!(resposta.contains("configuração salva em"), "{resposta}");
    let bytes = fs::read(dir.join("Config.bin")).expect("Config.bin");
    assert_eq!(bytes.len(), 30);
    assert_eq!(i16::from_le_bytes([bytes[2], bytes[3]]), 9);
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn comando_jogar_fecha_janela_no_sucesso() {
    let dir = tmpdir("jogar-fecha-ok");
    gravar_config(&dir);
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let mut tela = EstadoDaTela::carregando(&dir, EXE_PADRAO);
    estado_em(&mut tela).expect("estado");
    let api = api_com_processo_falso(6161);
    let fechou = Cell::new(false);

    let resposta = jogar_fechando_com(&api, &tela, Some(&entrada_teste()), || {
        fechou.set(true);
    })
    .expect("abrir");

    assert!(fechou.get(), "a janela fecha depois que o cliente inicia");
    assert!(resposta.contains("PID 6161"), "{resposta}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn comando_jogar_mantem_janela_aberta_no_erro() {
    let dir = tmpdir("jogar-nao-fecha-erro");
    let mut tela = EstadoDaTela::carregando(&dir, EXE_PADRAO);
    estado_em(&mut tela).expect("estado");
    let fechou = Cell::new(false);

    let erro = jogar_fechando(&tela, Some(&entrada_teste()), || {
        fechou.set(true);
    })
    .expect_err("sem exe");

    assert!(!fechou.get(), "em erro a janela continua aberta");
    assert!(erro.contains("cliente não encontrado"), "{erro}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn comando_jogar_usa_pasta_e_exe_do_estado() {
    let dir = tmpdir("jogar-da-tela");
    let mut tela = EstadoDaTela::carregando(&dir, EXE_PADRAO);
    estado_em(&mut tela).expect("estado");

    let erro = jogar_da_tela(&tela, Some(&entrada_teste())).expect_err("sem exe");

    assert!(erro.contains("cliente não encontrado"), "{erro}");
    assert!(erro.contains(EXE_PADRAO), "{erro}");
    assert!(!dir.join("Config.bin").exists());
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn comando_check_resume_estado_e_reprova_executavel_ausente() {
    let dir = tmpdir("check");
    let estado = estado_do_dir(&dir, EXE_PADRAO);
    let (saida, ok) = resultado_check(&estado);
    assert!(!ok, "pasta sem executável reprova: {saida}");
    assert!(saida.contains("executável: WYD.exe (AUSENTE)"), "{saida}");
    assert!(saida.contains("integridade: ausente"), "{saida}");
    assert!(saida.contains("aviso:"), "{saida}");

    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let estado = estado_do_dir(&dir, EXE_PADRAO);
    let (saida, ok) = resultado_check(&estado);
    assert!(
        ok,
        "executável presente e integridade ausente aprova: {saida}"
    );
    assert!(saida.contains("executável: WYD.exe (presente)"), "{saida}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn modulos_de_comando_nao_fazem_io_direto() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/comandos");
    let mut arquivos: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("ler comandos")
        .filter_map(Result::ok)
        .map(|entrada| entrada.path())
        .filter(|caminho| caminho.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    arquivos.sort();
    assert!(
        arquivos.len() >= 5,
        "esperava os cinco comandos: {arquivos:?}"
    );
    let proibidos = [
        "std::fs",
        "std::env",
        "std::net",
        "std::process",
        "tauri::",
        "reqwest::",
    ];
    for arquivo in arquivos {
        let texto = fs::read_to_string(&arquivo).expect("ler comando");
        for (numero, linha) in texto.lines().enumerate() {
            let codigo = linha.trim();
            if codigo.starts_with("//") {
                continue;
            }
            for proibido in proibidos {
                assert!(
                    !codigo.contains(proibido),
                    "{}:{} usa `{proibido}`: {codigo}",
                    arquivo.display(),
                    numero + 1
                );
            }
        }
    }
}

#[test]
fn mensagem_de_erro_e_curta_e_tem_codigo_estavel() {
    let elevacao = MensagemDeErro::de(&ErroApi::ElevacaoNecessaria);
    assert_eq!(elevacao.codigo(), "elevacao-necessaria");
    assert!(elevacao.texto().contains("elevação (UAC)"), "{elevacao:?}");
    assert_eq!(
        elevacao.registro_jogo(),
        "jogar: erro 740 (elevação exigida)"
    );
    assert_eq!(elevacao.registro_integridade(), None);

    let divergente = MensagemDeErro::de(&ErroApi::IntegridadeDivergente {
        detalhe: "1 de 1 arquivo divergente".to_string(),
    });
    assert_eq!(divergente.codigo(), "integridade-divergente");
    assert!(divergente.texto().contains("não abre"), "{divergente:?}");
    assert!(
        divergente.registro_jogo().contains("não abre"),
        "{divergente:?}"
    );
    assert_eq!(divergente.registro_integridade(), None);
}

#[test]
fn mensagem_de_manifesto_centraliza_registros_e_codigo() {
    let invalido = MensagemDeErro::de(&ErroApi::ManifestoInvalido {
        detalhe: "json inválido".to_string(),
    });
    assert_eq!(invalido.codigo(), "manifesto-invalido");
    assert_eq!(invalido.texto(), "manifesto reprovado: json inválido");
    assert_eq!(
        invalido.registro_integridade(),
        Some("integridade: json inválido")
    );
    assert_eq!(
        invalido.registro_atualizar(),
        "atualizar: manifesto reprovado: json inválido"
    );

    let ausente = MensagemDeErro::de(&ErroApi::ManifestoAusente {
        detalhe: "sem manifesto".to_string(),
    });
    assert_eq!(ausente.codigo(), "manifesto-ausente");
    assert_eq!(ausente.registro_integridade(), None);
    assert!(ausente.registro_atualizar().starts_with("atualizar:"));
}

#[test]
fn mensagem_de_erro_de_configuracao_usa_codigo_estavel() {
    let dir = tmpdir("erro-config");
    gravar_config(&dir);
    let mut entrada = entrada_teste();
    entrada.som = 101;
    let erro = api_local()
        .salvar(&dir, &entrada)
        .expect_err("som fora da faixa");
    let mensagem = MensagemDeErro::de(&erro);

    assert_eq!(mensagem.codigo(), "configuracao");
    assert!(mensagem.texto().contains("som"), "{mensagem:?}");
    assert!(mensagem.registro_integridade().is_none());
    assert!(mensagem.registro_atualizar().starts_with("atualizar:"));
    fs::remove_dir_all(&dir).ok();
}
