//! Erro tipado da API fina da janela.

use thiserror::Error;

use crate::adaptador::http::HttpError;
use crate::aplicacao::abrir_jogo::JogoError;
use crate::aplicacao::aplicar_atualizacao::PatchError;
use crate::modelo::configuracao::ConfigError;

/// Falhas que a janela traduz em mensagem curta; nenhuma carrega segredo.
#[derive(Debug, Error)]
pub enum ErroApi {
    /// Configuração ausente, ilegível ou valor fora da faixa do cliente.
    #[error(transparent)]
    Configuracao(#[from] ConfigError),
    /// O plano de abertura recusou nome ou executável antes de qualquer escrita.
    #[error("{0}")]
    Plano(JogoError),
    /// Falha ao criar o processo do cliente depois de configurar a pasta.
    #[error("{0}")]
    Abertura(JogoError),
    /// O Windows recusou a criação do processo porque o launcher não está elevado (erro 740).
    #[error(
        "o cliente exige elevação (UAC) e o launcher não está elevado; feche e abra o launcher como administrador"
    )]
    ElevacaoNecessaria,
    /// O manifesto confiável divergiu de algum arquivo local.
    #[error("{detalhe} — o jogo não abre até o patch ser aplicado")]
    IntegridadeDivergente {
        /// Detalhe da conferência de integridade.
        detalhe: String,
    },
    /// Não existe manifesto local para atualizar.
    #[error("sem manifesto para atualizar: {detalhe}")]
    ManifestoAusente {
        /// Motivo legível do estado ausente.
        detalhe: String,
    },
    /// O manifesto local foi reprovado na forma ou na assinatura.
    #[error("manifesto reprovado: {detalhe}")]
    ManifestoInvalido {
        /// Motivo legível da recusa.
        detalhe: String,
    },
    /// O cliente HTTP não pôde ser criado.
    #[error(transparent)]
    Http(#[from] HttpError),
    /// A fonte ou a aplicação recusou o patch antes de concluir a escrita.
    #[error(transparent)]
    Patch(#[from] PatchError),
    /// Falha ao consultar ou gravar a lista de canais do portal.
    #[error(transparent)]
    Canais(#[from] crate::aplicacao::sincronizar_canais::CanaisError),
}
