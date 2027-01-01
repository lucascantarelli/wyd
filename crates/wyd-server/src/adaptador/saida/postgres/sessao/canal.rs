//! Leitura de `game.server_channel` sobre [`super::SessaoPostgres`].

use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

use super::SessaoPostgres;
use crate::dominio::canal_regras::{ConfiguracaoDoCanal, EstadoDoCanal, PapelDoCanal};

pub(super) fn estado(
    banco: &SessaoPostgres,
    grupo: i16,
    canal: i16,
) -> Result<Option<EstadoDoCanal>, StoreError> {
    banco.em_contexto(|| {
        let Some(linha) = banco.core().canal_do_grupo(grupo, canal)? else {
            return Ok(None);
        };
        let papel = PapelDoCanal::de_texto(&linha.role)
            .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
        let sessoes_vivas = u32::try_from(linha.sessoes_vivas)
            .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
        Ok(Some(EstadoDoCanal {
            configuracao: ConfiguracaoDoCanal {
                enabled: linha.enabled,
                max_players: linha.max_players,
                maintenance: linha.maintenance,
                papel,
            },
            sessoes_vivas,
        }))
    })
}
