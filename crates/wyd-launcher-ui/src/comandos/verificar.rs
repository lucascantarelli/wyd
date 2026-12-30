//! Corpo do comando de estado: lê o estado do núcleo e registra a integridade conferida.

use std::fmt::Write;
use std::path::Path;
use std::sync::Mutex;

use wyd_launcher::api::{self, Api, SituacaoIntegridade};

use crate::adaptador::caminho::registrar_log;
use crate::api_local;
use crate::estado::{estado_dto, EstadoDaTela, EstadoDto};

/// Aviso registrado quando o manifesto é aceito sem `.sig`.
pub const AVISO_SEM_SIG: &str = "integridade: manifest.json sem .sig (não assinado)";

/// Aviso da falha de sincronização de canais na abertura, compartilhado com os comandos.
#[derive(Debug, Default)]
pub struct AvisoCanais(Mutex<Option<String>>);

impl AvisoCanais {
    /// Guarda o aviso de abertura que o estado da janela deve mostrar.
    #[must_use]
    pub fn novo(aviso: Option<String>) -> Self {
        Self(Mutex::new(aviso))
    }

    /// Texto do aviso de abertura, quando a sincronização falhou.
    #[must_use]
    pub fn texto(&self) -> Option<String> {
        self.0.lock().unwrap().clone()
    }

    /// Limpa o aviso depois de trocar de pasta ou de um sync bem-sucedido.
    pub fn limpar(&self) {
        *self.0.lock().unwrap() = None;
    }
}

/// Sincroniza os canais na abertura e devolve o aviso da falha para o estado da janela.
pub fn sincronizar_canais_na_abertura(api: &Api, dir: &Path) -> Option<String> {
    if !api.sincronizacao_canais_ativa() {
        registrar_log(
            dir,
            "canais: sincronização preservada para a captura (WYD_LAUNCHER_SEM_CANAIS)",
        );
        return None;
    }
    match api.sincronizar_canais(dir) {
        Ok(relatorio) if relatorio.alterado => {
            registrar_log(
                dir,
                &format!(
                    "canais: {} canal(is) em {} grupo(s) sincronizados ({})",
                    relatorio.canais, relatorio.grupos, relatorio.list_version
                ),
            );
            None
        }
        Ok(_) => None,
        Err(erro) => {
            let aviso = format!("canais: sincronização falhou: {erro}");
            registrar_log(dir, &aviso);
            Some(aviso)
        }
    }
}

/// Registra no log da pasta a conferência de integridade recebida do núcleo.
pub fn logar_integridade(dir: &Path, integridade: &api::Integridade) {
    if integridade.assinatura_ausente {
        registrar_log(dir, AVISO_SEM_SIG);
    }
    match integridade.situacao {
        SituacaoIntegridade::Ok => registrar_log(
            dir,
            &format!(
                "integridade: ok ({} arquivo(s), {})",
                integridade.arquivos,
                integridade.selo()
            ),
        ),
        SituacaoIntegridade::Divergente => registrar_log(
            dir,
            &format!(
                "integridade: divergente ({} de {})",
                integridade.divergencias, integridade.arquivos
            ),
        ),
        SituacaoIntegridade::Invalido => {
            registrar_log(dir, &format!("integridade: {}", integridade.detalhe));
        }
        SituacaoIntegridade::Ausente => {}
    }
}

/// Lê o estado da pasta pelo núcleo, registra a integridade e converte para o DTO da página.
#[must_use]
pub fn estado_do_dir(dir: &Path, exe: &str) -> EstadoDto {
    let estado = api_local().estado(dir, exe);
    logar_integridade(dir, &estado.integridade);
    estado_dto(estado)
}

/// Corpo do comando `estado`: recarrega a leitura e conclui o [`EstadoDaTela`].
pub fn estado_em(tela: &mut EstadoDaTela) -> Result<EstadoDto, String> {
    estado_em_com_aviso(tela, None)
}

/// Corpo do comando `estado` com o aviso de abertura de canais incluído no DTO.
pub fn estado_em_com_aviso(
    tela: &mut EstadoDaTela,
    aviso: Option<&str>,
) -> Result<EstadoDto, String> {
    if !tela.esta_carregando() {
        tela.recarregar().map_err(|e| e.to_string())?;
    }
    let mut dto = estado_do_dir(tela.dir(), tela.exe());
    if let Some(aviso) = aviso {
        dto.avisos.push(aviso.to_string());
    }
    tela.concluir(dto.clone()).map_err(|e| e.to_string())?;
    Ok(dto)
}

/// Monta a saída do modo `--check` e informa se o estado aprova a execução.
#[must_use]
pub fn resultado_check(estado: &EstadoDto) -> (String, bool) {
    let mut saida = String::new();
    let _ = writeln!(saida, "pasta: {}", estado.pasta);
    let _ = writeln!(
        saida,
        "executável: {} ({})",
        estado.executavel,
        if estado.executavel_presente {
            "presente"
        } else {
            "AUSENTE"
        }
    );
    match &estado.config {
        Some(config) => {
            let _ = writeln!(
                saida,
                "vídeo: {} (modo {}) · som {} · música {} · brilho {}",
                config.resolucao, config.modo_video, config.som, config.musica, config.brilho
            );
        }
        None => {
            let _ = writeln!(saida, "configuração: Config.bin ausente ou recusado");
        }
    }
    let _ = writeln!(
        saida,
        "integridade: {} — {}",
        estado.integridade.estado, estado.integridade.detalhe
    );
    for aviso in &estado.avisos {
        let _ = writeln!(saida, "aviso: {aviso}");
    }
    let ok = estado.executavel_presente && estado.integridade.estado != "divergente";
    (saida, ok)
}
