//! Corpo do comando de estado: lê o estado do núcleo e registra a integridade conferida.

use std::fmt::Write;
use std::path::Path;

use wyd_launcher::api::{self, SituacaoIntegridade};

use crate::adaptador::caminho::registrar_log;
use crate::api_local;
use crate::estado::{estado_dto, EstadoDaTela, EstadoDto};

/// Aviso registrado quando o manifesto é aceito sem `.sig`.
pub const AVISO_SEM_SIG: &str = "integridade: manifest.json sem .sig (não assinado)";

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
    if !tela.esta_carregando() {
        tela.recarregar().map_err(|e| e.to_string())?;
    }
    let dto = estado_do_dir(tela.dir(), tela.exe());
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
    let _ = writeln!(
        saida,
        "vídeo: {} (modo {}) · som {} · música {} · brilho {}",
        estado.config.resolucao,
        estado.config.modo_video,
        estado.config.som,
        estado.config.musica,
        estado.config.brilho
    );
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
