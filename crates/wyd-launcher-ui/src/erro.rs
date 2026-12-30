//! Tradução do erro tipado do núcleo para a mensagem exibida e registrada pela janela.

use wyd_launcher::api::ErroApi;

/// Mensagem curta de um erro do núcleo, com código estável para teste e log.
///
/// Não contém regra de negócio: só traduz o [`ErroApi`] sem acrescentar detalhe sensível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MensagemDeErro {
    codigo: &'static str,
    texto: String,
    registro_jogo: String,
    registro_integridade: Option<String>,
    registro_atualizar: String,
}

impl MensagemDeErro {
    /// Traduz o erro da API fina para a mensagem da janela e para o log do Jogar.
    #[must_use]
    pub fn de(erro: &ErroApi) -> Self {
        let codigo = match erro {
            ErroApi::Configuracao(_) => "configuracao",
            ErroApi::Plano(_) => "plano",
            ErroApi::Abertura(_) => "abertura",
            ErroApi::ElevacaoNecessaria => "elevacao-necessaria",
            ErroApi::IntegridadeDivergente { .. } => "integridade-divergente",
            ErroApi::ManifestoAusente { .. } => "manifesto-ausente",
            ErroApi::ManifestoInvalido { .. } => "manifesto-invalido",
            ErroApi::Http(_) => "http",
            ErroApi::Patch(_) => "patch",
            ErroApi::Canais(_) => "canais",
        };
        let texto = erro.to_string();
        let registro_jogo = match erro {
            ErroApi::ElevacaoNecessaria => "jogar: erro 740 (elevação exigida)".to_string(),
            ErroApi::Abertura(_) => format!("jogar: falha ao iniciar: {texto}"),
            _ => format!("jogar: {texto}"),
        };
        let registro_integridade = match erro {
            ErroApi::ManifestoInvalido { detalhe } => Some(format!("integridade: {detalhe}")),
            _ => None,
        };
        let registro_atualizar = format!("atualizar: {texto}");
        Self {
            codigo,
            texto,
            registro_jogo,
            registro_integridade,
            registro_atualizar,
        }
    }

    /// Código estável da categoria do erro.
    #[must_use]
    pub fn codigo(&self) -> &'static str {
        self.codigo
    }

    /// Texto curto devolvido à página.
    #[must_use]
    pub fn texto(&self) -> &str {
        &self.texto
    }

    /// Linha gravada em `WYDLauncher.log` quando o Jogar falha.
    #[must_use]
    pub fn registro_jogo(&self) -> &str {
        &self.registro_jogo
    }

    /// Linha de integridade a registrar antes de devolver o erro do Atualizar, quando houver.
    #[must_use]
    pub fn registro_integridade(&self) -> Option<&str> {
        self.registro_integridade.as_deref()
    }

    /// Linha gravada em `WYDLauncher.log` quando o Atualizar falha ao aplicar o patch.
    #[must_use]
    pub fn registro_atualizar(&self) -> &str {
        &self.registro_atualizar
    }
}
