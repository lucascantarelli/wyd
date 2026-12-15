//! Regras puras da lista de servidores/canais.
//!
//! Validação de grupo/canal, extração de canais conectáveis e linhas preenchidas operam só sobre
//! os tipos de [`crate::modelo::canal`]. O formato binário continua em [`crate::serverlist`] até a
//! fase `L4`.

use crate::modelo::canal::{CanalJogo, SnInfo, CHANNEL_COUNT, GROUP_COUNT};

/// Células preenchidas do `.bin`, no formato do `servers.txt`.
pub fn filled(grid: &[Vec<String>]) -> Vec<String> {
    let mut lines = Vec::new();
    for (group, channels) in grid.iter().enumerate() {
        for (channel, addr) in channels.iter().enumerate() {
            if !addr.is_empty() {
                lines.push(format!("{group} {channel} {addr}"));
            }
        }
    }
    lines
}

/// Erro de validação de canal.
#[derive(Debug, PartialEq, Eq)]
pub enum ListaError {
    /// Canal fora de `1..CHANNEL_COUNT`.
    CanalForaDoIntervalo {
        /// Canal pedido.
        canal: usize,
    },
    /// Grupo fora de `0..GROUP_COUNT`.
    GrupoForaDoIntervalo {
        /// Grupo pedido.
        grupo: usize,
    },
    /// Canal 0 é a URL de status, não um canal conectável.
    CelulaDeStatus {
        /// Grupo dono da célula de status.
        grupo: usize,
    },
}

impl std::fmt::Display for ListaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CanalForaDoIntervalo { canal } => write!(f, "canal {canal} fora do intervalo"),
            Self::GrupoForaDoIntervalo { grupo } => write!(f, "grupo {grupo} fora do intervalo"),
            Self::CelulaDeStatus { grupo } => {
                write!(f, "grupo {grupo}: canal 0 é a célula de status")
            }
        }
    }
}

impl std::error::Error for ListaError {}

/// Recusa grupo/canal inválido antes de qualquer tentativa de conexão.
///
/// Regra da fatia `WYDLCH-F2` (DoD "canal inválido é recusado"): canal 0 é a URL de status e
/// não é conectável; grupo e canal fora da grade também não.
pub fn validar_canal(grupo: usize, canal: usize) -> Result<(), ListaError> {
    if grupo >= GROUP_COUNT {
        return Err(ListaError::GrupoForaDoIntervalo { grupo });
    }
    if canal == 0 {
        return Err(ListaError::CelulaDeStatus { grupo });
    }
    if canal >= CHANNEL_COUNT {
        return Err(ListaError::CanalForaDoIntervalo { canal });
    }
    Ok(())
}

/// Canais preenchidos da grade, prontos para a lista de conexão.
///
/// Lista vazia devolve vetor vazio (estado vazio do DoD), não erro: um cliente sem canal
/// configurado mostra a lista vazia e o launcher não tenta conectar.
pub fn canais_do_grid(grid: &[Vec<String>]) -> Vec<CanalJogo> {
    let mut canais = Vec::new();
    for (grupo, linha) in grid.iter().enumerate() {
        for (canal, endereco) in linha.iter().enumerate() {
            if canal == 0 || endereco.is_empty() {
                continue;
            }
            canais.push(CanalJogo {
                grupo,
                canal,
                endereco: endereco.clone(),
            });
        }
    }
    canais
}

/// Canais desenhados pelo cliente: `contadores[0] - 1`.
pub fn channel_row_count(sn: &SnInfo) -> usize {
    (sn.counters[0] - 1).max(0) as usize
}
