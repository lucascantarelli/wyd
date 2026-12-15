//! Manifesto confiável e integridade — tudo lido pelas portas da API.

use std::io;
use std::path::Path;

use crate::aplicacao::verificar_manifesto;
use crate::dominio::assinatura::TrustStore;
use crate::modelo::manifesto::Manifest;

use super::Api;

/// Situação tipada da conferência do manifesto local.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoIntegridade {
    /// Sem manifesto local ou apenas o `manifest.txt` legado.
    Ausente,
    /// Manifesto ou assinatura recusados, ou conferência impossível.
    Invalido,
    /// Manifesto confiável, mas arquivo local faltando, com tamanho ou hash diferente.
    Divergente,
    /// Todos os arquivos declarados conferem.
    Ok,
}

impl SituacaoIntegridade {
    /// Texto estável usado pelos DTOs e pelos logs da janela.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ausente => "ausente",
            Self::Invalido => "invalido",
            Self::Divergente => "divergente",
            Self::Ok => "ok",
        }
    }
}

/// Resultado tipado da conferência de integridade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Integridade {
    /// Situação da conferência.
    pub situacao: SituacaoIntegridade,
    /// Frase pronta para o rodapé e o log.
    pub detalhe: String,
    /// Arquivos declarados no manifesto (0 quando não há manifesto).
    pub arquivos: usize,
    /// Quantos arquivos divergiram.
    pub divergencias: usize,
    /// Se o launcher tinha chave pública embutida na conferência.
    pub assinado: bool,
    /// O manifesto tinha chave embutida, mas não havia `manifest.json.sig`.
    pub assinatura_ausente: bool,
}

impl Integridade {
    /// Selo textual de assinatura usado nos logs.
    #[must_use]
    pub fn selo(&self) -> &'static str {
        if self.assinado {
            "assinado"
        } else {
            "não assinado"
        }
    }
}

/// Manifesto local já passado pela confiança do launcher.
///
/// É o mesmo julgamento para o selo de integridade e para o botão Atualizar: manifesto cuja
/// assinatura reprova não serve nem para conferir hash nem para baixar patch.
#[derive(Debug)]
pub enum ManifestoLocal {
    /// Ausente (ou só o `manifest.txt` legado): nada a conferir nem a atualizar.
    Ausente(String),
    /// Presente e recusado na forma ou na assinatura.
    Invalido(String),
    /// Presente e confiável; `assinado` diz se havia chave embutida.
    Confiavel {
        /// Manifesto validado e, quando havia chave, com assinatura conferida.
        manifesto: Manifest,
        /// `true` quando havia chave pública embutida; o selo acompanha esse julgamento.
        assinado: bool,
        /// `true` quando havia chave, mas o arquivo `manifest.json.sig` não existia.
        assinatura_ausente: bool,
    },
}

fn ler_texto(
    arquivo: &dyn crate::porta::arquivo::Arquivo,
    caminho: &Path,
) -> io::Result<Option<String>> {
    match arquivo.ler(caminho)? {
        Some(bytes) => String::from_utf8(bytes).map(Some).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "stream did not contain valid UTF-8",
            )
        }),
        None => Ok(None),
    }
}

impl Api {
    /// Lê o `manifest.json`, valida a forma e confere a assinatura quando há chave confiada.
    ///
    /// Contrato (o mesmo do launcher):
    /// - ausente ou legado (`manifest.txt`) → [`ManifestoLocal::Ausente`];
    /// - JSON inválido, ilegível ou assinatura inválida → [`ManifestoLocal::Invalido`];
    /// - forma válida → confere `.sig` quando há chave; assinatura ausente não bloqueia, mas o
    ///   chamador recebe `assinatura_ausente = true`.
    #[must_use]
    pub fn manifesto(&self, dir: &Path) -> ManifestoLocal {
        let caminho_json = dir.join("manifest.json");
        let texto_json = match ler_texto(self.arquivo.as_ref(), &caminho_json) {
            Ok(Some(texto)) => texto,
            Ok(None) => {
                if self.arquivo.existe(&dir.join("manifest.txt")) {
                    return ManifestoLocal::Ausente(
                        "manifesto em formato legado (sem conferência): manifest.txt presente"
                            .to_string(),
                    );
                }
                return ManifestoLocal::Ausente("sem manifesto local: nada a conferir".to_string());
            }
            Err(erro) => {
                return ManifestoLocal::Invalido(format!("manifesto ilegível: {erro}"));
            }
        };

        let manifesto = match Manifest::from_json(&texto_json) {
            Ok(manifesto) => manifesto,
            Err(erro) => {
                return ManifestoLocal::Invalido(format!("manifesto inválido: {erro}"));
            }
        };

        let assinado = !self.chaves.is_empty();
        let mut assinatura_ausente = false;
        if assinado {
            let sig_path = dir.join("manifest.json.sig");
            let sig_texto = match ler_texto(self.arquivo.as_ref(), &sig_path) {
                Ok(Some(texto)) => Some(texto),
                Ok(None) => {
                    assinatura_ausente = true;
                    None
                }
                Err(erro) => {
                    return ManifestoLocal::Invalido(format!("assinatura ilegível: {erro}"));
                }
            };
            if let Some(sig_texto) = sig_texto {
                let store = TrustStore::new(self.chaves.iter().cloned());
                let key_id = manifesto
                    .key_id
                    .clone()
                    .unwrap_or_else(|| "default".to_string());
                if let Err(erro) = store.verify(&key_id, &texto_json, &sig_texto) {
                    return ManifestoLocal::Invalido(format!("assinatura inválida: {erro}"));
                }
            }
        }

        ManifestoLocal::Confiavel {
            manifesto,
            assinado,
            assinatura_ausente,
        }
    }

    /// Confere o `manifest.json` da pasta e classifica a integridade tipada.
    ///
    /// Divergência é resultado, não erro de execução; o botão Atualizar usa o mesmo
    /// manifesto confiável para preparar o patch.
    #[must_use]
    pub fn integridade(&self, dir: &Path) -> Integridade {
        let (manifesto, assinado, assinatura_ausente) = match self.manifesto(dir) {
            ManifestoLocal::Ausente(detalhe) => {
                return Integridade {
                    situacao: SituacaoIntegridade::Ausente,
                    detalhe,
                    arquivos: 0,
                    divergencias: 0,
                    assinado: false,
                    assinatura_ausente: false,
                };
            }
            ManifestoLocal::Invalido(detalhe) => {
                return Integridade {
                    situacao: SituacaoIntegridade::Invalido,
                    detalhe,
                    arquivos: 0,
                    divergencias: 0,
                    assinado: false,
                    assinatura_ausente: false,
                };
            }
            ManifestoLocal::Confiavel {
                manifesto,
                assinado,
                assinatura_ausente,
            } => (manifesto, assinado, assinatura_ausente),
        };

        match verificar_manifesto::verificar(&manifesto, self.arquivo.as_ref(), dir) {
            Ok(relatorio) if relatorio.is_ok() => {
                let selo = if assinado {
                    "assinado"
                } else {
                    "não assinado"
                };
                Integridade {
                    situacao: SituacaoIntegridade::Ok,
                    detalhe: format!("{} arquivo(s) íntegro(s) ({selo})", relatorio.checked),
                    arquivos: relatorio.checked,
                    divergencias: 0,
                    assinado,
                    assinatura_ausente,
                }
            }
            Ok(relatorio) => Integridade {
                situacao: SituacaoIntegridade::Divergente,
                detalhe: format!(
                    "{} de {} arquivo(s) divergente(s); o jogo não abre",
                    relatorio.divergences.len(),
                    relatorio.checked
                ),
                arquivos: relatorio.checked,
                divergencias: relatorio.divergences.len(),
                assinado,
                assinatura_ausente,
            },
            Err(erro) => Integridade {
                situacao: SituacaoIntegridade::Invalido,
                detalhe: format!("conferência impossível: {erro}"),
                arquivos: 0,
                divergencias: 0,
                assinado,
                assinatura_ausente,
            },
        }
    }
}
