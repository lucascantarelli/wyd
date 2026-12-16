//! Porta do checkpoint explícito de persistência no release da sessão.
//!
//! O core executa o checkpoint das entidades em memória (`LCORE-02`); o servidor só
//! precisa de um contrato para acioná-lo no fim da conexão sem conhecer a `Simulacao`
//! concreta nem o adaptador de banco.

use wyd_core::modelo::id::SessionId;
use wyd_core::porta::persistencia::FalhaDePersistencia;

/// Relatório do checkpoint explícito: quantas entidades foram aceitas pela porta.
///
/// No `MotorDoCanal`, a contagem é do mundo compartilhado; quem precisa do recorte por sessão
/// injeta [`RelatorioDePosicoes`] em [`crate::aplicacao::sessao_persistida::SessoesDoCanal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelatorioCheckpoint {
    /// Entidades do mundo processadas com sucesso pela porta de persistência.
    pub gravadas: usize,
}

/// Recorte por sessão das posições gravadas pelo checkpoint de release.
pub trait RelatorioDePosicoes: Send + Sync {
    /// Entidades vinculadas à sessão e gravadas com sucesso pelo checkpoint.
    fn gravadas_da_sessao(&self, sessao: SessionId) -> usize;

    /// Descarta as entradas mantidas para a sessão que foi liberada.
    fn limpar_sessao(&self, sessao: SessionId);
}

/// Execução do checkpoint de persistência associada ao release de uma sessão.
pub trait CheckpointDeSessao: Send + Sync {
    /// Executa o checkpoint explícito e devolve o relatório ou todas as falhas em ordem.
    ///
    /// # Errors
    ///
    /// Devolve a lista de entidades que não foram gravadas; uma falha não interrompe
    /// as gravações seguintes no core.
    fn executar(&self) -> Result<RelatorioCheckpoint, Vec<FalhaDePersistencia>>;
}
