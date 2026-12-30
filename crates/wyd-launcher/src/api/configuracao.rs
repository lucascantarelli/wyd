//! Formulário de configuração da janela e gravação pela API fina.

use std::path::Path;

use serde::Deserialize;

use crate::aplicacao::preparar_configuracao::{self, Gravacao};

use super::{Api, ErroApi};

/// O que o formulário envia ao salvar.
///
/// Só os campos que o cliente realmente aplica: `Config[1]` (qualidade dos efeitos) é lido e
/// sobrescrito para 1 por `WYD.exe`, e `Config[9]`/`Config[13]` são forçados; expor esses três
/// seria prometer o que o jogo ignora.
///
/// `deny_unknown_fields` impede controle morto: campo que a página envie sem posição
/// correspondente no cliente falha com erro legível em vez de ser descartado em silêncio.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntradaConfig {
    /// Índice da tabela de modos de vídeo (1..=11).
    pub modo_video: u8,
    /// Volume dos efeitos (0..=100).
    pub som: u8,
    /// Volume da música (0..=100).
    pub musica: u8,
    /// Brilho da cena (0..=100).
    pub brilho: u8,
    /// `true` abre em janela; `false` em tela cheia.
    pub janela: bool,
    /// `true` liga a aceleração DXT.
    pub dxt: bool,
    /// Cursor (`1` sistema, `2` jogo).
    pub cursor: u8,
    /// `true` liga a câmera giratória.
    pub camera_giratoria: bool,
}

impl Api {
    /// Aplica os oito campos do formulário ao `Config.bin` pelo adaptador de arquivo.
    ///
    /// O arquivo existente é a fonte de verdade: ausente ou recusado vira erro, sem config
    /// sintetizada. A leitura preserva os bytes fora do formulário; cada `definir_*` valida a
    /// faixa antes de gravar. Devolve o relatório (`changed = false` quando era idêntico).
    pub fn salvar(&self, dir: &Path, entrada: &EntradaConfig) -> Result<Gravacao, ErroApi> {
        let mut cfg = preparar_configuracao::ler(dir, self.arquivo.as_ref())?;
        cfg.definir_modo_video(entrada.modo_video)?;
        cfg.definir_som(entrada.som)?;
        cfg.definir_musica(entrada.musica)?;
        cfg.definir_brilho(entrada.brilho)?;
        // `suavizacao` não é tocada: o cliente a força em 1 de qualquer forma.
        cfg.definir_janela(entrada.janela)?;
        cfg.definir_dxt(entrada.dxt)?;
        cfg.definir_cursor(entrada.cursor)?;
        cfg.definir_camera_giratoria(entrada.camera_giratoria)?;
        preparar_configuracao::salvar(dir, &cfg, self.arquivo.as_ref())
            .map_err(ErroApi::Configuracao)
    }
}
