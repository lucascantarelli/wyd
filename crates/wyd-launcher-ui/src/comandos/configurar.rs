//! Corpo do comando Salvar: aplica a entrada da janela no `Config.bin` pelo núcleo.

use std::path::Path;

use wyd_launcher::api::EntradaConfig;

use crate::api_local;
use crate::erro::MensagemDeErro;
use crate::estado::EstadoDaTela;

/// Aplica a entrada da janela no `Config.bin` da pasta (atômico, com `.bak`).
///
/// Separado do comando para ser exercitado nos testes sem `tauri::State`: é a prova de que
/// cada campo do formulário cai na posição que o cliente lê.
pub fn salvar_em(dir: &Path, entrada: &EntradaConfig) -> Result<String, String> {
    let gravacao = api_local()
        .salvar(dir, entrada)
        .map_err(|e| MensagemDeErro::de(&e).texto().to_string())?;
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

/// Corpo do comando `salvar`: usa a pasta do estado atual da tela.
pub fn salvar_da_tela(tela: &EstadoDaTela, entrada: &EntradaConfig) -> Result<String, String> {
    salvar_em(tela.dir(), entrada)
}
