//! Estado exibido pela página da janela, montado pela API fina.

use std::path::Path;

use crate::aplicacao::preparar_configuracao;
use crate::modelo::configuracao::MODOS;

use super::estado::Integridade;
use super::Api;

/// Valores da configuração efetiva já prontos para o formulário da página.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigEstado {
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
    /// Cursor (`1` sistema, `2` jogo).
    pub cursor: u8,
    /// `true` quando a câmera giratória está ligada.
    pub camera_giratoria: bool,
}

/// Um modo de vídeo da tabela do cliente, como a página o desenha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModoEstado {
    /// Índice gravado em `Config[0]`.
    pub indice: u8,
    /// Rótulo curto (`640×480`).
    pub rotulo: String,
    /// Descrição com a profundidade de cor.
    pub descricao: String,
    /// Largura em pixels.
    pub largura: u32,
    /// Altura em pixels.
    pub altura: u32,
}

/// Tudo o que a página da janela precisa para se desenhar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estado {
    /// Pasta do jogo resolvida.
    pub pasta: String,
    /// Nome do executável configurado.
    pub executavel: String,
    /// `true` quando o executável existe na pasta.
    pub executavel_presente: bool,
    /// Configuração efetiva (ou padrão com aviso).
    pub config: ConfigEstado,
    /// Tabela de modos de vídeo do cliente.
    pub modos: Vec<ModoEstado>,
    /// Resultado da conferência do manifesto.
    pub integridade: Integridade,
    /// Avisos de fallback da configuração (arquivo ausente ou recusado).
    pub avisos: Vec<String>,
}

impl Api {
    /// Lê a configuração e a integridade e monta o estado exibido pela página.
    #[must_use]
    pub fn estado(&self, dir: &Path, exe: &str) -> Estado {
        let (cfg, aviso) = preparar_configuracao::ler_ou_padrao(dir, self.arquivo.as_ref());
        let integridade = self.integridade(dir);
        Estado {
            pasta: dir.display().to_string(),
            executavel: exe.to_string(),
            executavel_presente: self.arquivo.eh_arquivo(&dir.join(exe)),
            config: ConfigEstado {
                modo_video: cfg.modo_video_index() as u8,
                resolucao: cfg.modo_video().rotulo(),
                som: cfg.som(),
                musica: cfg.musica(),
                brilho: cfg.brilho(),
                janela: cfg.janela(),
                dxt: cfg.dxt(),
                cursor: cfg.cursor(),
                camera_giratoria: cfg.camera_giratoria(),
            },
            modos: MODOS
                .iter()
                .map(|modo| ModoEstado {
                    indice: modo.indice,
                    rotulo: modo.rotulo(),
                    descricao: modo.descricao(),
                    largura: modo.largura,
                    altura: modo.altura,
                })
                .collect(),
            integridade,
            avisos: aviso.into_iter().collect(),
        }
    }
}
