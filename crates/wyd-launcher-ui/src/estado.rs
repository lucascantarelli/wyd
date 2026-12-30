//! Estado exibido pela página da janela e sua conversão para os DTOs da página.

use std::fmt;
use std::path::{Path, PathBuf};

use serde::Serialize;
use wyd_launcher::api;

/// Um modo de vídeo da tabela do cliente, como a página o desenha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModoDto {
    /// Índice gravado em `Config[0]`.
    pub indice: u8,
    /// Rótulo curto (`640×480`).
    pub rotulo: String,
    /// Resolução e profundidade de cor que o cliente pede para este índice.
    pub descricao: String,
    /// Largura em pixels.
    pub largura: u32,
    /// Altura em pixels.
    pub altura: u32,
}

/// Configuração efetiva, já na forma plana que o formulário consome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConfigDto {
    /// Índice do modo de vídeo (1..=11).
    pub modo_video: u8,
    /// Rótulo curto da resolução (`1024×768`).
    pub resolucao: String,
    /// Volume dos efeitos (0..=100).
    pub som: u8,
    /// Volume da música (0..=100).
    pub musica: u8,
    /// Brilho (0..=100).
    pub brilho: u8,
    /// `true` quando abre em janela.
    pub janela: bool,
    /// `true` quando DXT está ligado.
    pub dxt: bool,
    /// Cursor: `1` sistema, `2` jogo (`0x54a52c`).
    pub cursor: u8,
    /// `true` quando a câmera giratória está ligada (`0x54a43d`).
    pub camera_giratoria: bool,
}

/// Resultado da conferência do manifesto local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IntegridadeDto {
    /// `ok`, `divergente`, `ausente` ou `invalido`.
    pub estado: String,
    /// Frase pronta para o rodapé da janela.
    pub detalhe: String,
    /// Arquivos verificados (0 quando não há manifesto).
    pub arquivos: usize,
}

/// Um canal conectável lido da pasta do cliente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CanalDto {
    /// Grupo (1..9).
    pub grupo: usize,
    /// Canal (1..10).
    pub canal: usize,
    /// Host puro gravado no `serverlist.bin`.
    pub endereco: String,
    /// Nome do grupo em `sn.bin`.
    pub servidor: String,
}

/// Tudo que a página estática precisa para se desenhar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstadoDto {
    /// Pasta do jogo resolvida.
    pub pasta: String,
    /// Nome do executável configurado.
    pub executavel: String,
    /// `true` quando o executável existe na pasta.
    pub executavel_presente: bool,
    /// Configuração lida do `Config.bin`; ausente quando o arquivo não existe ou é recusado.
    pub config: Option<ConfigDto>,
    /// Tabela de modos de vídeo do cliente.
    pub modos: Vec<ModoDto>,
    /// Resultado da conferência do manifesto.
    pub integridade: IntegridadeDto,
    /// Avisos sobre o `Config.bin` (arquivo ausente ou recusado), sem config sintetizada. O
    /// estado da integridade já vai em [`IntegridadeDto::detalhe`] e não é repetido aqui.
    pub avisos: Vec<String>,
    /// Canais conectáveis gravados em `serverlist.bin`/`sn.bin`.
    pub canais: Vec<CanalDto>,
}

/// Estado explícito da tela, com pasta e executável que valem para os comandos.
///
/// A tela nasce carregando; a leitura do núcleo conclui para [`Self::Pronta`], e uma nova
/// carga (`recarregar` ou `trocar_pasta`) volta a [`Self::Carregando`]. Nenhuma transição
/// abre arquivo ou processo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoDaTela {
    /// Leitura pendente para a pasta e o executável informados.
    Carregando {
        /// Pasta do jogo que será lida.
        dir: PathBuf,
        /// Nome do executável dentro da pasta.
        exe: String,
    },
    /// Leitura concluída; o DTO é o último estado exibido pela página.
    Pronta {
        /// Pasta do jogo lida.
        dir: PathBuf,
        /// Nome do executável dentro da pasta.
        exe: String,
        /// Estado serializável devolvido à página.
        estado: Box<EstadoDto>,
    },
}

/// Transição recusada porque o estado atual da tela não a permite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransicaoInvalida {
    /// `concluir` só faz sentido enquanto a tela está carregando.
    ConcluirForaDeCarregamento,
    /// `recarregar` não pode começar uma carga sobre outra carga em andamento.
    RecarregarCarregando,
    /// `trocar_pasta` não pode trocar a pasta durante uma carga em andamento.
    TrocarPastaCarregando,
}

impl fmt::Display for TransicaoInvalida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConcluirForaDeCarregamento => {
                write!(f, "não há carregamento pendente para concluir")
            }
            Self::RecarregarCarregando => write!(f, "a tela já está carregando"),
            Self::TrocarPastaCarregando => {
                write!(f, "não é possível trocar a pasta enquanto a tela carrega")
            }
        }
    }
}

impl std::error::Error for TransicaoInvalida {}

impl EstadoDaTela {
    /// Cria a tela no estado de carga pendente para a pasta e o executável.
    #[must_use]
    pub fn carregando(dir: impl Into<PathBuf>, exe: impl Into<String>) -> Self {
        Self::Carregando {
            dir: dir.into(),
            exe: exe.into(),
        }
    }

    /// Pasta do jogo que vale para o estado atual.
    #[must_use]
    pub fn dir(&self) -> &Path {
        match self {
            Self::Carregando { dir, .. } | Self::Pronta { dir, .. } => dir,
        }
    }

    /// Nome do executável que vale para o estado atual.
    #[must_use]
    pub fn exe(&self) -> &str {
        match self {
            Self::Carregando { exe, .. } | Self::Pronta { exe, .. } => exe,
        }
    }

    /// `true` enquanto uma leitura está pendente.
    #[must_use]
    pub fn esta_carregando(&self) -> bool {
        matches!(self, Self::Carregando { .. })
    }

    /// Último DTO concluído, quando a tela está pronta.
    #[must_use]
    pub fn estado(&self) -> Option<&EstadoDto> {
        match self {
            Self::Pronta { estado, .. } => Some(estado.as_ref()),
            Self::Carregando { .. } => None,
        }
    }

    /// Conclui a leitura pendente com o DTO recebido do núcleo.
    pub fn concluir(&mut self, estado: EstadoDto) -> Result<(), TransicaoInvalida> {
        let (dir, exe) = match self {
            Self::Carregando { dir, exe } => (dir.clone(), exe.clone()),
            Self::Pronta { .. } => return Err(TransicaoInvalida::ConcluirForaDeCarregamento),
        };
        *self = Self::Pronta {
            dir,
            exe,
            estado: Box::new(estado),
        };
        Ok(())
    }

    /// Volta a carregar mantendo a pasta e o executável atuais.
    pub fn recarregar(&mut self) -> Result<(), TransicaoInvalida> {
        let (dir, exe) = match self {
            Self::Pronta { dir, exe, .. } => (dir.clone(), exe.clone()),
            Self::Carregando { .. } => return Err(TransicaoInvalida::RecarregarCarregando),
        };
        *self = Self::Carregando { dir, exe };
        Ok(())
    }

    /// Troca a pasta do jogo e volta a carregar, preservando o nome do executável.
    pub fn trocar_pasta(&mut self, dir: impl Into<PathBuf>) -> Result<(), TransicaoInvalida> {
        let exe = match self {
            Self::Pronta { exe, .. } => exe.clone(),
            Self::Carregando { .. } => return Err(TransicaoInvalida::TrocarPastaCarregando),
        };
        *self = Self::Carregando {
            dir: dir.into(),
            exe,
        };
        Ok(())
    }
}

/// Converte a configuração do núcleo para o DTO plano do formulário.
#[must_use]
pub fn config_dto(cfg: &api::ConfigEstado) -> ConfigDto {
    ConfigDto {
        modo_video: cfg.modo_video,
        resolucao: cfg.resolucao.clone(),
        som: cfg.som,
        musica: cfg.musica,
        brilho: cfg.brilho,
        janela: cfg.janela,
        dxt: cfg.dxt,
        cursor: cfg.cursor,
        camera_giratoria: cfg.camera_giratoria,
    }
}

/// Converte a conferência de integridade do núcleo para o DTO da página.
#[must_use]
pub fn integridade_dto(conferencia: &api::Integridade) -> IntegridadeDto {
    IntegridadeDto {
        estado: conferencia.situacao.as_str().to_string(),
        detalhe: conferencia.detalhe.clone(),
        arquivos: conferencia.arquivos,
    }
}

/// Converte o estado devolvido pela API fina para os DTOs serializáveis da página.
#[must_use]
pub fn estado_dto(estado: api::Estado) -> EstadoDto {
    EstadoDto {
        pasta: estado.pasta,
        executavel: estado.executavel,
        executavel_presente: estado.executavel_presente,
        config: estado.config.as_ref().map(config_dto),
        modos: estado
            .modos
            .into_iter()
            .map(|modo| ModoDto {
                indice: modo.indice,
                rotulo: modo.rotulo,
                descricao: modo.descricao,
                largura: modo.largura,
                altura: modo.altura,
            })
            .collect(),
        integridade: integridade_dto(&estado.integridade),
        avisos: estado.avisos,
        canais: estado
            .canais
            .into_iter()
            .map(|canal| CanalDto {
                grupo: canal.grupo,
                canal: canal.canal,
                endereco: canal.endereco,
                servidor: canal.servidor,
            })
            .collect(),
    }
}
