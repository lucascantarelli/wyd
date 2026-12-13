//! Provisionamento de papéis do cluster e do schema `public` — fachada.
//!
//! Contrato completo em `planejamento-0.1.0/wyd-db/src/provision/spec.md`.
//! O adapter PostgreSQL entra em `WYDDB-015`; o golden e o CLI ficam fora desta
//! fachada.

pub mod adaptador;
pub mod aplicacao;
pub mod dominio;
pub mod erro;
pub mod porta;

pub use aplicacao::executor::executar;
pub use dominio::papeis::{
    gerar, vinculos, EspecificacaoPapel, PAPEIS, PAPEL_DONO, PAPEL_MIGRADOR,
};
pub use dominio::plano::{Desvio, Etapa, Plano, TipoDesvio};
pub use erro::{ErroConfiguracaoProvisionamento, ErroProvisionamento, Result};

/// Comando aceito pelo provisionamento.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comando {
    /// Devolve o texto de `db/roles.sql`; o binário escreve e compara.
    Gerar,
    /// Compara o cluster com o estado desejado.
    Plano,
    /// Aplica o texto de `gerar()` no cluster.
    Aplicar,
    /// Mesmo plano de [`Comando::Plano`], sem aplicar; o binário define o código 4.
    Conferir,
}

/// Resultado de uma execução.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Relatorio {
    /// O texto gerado; nenhum arquivo foi escrito.
    Renderizado(String),
    /// O plano de `plan` e de `check`.
    Planejado(Plano),
    /// Quantos passos o plano tinha quando o script foi aplicado.
    Aplicado {
        /// Passos que faltavam antes da aplicação.
        steps: usize,
    },
}
