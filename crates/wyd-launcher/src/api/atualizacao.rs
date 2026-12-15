//! Preparação e aplicação do patch pela API fina, com progresso tipado.

use std::path::Path;

use crate::adaptador::http::FonteHttp;
use crate::aplicacao::aplicar_atualizacao;
use crate::modelo::manifesto::Manifest;
use crate::modelo::patch::Aplicado;
use crate::porta::fonte_http::Fonte;

use super::{Api, ErroApi, ManifestoLocal, Progresso};

/// Cria a fonte dos bytes do patch para um plano confiável.
///
/// A implementação real usa [`FonteHttp`] e entrega o progresso tipado; os testes de contrato
/// substituem a fábrica por um dublê em memória.
pub trait FabricaFonte {
    /// Monta uma fonte para `total` arquivos, ligada ao observador de progresso.
    fn criar(
        &self,
        total: usize,
        progresso: Box<dyn FnMut(Progresso)>,
    ) -> Result<Box<dyn Fonte>, ErroApi>;
}

/// Fábrica concreta da API local: `FonteHttp` em blocos com progresso.
pub(crate) struct FabricaHttp;

impl FabricaFonte for FabricaHttp {
    fn criar(
        &self,
        total: usize,
        progresso: Box<dyn FnMut(Progresso)>,
    ) -> Result<Box<dyn Fonte>, ErroApi> {
        let fonte = FonteHttp::new(total)
            .map_err(ErroApi::Http)?
            .com_progresso(progresso);
        Ok(Box::new(fonte))
    }
}

/// Manifesto já aprovado pela forma e, quando havia chave, pela assinatura.
///
/// A janela só lê `total` e `assinado` para log; o manifesto e o download continuam dentro
/// da API.
pub struct PlanoAtualizacao {
    pub(crate) manifesto: Manifest,
    total: usize,
    assinado: bool,
}

impl PlanoAtualizacao {
    /// Quantos arquivos o manifesto declara.
    #[must_use]
    pub fn total(&self) -> usize {
        self.total
    }

    /// `true` quando o launcher tinha chave pública embutida.
    #[must_use]
    pub fn assinado(&self) -> bool {
        self.assinado
    }
}

impl Api {
    /// Lê e confia no manifesto local antes de qualquer download.
    ///
    /// Manifesto ausente ou reprovado vira erro tipado; a janela não decide confiança nem lê
    /// assinatura.
    pub fn preparar_atualizacao(&self, dir: &Path) -> Result<PlanoAtualizacao, ErroApi> {
        let (manifesto, assinado) = match self.manifesto(dir) {
            ManifestoLocal::Confiavel {
                manifesto,
                assinado,
                ..
            } => (manifesto, assinado),
            ManifestoLocal::Ausente(detalhe) => {
                return Err(ErroApi::ManifestoAusente { detalhe });
            }
            ManifestoLocal::Invalido(detalhe) => {
                return Err(ErroApi::ManifestoInvalido { detalhe });
            }
        };
        let total = manifesto.files.len();
        Ok(PlanoAtualizacao {
            manifesto,
            total,
            assinado,
        })
    }

    /// Baixa os arquivos do plano e aplica o patch conferindo tamanho e `sha256`.
    ///
    /// A conferência e o rollback ficam em [`aplicacao::aplicar_atualizacao`]; a fonte entrega
    /// os bytes e recebe o observador de progresso tipado. Erro de hash, tamanho ou fonte volta
    /// tipado em [`ErroApi`] sem deixar arquivo parcial na pasta.
    pub fn aplicar_atualizacao(
        &self,
        plano: &PlanoAtualizacao,
        dir: &Path,
        progresso: impl FnMut(Progresso) + 'static,
    ) -> Result<Aplicado, ErroApi> {
        let mut fonte = self.fonte.criar(plano.total, Box::new(progresso))?;
        aplicar_atualizacao::aplicar(&plano.manifesto, fonte.as_mut(), self.arquivo.as_ref(), dir)
            .map_err(ErroApi::Patch)
    }
}
