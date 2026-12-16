//! Caso de uso de leitura e gravação do `Config.bin` sobre a porta de arquivo.
//!
//! O modelo, a tabela de modos e a validação de faixa ficam em
//! [`crate::modelo::configuracao`]. Aqui fica a política de fallback e a gravação atômica com
//! `.bak`; o acesso ao disco entra por [`Arquivo`].

use std::path::{Path, PathBuf};

use crate::modelo::configuracao::{ConfigError, ConfigJogo};
use crate::porta::arquivo::Arquivo;

/// Nome do arquivo que o cliente lê na pasta do jogo.
pub const FILE_NAME: &str = "Config.bin";

/// Relatório de uma gravação de `Config.bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gravacao {
    /// Caminho gravado.
    pub path: PathBuf,
    /// `false` quando o conteúdo era idêntico e nada foi reescrito.
    pub changed: bool,
    /// Bytes do arquivo resultante.
    pub bytes: usize,
    /// Backup criado na troca, quando havia arquivo anterior diferente.
    pub backup: Option<PathBuf>,
}

/// Lê `<dir>/Config.bin` pela porta de arquivo.
pub fn ler(dir: &Path, arquivo: &dyn Arquivo) -> Result<ConfigJogo, ConfigError> {
    let caminho = dir.join(FILE_NAME);
    let bytes = match arquivo.ler(&caminho) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Err(ConfigError::Ausente(caminho)),
        Err(e) => return Err(ConfigError::Io(e)),
    };
    ConfigJogo::parse(&bytes)
}

/// Lê a config do jogo ou devolve a padrão quando o arquivo ainda não existe.
///
/// A janela abre com alguma configuração mesmo em instalação nova; o motivo do fallback volta
/// junto para aparecer no rodapé.
pub fn ler_ou_padrao(dir: &Path, arquivo: &dyn Arquivo) -> (ConfigJogo, Option<String>) {
    match ler(dir, arquivo) {
        Ok(cfg) => (cfg, None),
        Err(ConfigError::Ausente(caminho)) => (
            ConfigJogo::padrao(),
            Some(format!(
                "Config.bin ainda não existe ({}); usando o padrão",
                caminho.display()
            )),
        ),
        Err(e) => (
            ConfigJogo::padrao(),
            Some(format!("Config.bin recusado: {e}")),
        ),
    }
}

/// Grava `<dir>/Config.bin` de forma atômica, com `.bak` do anterior, pela porta de arquivo.
///
/// Conteúdo idêntico não é reescrito (`changed = false`); troca de valor guarda o arquivo
/// anterior em `Config.bin.bak`, como o resto do launcher faz.
///
/// Não revalida faixas: quem protege a gravação são os `definir_*` (a janela não escolhe valor
/// fora da faixa), e revalidar aqui recusaria salvar a configuração de um jogador que veio do
/// cliente com valor que o cliente aplica.
pub fn salvar(
    dir: &Path,
    cfg: &ConfigJogo,
    arquivo: &dyn Arquivo,
) -> Result<Gravacao, ConfigError> {
    let destino = dir.join(FILE_NAME);
    let bytes = cfg.to_bytes();
    let anterior = arquivo.ler(&destino).map_err(ConfigError::Io)?;
    if anterior.as_deref() == Some(bytes.as_slice()) {
        return Ok(Gravacao {
            path: destino,
            changed: false,
            bytes: bytes.len(),
            backup: None,
        });
    }
    let mut backup = None;
    if let Some(anterior) = &anterior {
        let caminho_bak = dir.join(format!("{FILE_NAME}.bak"));
        arquivo
            .escrever(&caminho_bak, anterior)
            .map_err(ConfigError::Io)?;
        backup = Some(caminho_bak);
    }
    let tmp = dir.join(format!("{FILE_NAME}.tmp"));
    arquivo.escrever(&tmp, &bytes).map_err(ConfigError::Io)?;
    arquivo
        .substituir(&tmp, &destino)
        .map_err(ConfigError::Io)?;
    Ok(Gravacao {
        path: destino,
        changed: true,
        bytes: bytes.len(),
        backup,
    })
}
