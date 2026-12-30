//! API fina para a janela (`wyd-launcher-ui`).
//!
//! Esta camada de entrada compõe os casos de uso de [`crate::aplicacao`] com as portas
//! [`crate::porta`] e os adaptadores locais. A UI conversa só com [`Api`], recebe erro
//! tipado ([`ErroApi`]) e progresso tipado ([`Progresso`]); não verifica assinatura nem
//! aplica patch. Para testes de contrato, [`Api::com_portas`] aceita dublês de arquivo,
//! processo e fonte do patch.

mod atualizacao;
mod canais;
mod configuracao;
mod erro;
mod estado;
mod jogo;
mod tela;

use std::io;
use std::path::Path;

use crate::adaptador::arquivo::ArquivoLocal;
use crate::adaptador::processo::ProcessoLocal;
use crate::dominio::assinatura::ler_chaves;
use crate::porta::arquivo::Arquivo;
use crate::porta::canais::FonteCanais;
use crate::porta::processo::Processo;

pub use crate::adaptador::http::Progresso;
pub use crate::aplicacao::abrir_jogo::{JogoError, EXE_PADRAO};
pub use crate::aplicacao::preparar_configuracao::Gravacao;
pub use crate::aplicacao::sincronizar_canais::RelatorioCanais;
pub use crate::dominio::assinatura::PublicKey;
pub use crate::modelo::manifesto::Manifest;
pub use crate::modelo::patch::Aplicado;
pub use atualizacao::{FabricaFonte, PlanoAtualizacao};
pub use canais::CanalEstado;
pub use configuracao::EntradaConfig;
pub use erro::ErroApi;
pub use estado::{Integridade, ManifestoLocal, SituacaoIntegridade};
pub use jogo::JogoAberto;
pub use tela::{ConfigEstado, Estado, ModoEstado};

use atualizacao::FabricaHttp;

/// URL padrão da lista pública de canais do portal local.
pub const URL_CANAIS_PADRAO: &str = "http://127.0.0.1:3000/api/canais";

fn url_canais_do_ambiente() -> String {
    std::env::var("WYD_LAUNCHER_CANAIS_URL")
        .ok()
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| URL_CANAIS_PADRAO.to_string())
}

fn sem_canais_do_ambiente() -> bool {
    std::env::var("WYD_LAUNCHER_SEM_CANAIS")
        .ok()
        .is_some_and(|valor| matches!(valor.trim().to_ascii_lowercase().as_str(), "1" | "true"))
}

/// Ponto de entrada da janela no núcleo do launcher.
///
/// O caminho real usa [`Api::local_com_chaves_publicas`] com os adaptadores locais. Os testes
/// de contrato usam [`Api::com_portas`] para substituir arquivo, processo e fonte do patch por
/// dublês.
pub struct Api {
    pub(crate) arquivo: Box<dyn Arquivo>,
    pub(crate) processo: Box<dyn Processo>,
    pub(crate) fonte: Box<dyn FabricaFonte>,
    pub(crate) fonte_canais: Option<Box<dyn FonteCanais>>,
    pub(crate) canais_url: String,
    pub(crate) sincronizar_canais_ativo: bool,
    pub(crate) chaves: Vec<PublicKey>,
}

impl Api {
    /// Monta a API com os adaptadores locais e as chaves públicas confiadas.
    #[must_use]
    pub fn local(chaves: impl IntoIterator<Item = PublicKey>) -> Self {
        Self {
            arquivo: Box::new(ArquivoLocal),
            processo: Box::new(
                std::env::current_exe()
                    .map(ProcessoLocal::com_executavel)
                    .unwrap_or_default(),
            ),
            fonte: Box::new(FabricaHttp),
            fonte_canais: None,
            canais_url: url_canais_do_ambiente(),
            sincronizar_canais_ativo: !sem_canais_do_ambiente(),
            chaves: chaves.into_iter().collect(),
        }
    }

    /// Monta a API local com o texto de chaves públicas embutido em compile-time.
    ///
    /// O chamador entrega o valor de `WYD_MANIFEST_PUBLIC_KEY` que o próprio binário embute;
    /// texto ausente ou vazio cai no modo "não assinado" já documentado no spec do manifesto.
    #[must_use]
    pub fn local_com_chaves_publicas(texto: Option<&str>) -> Self {
        Self::local(texto.map(ler_chaves).unwrap_or_default())
    }

    /// Monta a API com portas e chaves injetadas — usado por testes de contrato.
    ///
    /// O chamador é responsável por entregar implementações que respeitem os mesmos contratos
    /// de [`Arquivo`], [`Processo`] e [`FabricaFonte`].
    #[must_use]
    pub fn com_portas(
        arquivo: Box<dyn Arquivo>,
        processo: Box<dyn Processo>,
        fonte: Box<dyn FabricaFonte>,
        chaves: Vec<PublicKey>,
    ) -> Self {
        Self {
            arquivo,
            processo,
            fonte,
            fonte_canais: None,
            canais_url: URL_CANAIS_PADRAO.to_string(),
            sincronizar_canais_ativo: true,
            chaves,
        }
    }

    /// Substitui a fonte HTTP de canais e a URL consultada — usado por testes de contrato.
    #[must_use]
    pub fn com_fonte_canais(
        mut self,
        fonte_canais: Box<dyn FonteCanais>,
        url: impl Into<String>,
    ) -> Self {
        self.fonte_canais = Some(fonte_canais);
        self.canais_url = url.into();
        self
    }

    /// Desliga a sincronização de canais nesta instância.
    ///
    /// O fluxo de captura usa isto (por `WYD_LAUNCHER_SEM_CANAIS=1`) para preservar o
    /// `serverlist.bin`/`sn.bin` adaptados pelo ECAP; os testes usam o método direto.
    #[must_use]
    pub fn sem_sincronizacao_canais(mut self) -> Self {
        self.sincronizar_canais_ativo = false;
        self
    }

    /// Informa se esta instância sincroniza canais ao abrir e no Jogar.
    #[must_use]
    pub fn sincronizacao_canais_ativa(&self) -> bool {
        self.sincronizar_canais_ativo
    }
}

/// Restaura, na abertura do launcher, o `WYD.exe` deixado ajustado por queda do auxiliar.
///
/// Encaminha para [`crate::adaptador::processo::restaurar_ajuste_pendente`]: não altera arquivo
/// fora da build 7662, respeita auxiliar ativo e preserva o backup se o executável ainda estiver
/// em uso por um cliente antigo.
pub fn restaurar_ajuste_pendente(programa: &Path) -> io::Result<()> {
    crate::adaptador::processo::restaurar_ajuste_pendente(programa)
}

/// Executa o cliente 7662 no modo auxiliar do launcher (uso interno do botão Jogar).
///
/// Encaminha para [`crate::adaptador::processo::executar_cliente_ajustado`]: mantém o ajuste de
/// render target ativo só enquanto o cliente roda, grava backup de recuperação e restaura o
/// `WYD.exe` original quando o último cliente termina.
pub fn executar_cliente_ajustado<F>(
    programa: &Path,
    argumentos: &[String],
    diretorio: &Path,
    ao_iniciar: F,
) -> io::Result<()>
where
    F: FnOnce(u32),
{
    crate::adaptador::processo::executar_cliente_ajustado(
        programa, argumentos, diretorio, ao_iniciar,
    )
}
