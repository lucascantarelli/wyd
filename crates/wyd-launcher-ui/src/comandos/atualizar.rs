//! Corpo do comando Atualizar: prepara o plano e aplica o patch pelo núcleo.

use std::path::Path;

use wyd_launcher::api::{self, Api};

use crate::adaptador::caminho::registrar_log;
use crate::comandos::verificar::AVISO_SEM_SIG;
use crate::erro::MensagemDeErro;

/// Corpo do Atualizar com a API e o observador de progresso injetados, para ser exercitado
/// nos testes sem `AppHandle`.
pub fn atualizar_em_com(
    api: &Api,
    dir: &Path,
    progresso: impl FnMut(api::Progresso) + 'static,
) -> Result<String, String> {
    let plano = match api.preparar_atualizacao(dir) {
        Ok(plano) => plano,
        Err(erro) => {
            let mensagem = MensagemDeErro::de(&erro);
            if let Some(registro) = mensagem.registro_integridade() {
                registrar_log(dir, registro);
            }
            return Err(mensagem.texto().to_string());
        }
    };
    if plano.assinatura_ausente() {
        registrar_log(dir, AVISO_SEM_SIG);
    }
    registrar_log(
        dir,
        &format!(
            "atualizar: {} arquivo(s) declarados ({})",
            plano.total(),
            if plano.assinado() {
                "assinado"
            } else {
                "não assinado"
            }
        ),
    );

    let aplicado = match api.aplicar_atualizacao(&plano, dir, progresso) {
        Ok(aplicado) => aplicado,
        Err(erro) => {
            let mensagem = MensagemDeErro::de(&erro);
            registrar_log(dir, mensagem.registro_atualizar());
            return Err(mensagem.texto().to_string());
        }
    };
    registrar_log(
        dir,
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
