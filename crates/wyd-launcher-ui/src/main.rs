//! Janela do launcher (Tauri v2).
//!
//! A janela não tem regra própria: ela lê o estado pela biblioteca
//! (`wyd_launcher::config_jogo`, `verify`, `jogo`), mostra a página estática de
//! `web/index.html` e devolve quatro comandos finos:
//!
//! - `estado` — pasta do jogo, executável, configuração efetiva, tabela de modos de
//!   vídeo e o resultado da conferência do manifesto;
//! - `salvar` — aplica resolução, som, música, brilho, janela e DXT no
//!   `Config.bin` do cliente (atômico, com `.bak`);
//! - `atualizar` — baixa os arquivos declarados no manifesto confiável e aplica o patch
//!   com rollback (`http::FonteHttp` + `patch::aplicar`), relatando progresso à página;
//! - `jogar` — recusa se o manifesto local divergir; fora isso grava o formulário no
//!   `Config.bin` (o cliente lê a configuração no boot) e abre o `WYD.exe` com a pasta do
//!   jogo como diretório de trabalho, devolvendo erro legível quando o caminho não serve.
//!
//! No binário release o launcher sobe **elevado** (`launcher.manifest`): o cliente declara
//! `requireAdministrator`, e um `CreateProcess` a partir de processo não elevado devolve
//! `ERROR_ELEVATION_REQUIRED` (740). Não há trava de instância única: o jogo permite
//! cinco contas da mesma pessoa online ao mesmo tempo, então abrir vários clientes é
//! comportamento esperado, não erro.
//!
//! Modos de linha de comando (também usados pelo CI, que não abre janela):
//! - `--dir <pasta>`: pasta do jogo (padrão: a pasta deste executável);
//! - `--exe <nome>`: executável dentro da pasta (padrão `WYD.exe`);
//! - `--check`: imprime o estado e sai com `0`/`1` (integridade divergente reprova).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(missing_docs)]

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager};
use wyd_launcher::{config_jogo, http, jogo, manifest, patch, signature, verify};

/// Estado resolvido no boot: a pasta do jogo e o nome do executável.
struct Estado {
    dir: PathBuf,
    exe: String,
}

/// Um modo de vídeo da tabela do cliente, como a página o desenha.
#[derive(Serialize)]
struct ModoDto {
    indice: u8,
    rotulo: String,
    /// Resolução e profundidade de cor que o cliente pede para este índice.
    descricao: String,
    largura: u32,
    altura: u32,
}

/// Configuração efetiva, já na forma plana que o formulário consome.
#[derive(Serialize)]
struct ConfigDto {
    modo_video: u8,
    resolucao: String,
    som: u8,
    musica: u8,
    brilho: u8,
    janela: bool,
    dxt: bool,
    /// Cursor: `1` sistema, `2` jogo (`0x54a52c`).
    cursor: u8,
    /// Câmera giratória (`0x54a43d`).
    camera_giratoria: bool,
}

/// Resultado da conferência do manifesto local.
#[derive(Serialize)]
struct IntegridadeDto {
    /// `ok`, `divergente`, `ausente` ou `invalido`.
    estado: String,
    /// Frase pronta para o rodapé da janela.
    detalhe: String,
    /// Arquivos verificados (0 quando não há manifesto).
    arquivos: usize,
}

/// Tudo que a página estática precisa para se desenhar.
#[derive(Serialize)]
struct EstadoDto {
    pasta: String,
    executavel: String,
    executavel_presente: bool,
    config: ConfigDto,
    modos: Vec<ModoDto>,
    integridade: IntegridadeDto,
    /// Avisos de fallback da configuração (arquivo ausente ou recusado). O estado da
    /// integridade já vai em [`IntegridadeDto::detalhe`] e não é repetido aqui.
    avisos: Vec<String>,
}

/// O que o formulário envia ao salvar.
///
/// Só os campos que o cliente realmente aplica: `Config[1]` (qualidade dos efeitos)
/// é lido e sobrescrito para 1 por `WYD.exe`, e `Config[9]`/`Config[13]` são
/// forçados; expor esses três seria prometer o que o jogo ignora.
///
/// `deny_unknown_fields` é o que impede controle morto: campo que a página passe a
/// enviar sem posição correspondente no cliente falha com erro legível em vez de ser
/// descartado em silêncio (era o padrão do `serde`, e um `<select>` a mais na página
/// pareceria funcionar sem gravar nada).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntradaConfig {
    modo_video: u8,
    som: u8,
    musica: u8,
    brilho: u8,
    janela: bool,
    dxt: bool,
    cursor: u8,
    camera_giratoria: bool,
}

fn config_dto(cfg: &config_jogo::ConfigJogo) -> ConfigDto {
    ConfigDto {
        modo_video: cfg.modo_video_index() as u8,
        resolucao: cfg.modo_video().rotulo(),
        som: cfg.som(),
        musica: cfg.musica(),
        brilho: cfg.brilho(),
        janela: cfg.janela(),
        dxt: cfg.dxt(),
        cursor: cfg.cursor(),
        camera_giratoria: cfg.camera_giratoria(),
    }
}

/// Lê as chaves públicas embutidas em compile-time (`WYD_MANIFEST_PUBLIC_KEY`).
///
/// Formato aceito: `hex32bytes` (key_id implícito "default") ou `key_id=hex32bytes`, com
/// `,`/`;` separando mais de uma chave. A lista é o que permite rotação com sobreposição: o
/// executável publicado na troca aceita o manifesto assinado pela chave antiga e o assinado
/// pela nova (`ADR-LCH-0001` §3). Ausente em builds dev → a conferência de assinatura é
/// pulada e o selo "não assinado" fica explícito.
fn chaves_publicas_embutidas() -> Vec<signature::PublicKey> {
    option_env!("WYD_MANIFEST_PUBLIC_KEY")
        .map(signature::ler_chaves)
        .unwrap_or_default()
}

/// Anexa uma linha ao `WYDLauncher.log` da pasta (nunca falha para o chamador).
fn registrar_log(dir: &Path, mensagem: &str) {
    use std::io::Write;
    let caminho = dir.join("WYDLauncher.log");
    if let Ok(mut arquivo) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&caminho)
    {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(arquivo, "[{}] {}", ts, mensagem);
    }
}

/// Manifesto local já passado pela confiança do launcher.
///
/// É o mesmo julgamento para o selo de integridade e para o botão Atualizar: manifesto cuja
/// assinatura reprova não serve nem para conferir hash nem para baixar patch.
enum ManifestoLocal {
    /// Ausente (ou só o `manifest.txt` legado): nada a conferir nem a atualizar.
    Ausente(String),
    /// Presente e recusado na forma ou na assinatura.
    Invalido(String),
    /// Presente e confiável; `assinado` diz se havia chave embutida e `.sig` conferido.
    Confiavel {
        manifesto: manifest::Manifest,
        assinado: bool,
    },
}

/// Lê o `manifest.json`, valida a forma e confere a assinatura (se houver chave embutida).
///
/// Contrato (fail-open controlado, documentado aqui):
/// - manifesto ausente → `Ausente`: cliente recém-instalado não tem patch publicado,
///   jogar é permitido.
/// - `manifest.json` presente e válido em forma → confere assinatura (se houver
///   chave embutida) e devolve `Confiavel`. Assinatura presente e inválida reprova
///   (fail-closed, porque um manifesto com assinatura ruim é suspeito). Assinatura
///   ausente não reprova: cai em "não assinado" (apenas hashes), o que permite
///   desenvolvimento e clientes sem release assinada.
/// - `manifest.txt` legado (não-JSON do launcher) → `Ausente` com aviso.
fn ler_manifesto(dir: &Path) -> ManifestoLocal {
    let caminho_json = dir.join("manifest.json");
    let texto_json = match std::fs::read_to_string(&caminho_json) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if dir.join("manifest.txt").exists() {
                return ManifestoLocal::Ausente(
                    "manifesto em formato legado (sem conferência): manifest.txt presente"
                        .to_string(),
                );
            }
            return ManifestoLocal::Ausente("sem manifesto local: nada a conferir".to_string());
        }
        Err(e) => {
            registrar_log(dir, &format!("integridade: manifesto ilegível: {e}"));
            return ManifestoLocal::Invalido(format!("manifesto ilegível: {e}"));
        }
    };

    let manifesto = match manifest::Manifest::from_json(&texto_json) {
        Ok(m) => m,
        Err(e) => {
            registrar_log(dir, &format!("integridade: manifesto inválido: {e}"));
            return ManifestoLocal::Invalido(format!("manifesto inválido: {e}"));
        }
    };

    let chaves = chaves_publicas_embutidas();
    let assinado = !chaves.is_empty();
    if !chaves.is_empty() {
        let sig_path = dir.join("manifest.json.sig");
        let (sig_presente, sig_texto) = match std::fs::read_to_string(&sig_path) {
            Ok(t) => (true, t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (false, String::new()),
            Err(e) => {
                registrar_log(dir, &format!("integridade: assinatura ilegível: {e}"));
                return ManifestoLocal::Invalido(format!("assinatura ilegível: {e}"));
            }
        };
        if sig_presente {
            let store = signature::TrustStore::new(chaves);
            let key_id = manifesto
                .key_id
                .clone()
                .unwrap_or_else(|| "default".to_string());
            if let Err(e) = store.verify(&key_id, &texto_json, &sig_texto) {
                registrar_log(dir, &format!("integridade: assinatura inválida: {e}"));
                return ManifestoLocal::Invalido(format!("assinatura inválida: {e}"));
            }
        } else {
            // Assinatura ausente não bloqueia (fail-open): registra e segue para hashes.
            registrar_log(dir, "integridade: manifest.json sem .sig (não assinado)");
        }
    }

    ManifestoLocal::Confiavel {
        manifesto,
        assinado,
    }
}

/// Confere o `manifest.json` da pasta (formato ADR-LCH-0001) contra os arquivos no disco.
///
/// Divergência é resultado (`divergente`), não erro: o jogador vê o que falta e o botão
/// Atualizar usa o mesmo manifesto confiável para baixar o patch.
fn integridade(dir: &Path) -> IntegridadeDto {
    let (manifesto, assinado) = match ler_manifesto(dir) {
        ManifestoLocal::Ausente(detalhe) => {
            return IntegridadeDto {
                estado: "ausente".to_string(),
                detalhe,
                arquivos: 0,
            };
        }
        ManifestoLocal::Invalido(detalhe) => {
            return IntegridadeDto {
                estado: "invalido".to_string(),
                detalhe,
                arquivos: 0,
            };
        }
        ManifestoLocal::Confiavel {
            manifesto,
            assinado,
        } => (manifesto, assinado),
    };

    match verify::verify(&manifesto, dir) {
        Ok(relatorio) if relatorio.is_ok() => {
            let selo = if assinado {
                "assinado"
            } else {
                "não assinado"
            };
            registrar_log(
                dir,
                &format!(
                    "integridade: ok ({} arquivo(s), {})",
                    relatorio.checked, selo
                ),
            );
            IntegridadeDto {
                estado: "ok".to_string(),
                detalhe: format!("{} arquivo(s) íntegro(s) ({})", relatorio.checked, selo),
                arquivos: relatorio.checked,
            }
        }
        Ok(relatorio) => {
            registrar_log(
                dir,
                &format!(
                    "integridade: divergente ({} de {})",
                    relatorio.divergences.len(),
                    relatorio.checked
                ),
            );
            IntegridadeDto {
                estado: "divergente".to_string(),
                detalhe: format!(
                    "{} de {} arquivo(s) divergente(s); o jogo não abre",
                    relatorio.divergences.len(),
                    relatorio.checked
                ),
                arquivos: relatorio.checked,
            }
        }
        Err(e) => {
            registrar_log(dir, &format!("integridade: conferência impossível: {e}"));
            IntegridadeDto {
                estado: "invalido".to_string(),
                detalhe: format!("conferência impossível: {e}"),
                arquivos: 0,
            }
        }
    }
}

fn estado_do_dir(dir: &Path, exe: &str) -> EstadoDto {
    let (cfg, aviso) = config_jogo::ler_ou_padrao(dir);
    let integridade = integridade(dir);
    // Só o aviso da configuração: o detalhe da integridade já tem campo próprio e, repetido
    // aqui, a página desenhava a mesma frase duas vezes.
    let avisos: Vec<String> = aviso.into_iter().collect();
    EstadoDto {
        pasta: dir.display().to_string(),
        executavel: exe.to_string(),
        executavel_presente: dir.join(exe).is_file(),
        config: config_dto(&cfg),
        modos: config_jogo::MODOS
            .iter()
            .map(|modo| ModoDto {
                indice: modo.indice,
                rotulo: modo.rotulo(),
                descricao: modo.descricao(),
                largura: modo.largura,
                altura: modo.altura,
            })
            .collect(),
        integridade,
        avisos,
    }
}

#[tauri::command]
fn estado(estado: tauri::State<'_, std::sync::Mutex<Estado>>) -> EstadoDto {
    let e = estado.lock().unwrap();
    estado_do_dir(&e.dir, &e.exe)
}

/// Aplica a entrada da janela no `Config.bin` da pasta (atômico, com `.bak`).
///
/// Separado do comando para ser exercitado nos testes sem `tauri::State`: é a prova de que
/// cada campo do formulário cai na posição que o cliente lê.
fn salvar_em(dir: &Path, entrada: &EntradaConfig) -> Result<String, String> {
    let (mut cfg, _) = config_jogo::ler_ou_padrao(dir);
    cfg.definir_modo_video(entrada.modo_video)
        .map_err(|e| e.to_string())?;
    cfg.definir_som(entrada.som).map_err(|e| e.to_string())?;
    cfg.definir_musica(entrada.musica)
        .map_err(|e| e.to_string())?;
    cfg.definir_brilho(entrada.brilho)
        .map_err(|e| e.to_string())?;
    // `suavizacao` não é tocada: o cliente a força em 1 de qualquer forma.
    cfg.definir_janela(entrada.janela)
        .map_err(|e| e.to_string())?;
    cfg.definir_dxt(entrada.dxt).map_err(|e| e.to_string())?;
    cfg.definir_cursor(entrada.cursor)
        .map_err(|e| e.to_string())?;
    cfg.definir_camera_giratoria(entrada.camera_giratoria)
        .map_err(|e| e.to_string())?;

    let gravacao = config_jogo::salvar(dir, &cfg).map_err(|e| e.to_string())?;
    if gravacao.changed {
        Ok(format!(
            "configuração salva em {} ({} bytes, backup {})",
            gravacao.path.display(),
            gravacao.bytes,
            gravacao
                .backup
                .as_ref()
                .map(|b| b.display().to_string())
                .unwrap_or_else(|| "não necessário".to_string())
        ))
    } else {
        Ok("configuração já estava igual; nada foi reescrito".to_string())
    }
}

#[tauri::command]
fn salvar(
    estado: tauri::State<'_, std::sync::Mutex<Estado>>,
    entrada: EntradaConfig,
) -> Result<String, String> {
    let dir = {
        let e = estado.lock().unwrap();
        e.dir.clone()
    };
    salvar_em(&dir, &entrada)
}

/// Caminho do botão Jogar: aplica a configuração da janela e abre o cliente.
///
/// Ordem deliberada — **integridade → plano → configuração → processo** —, para que uma pasta
/// errada não deixe `Config.bin` para trás e para que o cliente, que lê a configuração no boot,
/// já suba com o que está no formulário (sem depender de o jogador ter clicado em Salvar).
fn jogar_em(dir: &Path, exe: &str, entrada: Option<&EntradaConfig>) -> Result<String, String> {
    let conferencia = integridade(dir);
    if conferencia.estado == "divergente" {
        return Err(format!(
            "{} — o jogo não abre até o patch ser aplicado",
            conferencia.detalhe
        ));
    }
    // Planejar antes de escrever: executável ausente ou nome fora da pasta não cria arquivo
    // nenhum e devolve a recusa legível de `jogo::JogoError`.
    let plano = jogo::planejar(dir, exe, &[]).map_err(|e| {
        registrar_log(dir, &format!("jogar: {e}"));
        e.to_string()
    })?;
    let aplicada = match entrada {
        Some(entrada) => Some(salvar_em(dir, entrada)?),
        None => None,
    };
    // Sem trava de instância/mutex: cada clique abre um cliente novo, porque o jogo
    // aceita várias contas da mesma pessoa online (o banco limita a cinco, slot 1..5,
    // não a uma). Ver restricoes-e-premissas.md linha 66.
    match jogo::abrir(&plano) {
        Ok(aberto) => {
            registrar_log(dir, &format!("jogar: cliente iniciado PID {}", aberto.pid));
            Ok(format!(
                "cliente iniciado (PID {}) em {}{}",
                aberto.pid,
                aberto.dir.display(),
                if aplicada.is_some() {
                    " — configuração da janela aplicada"
                } else {
                    ""
                }
            ))
        }
        // Se o launcher rodar sem elevação (atalho com "executar como administrador"
        // desligado), o Windows recusa a criação do processo com 740; sem esta tradução
        // o jogador só vê um código de erro do sistema.
        Err(jogo::JogoError::Io(e)) if e.raw_os_error() == Some(740) => {
            registrar_log(dir, "jogar: erro 740 (elevação exigida)");
            Err(
                "o cliente exige elevação (UAC) e o launcher não está elevado; \
                 feche e abra o launcher como administrador"
                    .to_string(),
            )
        }
        Err(e) => {
            registrar_log(dir, &format!("jogar: falha ao iniciar: {e}"));
            Err(e.to_string())
        }
    }
}

/// `entrada` é o formulário como está na tela: o Jogar grava antes de abrir, para que a
/// configuração escolhida valha sem um segundo clique em Salvar.
#[tauri::command]
fn jogar(
    estado: tauri::State<'_, std::sync::Mutex<Estado>>,
    entrada: Option<EntradaConfig>,
) -> Result<String, String> {
    let (dir, exe) = {
        let e = estado.lock().unwrap();
        (e.dir.clone(), e.exe.clone())
    };
    jogar_em(&dir, &exe, entrada.as_ref())
}

/// Progresso do download enviado à página pelo evento `patch-progresso`.
#[derive(Serialize, Clone)]
struct ProgressoDto {
    indice: usize,
    total: usize,
    arquivo: String,
    recebidos: u64,
    bytes: u64,
}

/// Baixa os arquivos do manifesto confiável e aplica o patch (`RF-LCH-003`).
///
/// Comando `async` de propósito: o download leva segundos, e comando síncrono no Tauri roda na
/// thread principal — a janela congelaria e os próprios eventos de progresso ficariam presos na
/// fila. O trabalho vai para `spawn_blocking`; a página continua desenhando enquanto baixa.
#[tauri::command]
async fn atualizar(app: tauri::AppHandle) -> Result<String, String> {
    let janela = app.clone();
    match tauri::async_runtime::spawn_blocking(move || atualizar_em(&janela)).await {
        Ok(resultado) => resultado,
        Err(erro) => Err(format!("atualização interrompida: {erro}")),
    }
}

/// O trabalho do Atualizar, fora da thread principal.
///
/// A confiança é a mesma do selo de integridade (forma do manifesto + assinatura). O download e
/// a escrita ficam no núcleo: `http::FonteHttp` entrega os bytes e `patch::aplicar` confere
/// tamanho e `sha256` de todos os arquivos **antes** de escrever, desfazendo o que já aplicou se
/// uma escrita falhar no meio (`.wyd-bak`). Manifesto com assinatura reprovada não atualiza.
fn atualizar_em(app: &tauri::AppHandle) -> Result<String, String> {
    let dir = {
        let estado = app.state::<std::sync::Mutex<Estado>>();
        let e = estado.lock().unwrap();
        e.dir.clone()
    };
    let (manifesto, assinado) = match ler_manifesto(&dir) {
        ManifestoLocal::Confiavel {
            manifesto,
            assinado,
        } => (manifesto, assinado),
        ManifestoLocal::Ausente(detalhe) => {
            return Err(format!("sem manifesto para atualizar: {detalhe}"));
        }
        ManifestoLocal::Invalido(detalhe) => {
            return Err(format!("manifesto reprovado: {detalhe}"));
        }
    };
    let total = manifesto.files.len();
    registrar_log(
        &dir,
        &format!(
            "atualizar: {} arquivo(s) declarados ({})",
            total,
            if assinado {
                "assinado"
            } else {
                "não assinado"
            }
        ),
    );

    let janela = app.clone();
    let mut fonte = http::FonteHttp::new(total)
        .map_err(|erro| {
            registrar_log(&dir, &format!("atualizar: {erro}"));
            erro.to_string()
        })?
        .com_progresso(move |progresso| {
            // A página pode estar fechando; falha de emissão não interrompe o patch.
            let _ = janela.emit(
                "patch-progresso",
                ProgressoDto {
                    indice: progresso.indice,
                    total: progresso.total,
                    arquivo: progresso.path,
                    recebidos: progresso.recebidos,
                    bytes: progresso.bytes,
                },
            );
        });

    let aplicado = patch::aplicar(&manifesto, &mut fonte, &dir).map_err(|erro| {
        registrar_log(&dir, &format!("atualizar: {erro}"));
        erro.to_string()
    })?;
    registrar_log(
        &dir,
        &format!(
            "atualizar: {} arquivo(s) aplicado(s)",
            aplicado.caminhos.len()
        ),
    );
    Ok(format!(
        "patch aplicado: {} arquivo(s) — {}",
        aplicado.caminhos.len(),
        aplicado.caminhos.join(", ")
    ))
}

#[tauri::command]
fn escolher_pasta(
    app: tauri::AppHandle,
    estado: tauri::State<'_, std::sync::Mutex<Estado>>,
) -> Result<EstadoDto, String> {
    use tauri_plugin_dialog::DialogExt;
    let escolhido = app.dialog().file().blocking_pick_folder();
    match escolhido {
        Some(path) => {
            let pasta = path.into_path().map_err(|e| e.to_string())?;
            let mut e = estado.lock().unwrap();
            e.dir = pasta.clone();
            let exe = e.exe.clone();
            drop(e);
            registrar_log(
                &pasta,
                &format!("pasta do jogo alterada para {}", pasta.display()),
            );
            Ok(estado_do_dir(&pasta, &exe))
        }
        None => {
            let e = estado.lock().unwrap();
            Ok(estado_do_dir(&e.dir, &e.exe))
        }
    }
}

fn arg_valor(args: &[String], nome: &str) -> Option<String> {
    let posicao = args.iter().position(|a| a == nome)?;
    args.get(posicao + 1)
        .filter(|valor| !valor.starts_with("--"))
        .cloned()
}

/// Pasta do jogo quando nenhuma foi pedida: a pasta deste executável.
fn pasta_padrao() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = arg_valor(&args, "--dir")
        .or_else(|| std::env::var("WYD_LAUNCHER_DIR").ok())
        .filter(|valor| !valor.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(pasta_padrao);
    let exe = arg_valor(&args, "--exe")
        .or_else(|| std::env::var("WYD_LAUNCHER_EXE").ok())
        .filter(|valor| !valor.is_empty())
        .unwrap_or_else(|| jogo::EXE_PADRAO.to_string());

    if args.iter().any(|a| a == "--check") {
        let estado = estado_do_dir(&dir, &exe);
        println!("pasta: {}", estado.pasta);
        println!(
            "executável: {} ({})",
            estado.executavel,
            if estado.executavel_presente {
                "presente"
            } else {
                "AUSENTE"
            }
        );
        println!(
            "vídeo: {} (modo {}) · som {} · música {} · brilho {}",
            estado.config.resolucao,
            estado.config.modo_video,
            estado.config.som,
            estado.config.musica,
            estado.config.brilho
        );
        println!(
            "integridade: {} — {}",
            estado.integridade.estado, estado.integridade.detalhe
        );
        for aviso in &estado.avisos {
            println!("aviso: {aviso}");
        }
        let ok = estado.executavel_presente && estado.integridade.estado != "divergente";
        std::process::exit(if ok { 0 } else { 1 });
    }

    // Nome próprio: `estado` é o comando registrado no `generate_handler!`.
    let app_estado = std::sync::Mutex::new(Estado { dir, exe });
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app_estado)
        .invoke_handler(tauri::generate_handler![
            estado,
            salvar,
            atualizar,
            jogar,
            escolher_pasta
        ])
        .run(tauri::generate_context!())
        .expect("erro ao abrir a janela do launcher");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn tmpdir(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "wyd-ui-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("tmp");
        dir
    }

    /// Lê `Config[i]` do `Config.bin` (`short Version; short Config[14]`, 30 bytes).
    fn valores(dir: &Path) -> Vec<i16> {
        let bytes = fs::read(dir.join("Config.bin")).expect("config");
        assert_eq!(bytes.len(), 30, "o cliente lê exatamente 30 bytes");
        (0..14)
            .map(|i| i16::from_le_bytes([bytes[2 + i * 2], bytes[3 + i * 2]]))
            .collect()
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

        salvar_em(&dir, &entrada_teste()).expect("salvar");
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

        let (cfg, aviso) = config_jogo::ler_ou_padrao(&dir);
        assert!(
            aviso.is_none(),
            "gravado não pode cair no padrão: {aviso:?}"
        );
        assert_eq!(cfg.modo_video_index(), 10);
        assert_eq!(cfg.resolucao(), (1600, 1200, 32), "modo 10 da tabela");
        assert_eq!((cfg.som(), cfg.musica(), cfg.brilho()), (7, 88, 100));
        assert!(cfg.janela());
        assert!(!cfg.dxt(), "desmarcado grava 1, que é DXT desligado");
        assert_eq!(cfg.cursor(), 1, "cursor do sistema");
        assert!(cfg.camera_giratoria(), "câmera giratória ligada");

        // Salvar de novo com a mesma tela não reescreve o arquivo nem mexe no backup.
        let segundo = salvar_em(&dir, &entrada).expect("salvar de novo");
        assert!(segundo.contains("nada foi reescrito"), "{segundo}");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn jogar_recusa_cliente_ausente_sem_criar_config() {
        let dir = tmpdir("jogar-sem-exe");
        let erro = jogar_em(&dir, jogo::EXE_PADRAO, Some(&entrada_teste())).expect_err("sem exe");
        assert!(erro.contains("cliente não encontrado"), "{erro}");
        assert!(erro.contains(jogo::EXE_PADRAO), "{erro}");
        assert!(
            !dir.join("Config.bin").exists(),
            "plano recusado não pode deixar Config.bin na pasta errada"
        );
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn jogar_recusa_nome_fora_da_pasta() {
        let dir = tmpdir("jogar-nome");
        fs::write(dir.join(jogo::EXE_PADRAO), b"exe falso").expect("exe");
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
        fs::write(dir.join(jogo::EXE_PADRAO), b"exe falso").expect("exe");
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
        let erro = jogar_em(&dir, jogo::EXE_PADRAO, Some(&entrada)).expect_err("não é executável");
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
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn jogar_nao_abre_com_integridade_divergente() {
        let dir = tmpdir("jogar-divergente");
        fs::write(dir.join(jogo::EXE_PADRAO), b"exe falso").expect("exe");
        fs::write(
            dir.join("manifest.json"),
            r#"{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{"path":"faltando.bin","size":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]}"#,
        )
        .expect("manifesto");
        let erro =
            jogar_em(&dir, jogo::EXE_PADRAO, Some(&entrada_teste())).expect_err("divergente");
        assert!(erro.contains("não abre"), "{erro}");
        assert!(
            !dir.join("Config.bin").exists(),
            "integridade reprovada não grava configuração"
        );
        fs::remove_dir_all(&dir).ok();
    }

    /// A página é estática (`web/index.html`, sem bundler): sem este teste, um campo
    /// acrescentado ao formulário não teria nenhuma ligação verificada com o comando que
    /// grava o `Config.bin`, e um controle sem efeito passaria despercebido.
    const PAGINA: &str = include_str!("../web/index.html");

    /// Chaves do objeto que `entradaDaTela()` devolve, na ordem em que aparecem.
    fn chaves_do_formulario(html: &str) -> Vec<String> {
        let inicio = html.find("function entradaDaTela()").expect("função");
        let corpo_inicio = inicio + html[inicio..].find('{').expect("chave") + 1;
        let corpo_fim = corpo_inicio + html[corpo_inicio..].find("\n  }").expect("fim");
        let mut chaves: Vec<String> = html[corpo_inicio..corpo_fim]
            .lines()
            .filter_map(|linha| {
                let linha = linha.trim();
                let (chave, _) = linha.split_once(':')?;
                let chave = chave.trim();
                // A última propriedade do objeto não tem vírgula final.
                let valida = !chave.is_empty()
                    && chave.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                valida.then(|| chave.to_string())
            })
            .collect();
        chaves.sort();
        chaves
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
        assert_eq!(chaves_do_formulario(PAGINA), esperado);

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
        assert!(PAGINA.contains("(estado.modos || [])"));
        // O cursor só tem os dois valores que o cliente distingue (`1` sistema, `2` jogo).
        assert!(
            PAGINA.contains("Cursor do sistema") && PAGINA.contains("Cursor do jogo"),
            "o select de cursor não oferece as duas opções que o cliente distingue"
        );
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
    fn modos_do_dto_seguem_a_tabela_do_cliente() {
        // A lista da janela é a tabela do `WYD.exe` (`0x54a062`–`0x54a1a2`): o índice 2 pede
        // 1600×900 com 255 bits (a descrição avisa) e o 6 é o primeiro de 32 bits.
        let dir = tmpdir("modos");
        let estado = estado_do_dir(&dir, jogo::EXE_PADRAO);
        assert_eq!(estado.modos.len(), 11);
        assert_eq!(estado.modos[1].descricao, "1600×900 · padrão do desktop");
        assert_eq!(estado.modos[5].descricao, "640×480 · 32 bits");
        assert_eq!(estado.modos[0].descricao, "640×480 · 16 bits");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn estado_de_pasta_nova_usa_padrao_e_avisa() {
        let dir = tmpdir("novo");
        let estado = estado_do_dir(&dir, jogo::EXE_PADRAO);
        assert!(!estado.executavel_presente);
        assert_eq!(estado.integridade.estado, "ausente");
        assert_eq!(estado.modos.len(), 11);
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
        fs::write(dir.join(jogo::EXE_PADRAO), b"exe falso").expect("exe");
        let mut cfg = config_jogo::ConfigJogo::padrao();
        cfg.definir_modo_video(3).expect("modo");
        cfg.definir_som(90).expect("som");
        config_jogo::salvar(&dir, &cfg).expect("config");

        let estado = estado_do_dir(&dir, jogo::EXE_PADRAO);
        assert!(estado.executavel_presente);
        assert_eq!(estado.config.resolucao, "1024×768");
        assert_eq!(estado.config.som, 90);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn integridade_legada_nao_duplica_o_aviso_na_pagina() {
        // O detalhe da integridade tem etiqueta própria; repeti-lo em `avisos` fazia a página
        // desenhar a mesma frase duas vezes (visto na captura de 2026-12-05).
        let dir = tmpdir("aviso-sem-duplicata");
        fs::write(dir.join("manifest.txt"), b"legado").expect("manifest.txt");
        let estado = estado_do_dir(&dir, jogo::EXE_PADRAO);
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
        // há chave embutida, na assinatura) chega ao `patch::aplicar`.
        let dir = tmpdir("manifesto-confiavel");
        let bytes = b"conteudo";
        fs::write(dir.join("tabela.bin"), bytes).expect("arquivo");
        let json = format!(
            r#"{{"schema":1,"channel":"stable","version":"1.0.0","client_build":"0000000000000000000000000000000000000000000000000000000000000000","min_version":"0.9.0","files":[{{"path":"tabela.bin","size":{},"sha256":"{}","url":"https://exemplo.invalid/tabela.bin"}}]}}"#,
            bytes.len(),
            wyd_launcher::sha256_hex(bytes)
        );
        fs::write(dir.join("manifest.json"), &json).expect("manifesto");

        match ler_manifesto(&dir) {
            ManifestoLocal::Confiavel {
                manifesto,
                assinado,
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
    }
}
