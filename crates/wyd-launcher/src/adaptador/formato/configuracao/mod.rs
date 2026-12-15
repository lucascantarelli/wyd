//! Codec binário do `Config.bin` — 30 bytes, 14 posições `i16`.
//!
//! O tipo e as regras puras ficam em [`crate::modelo::configuracao`]; este adaptador lê e
//! escreve o layout do cliente em seções: cabeçalho (versão), posições e trailer legado.

mod cabecalho;
mod posicoes;
mod trailer;

use crate::modelo::configuracao::{ConfigError, ConfigJogo, TAMANHO, TAMANHO_COM_TRAILER};

impl ConfigJogo {
    /// Lê a struct de 30 bytes (aceita o trailer legado de 2 bytes, preservado).
    pub fn parse(bytes: &[u8]) -> Result<Self, ConfigError> {
        if bytes.len() != TAMANHO && bytes.len() != TAMANHO_COM_TRAILER {
            return Err(ConfigError::Tamanho(bytes.len()));
        }
        let versao = cabecalho::ler(bytes);
        let bruto = posicoes::ler(bytes);
        let (trailer, tem_trailer) = trailer::ler(bytes);
        // Sem `validar()`: o cliente aplica o `i16` que veio (recorta só o brilho) e um
        // arquivo do jogador com valor fora da faixa da janela não pode ser descartado.
        Ok(Self {
            versao,
            bruto,
            trailer,
            tem_trailer,
        })
    }

    /// Serializa na forma exata que o cliente lê, mantendo o trailer quando existia.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(if self.tem_trailer {
            TAMANHO_COM_TRAILER
        } else {
            TAMANHO
        });
        cabecalho::escrever(&mut bytes, self.versao);
        posicoes::escrever(&mut bytes, &self.bruto);
        trailer::escrever(&mut bytes, self.trailer, self.tem_trailer);
        bytes
    }
}
