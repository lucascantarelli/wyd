//! Borda Tauri da janela: estado compartilhado, diálogo de pasta e evento de progresso.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use wyd_launcher::api::{self, Api, EntradaConfig};

use crate::api_local;
use crate::comandos::abrir_jogo::jogar_em_com_aviso;
use crate::comandos::verificar::AvisoCanais;
use crate::comandos::{atualizar, configurar, escolher_pasta, verificar};
use crate::estado::{EstadoDaTela, EstadoDto};

/// Lê o estado da pasta, recarrega a tela e conclui o `EstadoDaTela`.
#[tauri::command]
pub fn estado(
    estado: State<'_, Mutex<EstadoDaTela>>,
    aviso: State<'_, AvisoCanais>,
) -> Result<EstadoDto, String> {
    let mut tela = estado.lock().unwrap();
    verificar::estado_em_com_aviso(&mut tela, aviso.texto().as_deref())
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

/// Aplica a configuração do formulário, abre o cliente pela pasta do estado e fecha a janela.
///
/// A janela só fecha depois que o cliente foi iniciado; o cliente e o processo auxiliar são
/// independentes do launcher (`RF-LCH-008`). Em erro, a janela continua aberta para mostrar a
/// mensagem legível.
#[tauri::command]
pub fn jogar(
    janela: tauri::WebviewWindow,
    estado: State<'_, Mutex<EstadoDaTela>>,
    aviso: State<'_, AvisoCanais>,
    entrada: Option<EntradaConfig>,
) -> Result<String, String> {
    let tela = estado.lock().unwrap().clone();
    jogar_fechando_com_aviso(&api_local(), &tela, entrada.as_ref(), Some(&*aviso), || {
        let _ = janela.close();
    })
}

/// Corpo do comando `jogar` sem a janela Tauri: abre o cliente e só chama `fechar` no sucesso.
///
pub fn jogar_fechando(
    tela: &EstadoDaTela,
    entrada: Option<&EntradaConfig>,
    fechar: impl FnOnce(),
) -> Result<String, String> {
    jogar_fechando_com(&api_local(), tela, entrada, fechar)
}

/// Corpo testável de [`jogar_fechando`] com a API fina injetada.
pub fn jogar_fechando_com(
    api: &Api,
    tela: &EstadoDaTela,
    entrada: Option<&EntradaConfig>,
    fechar: impl FnOnce(),
) -> Result<String, String> {
    jogar_fechando_com_aviso(api, tela, entrada, None, fechar)
}

/// Corpo testável de [`jogar_fechando`] com o aviso de canais compartilhado.
pub fn jogar_fechando_com_aviso(
    api: &Api,
    tela: &EstadoDaTela,
    entrada: Option<&EntradaConfig>,
    aviso: Option<&AvisoCanais>,
    fechar: impl FnOnce(),
) -> Result<String, String> {
    let resposta = jogar_em_com_aviso(api, tela.dir(), tela.exe(), entrada, aviso)?;
    fechar();
    Ok(resposta)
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
    let aviso = app.state::<AvisoCanais>();
    let api = api_local();
    let janela = app.clone();
    atualizar::atualizar_em_com_aviso(&api, &dir, Some(&*aviso), move |progresso| {
        // A página pode estar fechando; falha de emissão não interrompe o patch.
        let _ = janela.emit("patch-progresso", ProgressoDto::from(progresso));
    })
}

/// Abre o diálogo de pasta e aplica a escolha (ou recarrega a pasta atual no cancelamento).
#[tauri::command]
pub fn escolher_pasta(
    app: tauri::AppHandle,
    estado: State<'_, Mutex<EstadoDaTela>>,
    aviso: State<'_, AvisoCanais>,
) -> Result<EstadoDto, String> {
    let escolhido = app.dialog().file().blocking_pick_folder();
    let pasta = match escolhido {
        Some(path) => Some(path.into_path().map_err(|e| e.to_string())?),
        None => None,
    };
    let mut tela = estado.lock().unwrap();
    escolher_pasta::escolher_pasta_em_com_aviso(&mut tela, pasta, Some(&*aviso))
}
