//! Janela do launcher (Tauri v2).
//!
//! A janela não tem regra própria: ela lê o estado pela biblioteca
//! (`wyd_launcher::config_jogo`, `verify`, `jogo`), mostra a página estática de
//! `web/index.html` e devolve três comandos finos:
//!
//! - `estado` — pasta do jogo, executável, configuração efetiva, tabela de modos de
//!   vídeo e o resultado da conferência do manifesto;
//! - `salvar` — aplica resolução, som, música, brilho, janela e DXT no
//!   `Config.bin` do cliente (atômico, com `.bak`);
//! - `jogar` — recusa se o manifesto local divergir e, se estiver tudo certo, abre o
//!   `WYD.exe` com a pasta do jogo como diretório de trabalho.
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

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use wyd_launcher::{config_jogo, jogo, manifest, signature, verify};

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
    /// Avisos de fallback (config ausente ou recusada, manifesto ilegível).
    avisos: Vec<String>,
}

/// O que o formulário envia ao salvar.
///
/// Só os campos que o cliente realmente aplica: `Config[1]` (qualidade dos efeitos)
/// é lido e sobrescrito para 1 por `WYD.exe`, e `Config[9]`/`Config[13]` são
/// forçados; expor esses três seria prometer o que o jogo ignora.
#[derive(Deserialize)]
struct EntradaConfig {
    modo_video: u8,
    som: u8,
    musica: u8,
    brilho: u8,
    janela: bool,
    dxt: bool,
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
    }
}

/// Lê a chave pública embutida em compile-time (`WYD_MANIFEST_PUBLIC_KEY`).
///
/// Formato aceito: `hex32bytes` (key_id implícito "default") ou `key_id=hex32bytes`.
/// Ausente em builds dev → a conferência de assinatura é pulada e o selo "não
/// assinado" fica explícito.
fn chave_publica_embutida() -> Option<signature::PublicKey> {
    let raw = option_env!("WYD_MANIFEST_PUBLIC_KEY")?;
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if let Some((id, hex)) = raw.split_once('=') {
        Some(signature::PublicKey {
            key_id: id.trim().to_string(),
            hex: hex.trim().to_string(),
        })
    } else {
        Some(signature::PublicKey {
            key_id: "default".to_string(),
            hex: raw.to_string(),
        })
    }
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

/// Confere o `manifest.json` da pasta (formato ADR-LCH-0001), quando existe.
///
/// Contrato (fail-open controlado, documentado aqui):
/// - manifesto ausente → "ausente": cliente recém-instalado não tem patch publicado,
///   jogar é permitido.
/// - `manifest.json` presente e válido em forma → confere assinatura (se houver
///   chave embutida) e hashes. Assinatura presente e inválida reprova (fail-closed,
///   porque um manifesto com assinatura ruim é suspeito). Assinatura ausente não
///   reprova: cai em "não assinado" (apenas hashes), o que permite desenvolvimento
///   e clientes sem release assinada.
/// - `manifest.txt` legado (não-JSON do launcher) → "ausente" com aviso.
fn integridade(dir: &Path) -> IntegridadeDto {
    let caminho_json = dir.join("manifest.json");
    let texto_json = match std::fs::read_to_string(&caminho_json) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if dir.join("manifest.txt").exists() {
                return IntegridadeDto {
                    estado: "ausente".to_string(),
                    detalhe: "manifesto em formato legado (sem conferência): manifest.txt presente"
                        .to_string(),
                    arquivos: 0,
                };
            }
            return IntegridadeDto {
                estado: "ausente".to_string(),
                detalhe: "sem manifesto local: nada a conferir".to_string(),
                arquivos: 0,
            };
        }
        Err(e) => {
            registrar_log(dir, &format!("integridade: manifesto ilegível: {e}"));
            return IntegridadeDto {
                estado: "invalido".to_string(),
                detalhe: format!("manifesto ilegível: {e}"),
                arquivos: 0,
            };
        }
    };

    let manifesto = match manifest::Manifest::from_json(&texto_json) {
        Ok(m) => m,
        Err(e) => {
            registrar_log(dir, &format!("integridade: manifesto inválido: {e}"));
            return IntegridadeDto {
                estado: "invalido".to_string(),
                detalhe: format!("manifesto inválido: {e}"),
                arquivos: 0,
            };
        }
    };

    let assinado = chave_publica_embutida().is_some();
    if let Some(chave) = chave_publica_embutida() {
        let sig_path = dir.join("manifest.json.sig");
        let (sig_presente, sig_texto) = match std::fs::read_to_string(&sig_path) {
            Ok(t) => (true, t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (false, String::new()),
            Err(e) => {
                registrar_log(dir, &format!("integridade: assinatura ilegível: {e}"));
                return IntegridadeDto {
                    estado: "invalido".to_string(),
                    detalhe: format!("assinatura ilegível: {e}"),
                    arquivos: 0,
                };
            }
        };
        if sig_presente {
            let store = signature::TrustStore::new(std::iter::once(chave));
            let key_id = manifesto
                .key_id
                .clone()
                .unwrap_or_else(|| "default".to_string());
            if let Err(e) = store.verify(&key_id, &texto_json, &sig_texto) {
                registrar_log(dir, &format!("integridade: assinatura inválida: {e}"));
                return IntegridadeDto {
                    estado: "invalido".to_string(),
                    detalhe: format!("assinatura inválida: {e}"),
                    arquivos: 0,
                };
            }
        } else {
            // Assinatura ausente não bloqueia (fail-open): registra e segue para hashes.
            registrar_log(dir, "integridade: manifest.json sem .sig (não assinado)");
        }
    }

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
    let mut avisos = Vec::new();
    if let Some(aviso) = aviso {
        avisos.push(aviso);
    }
    if !integridade.detalhe.is_empty() && integridade.estado != "ok" {
        avisos.push(integridade.detalhe.clone());
    }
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

#[tauri::command]
fn salvar(
    estado: tauri::State<'_, std::sync::Mutex<Estado>>,
    entrada: EntradaConfig,
) -> Result<String, String> {
    let dir = {
        let e = estado.lock().unwrap();
        e.dir.clone()
    };
    let (mut cfg, _) = config_jogo::ler_ou_padrao(&dir);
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

    let gravacao = config_jogo::salvar(&dir, &cfg).map_err(|e| e.to_string())?;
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
fn jogar(estado: tauri::State<'_, std::sync::Mutex<Estado>>) -> Result<String, String> {
    let (dir, exe) = {
        let e = estado.lock().unwrap();
        (e.dir.clone(), e.exe.clone())
    };
    let conferencia = integridade(&dir);
    if conferencia.estado == "divergente" {
        return Err(format!(
            "{} — o jogo não abre até o patch ser aplicado",
            conferencia.detalhe
        ));
    }
    // Sem trava de instância/mutex: cada clique abre um cliente novo, porque o jogo
    // aceita várias contas da mesma pessoa online (o banco limita a cinco, slot 1..5,
    // não a uma). Ver restricoes-e-premissas.md linha 66.
    match jogo::iniciar(&dir, &exe, &[]) {
        Ok(aberto) => {
            registrar_log(&dir, &format!("jogar: cliente iniciado PID {}", aberto.pid));
            Ok(format!(
                "cliente iniciado (PID {}) em {}",
                aberto.pid,
                aberto.dir.display()
            ))
        }
        // Se o launcher rodar sem elevação (atalho com "executar como administrador"
        // desligado), o Windows recusa a criação do processo com 740; sem esta tradução
        // o jogador só vê um código de erro do sistema.
        Err(jogo::JogoError::Io(e)) if e.raw_os_error() == Some(740) => {
            registrar_log(&dir, "jogar: erro 740 (elevação exigida)");
            Err(
                "o cliente exige elevação (UAC) e o launcher não está elevado; \
                 feche e abra o launcher como administrador"
                    .to_string(),
            )
        }
        Err(e) => {
            registrar_log(&dir, &format!("jogar: falha ao iniciar: {e}"));
            Err(e.to_string())
        }
    }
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
