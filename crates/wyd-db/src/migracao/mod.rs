//! Runner de migrations da 0.1.0 — fachada pública.
//!
//! O contrato completo está em `planejamento-0.1.0/wyd-db/src/migrate/spec.md`.
//! Nenhuma leitura de ambiente ou construção de adapter mora aqui: o binário
//! monta [`configuracao::ConfiguracaoMigracao`] e injeta as portas.

pub mod adaptador;
pub mod aplicacao;
pub mod configuracao;
pub mod erro;
pub mod porta;
pub mod serie;

use erro::ErroMigracao;
use porta::{ExecutorMigracao, Fonte, Historico, Trava};
use serie::plano::{Desvio, TipoDesvio};
use serie::versao::Versao;
use std::time::Duration;

/// Comando aceito pelo runner.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comando {
    /// Relata o estado da série; com `check`, drift vira falha.
    Situacao {
        /// Se `true`, qualquer drift faz o comando terminar em erro.
        check: bool,
    },
    /// Aplica as migrations pendentes; com `dry_run`, só relata.
    Aplicar {
        /// Se `true`, não executa SQL nem grava no ledger.
        dry_run: bool,
    },
    /// Reverte migrations até o alvo indicado.
    Reverter {
        /// Onde a reversão deve parar.
        to: Alvo,
    },
}

/// Alvo do `down`; `Empty` é o reset de desenvolvimento.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alvo {
    /// Remove todas as migrations aplicadas (reset de desenvolvimento).
    Vazia,
    /// Para na versão indicada, inclusive.
    Versao(Versao),
}

/// Resultado de uma execução.
///
/// É dado: o runner não formata nem escreve — quem apresenta é o binário, via
/// [`aplicacao::eventos::Eventos`].
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relatorio {
    /// Versões aplicadas nesta execução, em ordem crescente.
    pub applied: Vec<Versao>,
    /// Quantas já estavam aplicadas e foram puladas.
    pub skipped: usize,
    /// Quantas continuam pendentes ao fim da execução.
    pub pending: usize,
    /// Desvios encontrados, em ordem crescente de versão.
    pub findings: Vec<Desvio>,
    /// Tempo total da execução, do carregamento da série ao último commit.
    pub elapsed: Duration,
    /// Tempo gasto esperando o advisory lock; `None` quando o comando não o toma.
    pub lock_wait: Option<Duration>,
}

impl Relatorio {
    /// Contagem descritiva dos achados, por tipo; não cria limiar nem alerta.
    #[must_use]
    pub fn drift_counts(&self) -> ContagemDesvios {
        let mut counts = ContagemDesvios::default();
        for drift in &self.findings {
            match drift.kind {
                TipoDesvio::SomaVerificacao => counts.checksum += 1,
                TipoDesvio::Slug => counts.slug += 1,
                TipoDesvio::MissingFile => counts.missing_file += 1,
            }
        }
        counts.total = self.findings.len();
        counts
    }
}

/// Achados do `Relatorio`, por tipo de drift.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ContagemDesvios {
    /// Arquivos cujo conteúdo diverge do ledger.
    pub checksum: usize,
    /// Arquivos cujo slug diverge do ledger.
    pub slug: usize,
    /// Versões no ledger sem arquivo no disco.
    pub missing_file: usize,
    /// Soma dos três tipos.
    pub total: usize,
}

/// Fachada do runner; tudo é injetado e nenhum evento é emitido.
pub async fn executar<B, S>(
    command: Comando,
    backend: &B,
    source: &S,
) -> Result<Relatorio, ErroMigracao>
where
    B: Historico + ExecutorMigracao + Trava,
    S: Fonte,
{
    aplicacao::executor::executar(command, backend, source).await
}

/// Fachada do runner que emite eventos de log tipados durante a execução.
pub async fn run_com<B, S, L>(
    command: Comando,
    backend: &B,
    source: &S,
    log: &L,
) -> Result<Relatorio, ErroMigracao>
where
    B: Historico + ExecutorMigracao + Trava,
    S: Fonte,
    L: aplicacao::eventos::Eventos + ?Sized,
{
    aplicacao::executor::run_com(command, backend, source, log).await
}
