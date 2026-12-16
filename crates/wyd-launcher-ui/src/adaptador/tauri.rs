//! Borda Tauri da janela: estado compartilhado, diálogo de pasta e evento de progresso.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use wyd_launcher::api::{self, EntradaConfig};

use crate::api_local;
use crate::comandos::abrir_jogo::jogar_da_tela;
use crate::comandos::{atualizar, configurar, escolher_pasta, verificar};
use crate::estado::{EstadoDaTela, EstadoDto};

/// Lê o estado da pasta, recarrega a tela e conclui o `EstadoDaTela`.
#[tauri::command]
pub fn estado(estado: State<'_, Mutex<EstadoDaTela>>) -> Result<EstadoDto, String> {
    let mut tela = estado.lock().unwrap();
    verificar::estado_em(&mut tela)
}

/// Aplica o formulário no `Config.bin` da pasta atual pelo núcleo.
#[tauri::command]
pub fn salvar(
    estado: State<'_, Mutex<EstadoDaTela>>,
    entrada: EntradaConfig,
) -> Result<String, String> {
    let tela = estado.lock().unwrap();
    configurar::salvar_da_tela(&tela, &entrada)
}

/// Aplica a configuração do formulário e abre o cliente pela pasta do estado.
#[tauri::command]
pub fn jogar(
    estado: State<'_, Mutex<EstadoDaTela>>,
    entrada: Option<EntradaConfig>,
) -> Result<String, String> {
    let tela = estado.lock().unwrap();
    jogar_da_tela(&tela, entrada.as_ref())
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

impl From<api::Progresso> for ProgressoDto {
    fn from(progresso: api::Progresso) -> Self {
        Self {
            indice: progresso.indice,
            total: progresso.total,
            arquivo: progresso.path,
            recebidos: progresso.recebidos,
            bytes: progresso.bytes,
        }
    }
}

/// Baixa e aplica o patch na thread de bloqueio; a página recebe o progresso.
#[tauri::command]
pub async fn atualizar(app: tauri::AppHandle) -> Result<String, String> {
    let janela = app.clone();
    match tauri::async_runtime::spawn_blocking(move || atualizar_em(&janela)).await {
        Ok(resultado) => resultado,
        Err(erro) => Err(format!("atualização interrompida: {erro}")),
    }
}

fn atualizar_em(app: &tauri::AppHandle) -> Result<String, String> {
    let dir = {
        let estado = app.state::<Mutex<EstadoDaTela>>();
        let e = estado.lock().unwrap();
        e.dir().to_path_buf()
    };
    let api = api_local();
    let janela = app.clone();
    atualizar::atualizar_em_com(&api, &dir, move |progresso| {
        // A página pode estar fechando; falha de emissão não interrompe o patch.
        let _ = janela.emit("patch-progresso", ProgressoDto::from(progresso));
    })
}

/// Abre o diálogo de pasta e aplica a escolha (ou recarrega a pasta atual no cancelamento).
#[tauri::command]
pub fn escolher_pasta(
    app: tauri::AppHandle,
    estado: State<'_, Mutex<EstadoDaTela>>,
) -> Result<EstadoDto, String> {
    let escolhido = app.dialog().file().blocking_pick_folder();
    let pasta = match escolhido {
        Some(path) => Some(path.into_path().map_err(|e| e.to_string())?),
        None => None,
    };
    let mut tela = estado.lock().unwrap();
    escolher_pasta::escolher_pasta_em(&mut tela, pasta)
}
