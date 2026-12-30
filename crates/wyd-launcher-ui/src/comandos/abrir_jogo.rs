//! Corpo do comando Jogar: aplica a configuração da tela e abre o cliente pelo núcleo.

use std::path::Path;

use wyd_launcher::api::{Api, EntradaConfig, ErroApi};

use crate::adaptador::caminho::registrar_log;
use crate::api_local;
use crate::comandos::verificar::{logar_integridade, AvisoCanais};
use crate::erro::MensagemDeErro;
use crate::estado::EstadoDaTela;

/// Caminho do botão Jogar: aplica a configuração da janela e abre o cliente.
///
/// Ordem deliberada — **integridade → plano → configuração → processo** —, para que uma pasta
/// errada não deixe `Config.bin` para trás e para que o cliente, que lê a configuração no boot,
/// já suba com o que está no formulário (sem depender de o jogador ter clicado em Salvar).
pub fn jogar_em(dir: &Path, exe: &str, entrada: Option<&EntradaConfig>) -> Result<String, String> {
    jogar_em_com(&api_local(), dir, exe, entrada)
}

/// Corpo do Jogar com a API injetada, para ser exercitado nos testes sem abrir processo real.
pub fn jogar_em_com(
    api: &Api,
    dir: &Path,
    exe: &str,
    entrada: Option<&EntradaConfig>,
) -> Result<String, String> {
    jogar_em_com_aviso(api, dir, exe, entrada, None)
}

/// Corpo do Jogar com o aviso de canais compartilhado; um sync que conclui limpa o aviso.
pub fn jogar_em_com_aviso(
    api: &Api,
    dir: &Path,
    exe: &str,
    entrada: Option<&EntradaConfig>,
    aviso: Option<&AvisoCanais>,
) -> Result<String, String> {
    match api.jogar_com_observador(dir, exe, entrada, |conferencia| {
        logar_integridade(dir, conferencia);
    }) {
        Ok(aberto) => {
            if let Some(aviso) = aviso {
                aviso.limpar();
            }
            registrar_log(dir, &format!("jogar: cliente iniciado PID {}", aberto.pid));
            Ok(format!(
                "cliente iniciado (PID {}) em {}{}",
                aberto.pid,
                aberto.dir.display(),
                if aberto.configuracao_aplicada {
                    " — configuração da janela aplicada"
                } else {
                    ""
                }
            ))
        }
        // Se o launcher rodar sem elevação (atalho com "executar como administrador"
        // desligado), o Windows recusa a criação do processo com 740; a mensagem curta
        // fica em `erro.rs` junto com o registro de log.
        Err(erro) => {
            if let Some(aviso) = aviso.filter(|_| {
                matches!(
                    &erro,
                    ErroApi::Configuracao(_) | ErroApi::Abertura(_) | ErroApi::ElevacaoNecessaria
                )
            }) {
                aviso.limpar();
            }
            let mensagem = MensagemDeErro::de(&erro);
            registrar_log(dir, mensagem.registro_jogo());
            Err(mensagem.texto().to_string())
        }
    }
}

/// Corpo do comando `jogar`: usa a pasta e o executável do estado atual da tela.
pub fn jogar_da_tela(
    tela: &EstadoDaTela,
    entrada: Option<&EntradaConfig>,
) -> Result<String, String> {
    jogar_em(tela.dir(), tela.exe(), entrada)
}
