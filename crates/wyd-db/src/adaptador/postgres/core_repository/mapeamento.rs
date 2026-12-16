//! Conversão entre linhas do banco e os snapshots do contrato C4.

use crate::adaptador::postgres::personagem::CharacterRow;
use crate::adaptador::postgres::sessao::SessionRow;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

/// Converte identificador sem sinal do core para o `BIGINT` do banco.
pub(super) fn i64_de_u64(valor: u64) -> Option<i64> {
    i64::try_from(valor).ok()
}

/// Converte valor `BIGINT` não negativo do banco para o campo sem sinal do snapshot.
pub(super) fn sem_sinal(valor: i64) -> Result<u64, StoreError> {
    u64::try_from(valor).map_err(|_| StoreError::Unavailable { retryable: false })
}

/// Converte o motivo textual do banco para a variante fechada do core.
#[must_use]
pub(super) fn motivo_de_texto(texto: &str) -> Option<ReleaseReason> {
    match texto {
        "disconnect" => Some(ReleaseReason::Disconnect),
        "reaper" => Some(ReleaseReason::Reaper),
        "character_deleted" => Some(ReleaseReason::CharacterDeleted),
        "admin" => Some(ReleaseReason::Admin),
        _ => None,
    }
}

/// Converte o motivo fechado do core para o texto aceito por `ck_session_motivo`.
#[must_use]
pub(super) fn texto_de_motivo(motivo: ReleaseReason) -> &'static str {
    match motivo {
        ReleaseReason::Disconnect => "disconnect",
        ReleaseReason::Reaper => "reaper",
        ReleaseReason::CharacterDeleted => "character_deleted",
        ReleaseReason::Admin => "admin",
    }
}

/// Monta o `SessionSnapshot` a partir da linha lida de `game.session`.
pub(super) fn sessao_para_snapshot(row: SessionRow) -> Result<SessionSnapshot, StoreError> {
    let released_reason = match row.released_reason.as_deref() {
        Some(texto) => {
            Some(motivo_de_texto(texto).ok_or(StoreError::Unavailable { retryable: false })?)
        }
        None => None,
    };
    Ok(SessionSnapshot {
        session_id: SessionId::novo(sem_sinal(row.id)?),
        account_id: AccountId::novo(sem_sinal(row.account_id)?),
        character_id: row
            .character_id
            .map(sem_sinal)
            .transpose()?
            .map(CharacterId::novo),
        group_id: row.group_id,
        channel: row.channel,
        client_version: row.client_version,
        opened_at_ms: sem_sinal(row.opened_at_millis)?,
        released_at_ms: row.released_at_millis.map(sem_sinal).transpose()?,
        released_reason,
    })
}

/// Monta o `CharacterSnapshot` escopado à conta.
pub(super) fn character_para_snapshot(row: CharacterRow) -> Result<CharacterSnapshot, StoreError> {
    Ok(CharacterSnapshot {
        character_id: CharacterId::novo(sem_sinal(row.id)?),
        account_id: AccountId::novo(sem_sinal(row.account_id)?),
        deleted_at_ms: row.deleted_at_millis.map(sem_sinal).transpose()?,
        content_version: row.content_version,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linha_sessao() -> SessionRow {
        SessionRow {
            id: 11,
            account_id: 22,
            character_id: Some(33),
            group_id: 1,
            channel: 2,
            client_version: 7662,
            opened_at_millis: 1_700_000_000_000,
            released_at_millis: Some(1_700_000_005_000),
            released_reason: Some("character_deleted".to_owned()),
        }
    }

    fn linha_personagem() -> CharacterRow {
        CharacterRow {
            id: 33,
            account_id: 22,
            name: "Heroi".to_owned(),
            class: 0,
            tier: "mortal".to_owned(),
            level: 1,
            exp: 0,
            coin: 0,
            magic: 0,
            learned_skill_mask: 0,
            score_bonus: 0,
            special_bonus: 0,
            skill_bonus: 0,
            critical: 0,
            save_mana: 0,
            recall_x: None,
            recall_y: None,
            pos_x: None,
            pos_y: None,
            content_version: 7,
            version: 0,
            deleted_at_millis: None,
        }
    }

    #[test]
    fn motivos_fechados_ida_e_volta() {
        for motivo in [
            ReleaseReason::Disconnect,
            ReleaseReason::Reaper,
            ReleaseReason::CharacterDeleted,
            ReleaseReason::Admin,
        ] {
            assert_eq!(motivo_de_texto(texto_de_motivo(motivo)), Some(motivo));
        }
        assert_eq!(motivo_de_texto("outro"), None);
    }

    #[test]
    fn snapshot_de_sessao_traduz_campos_e_timestamps() {
        let snapshot = sessao_para_snapshot(linha_sessao()).expect("linha válida");
        assert_eq!(snapshot.session_id, SessionId::novo(11));
        assert_eq!(snapshot.account_id, AccountId::novo(22));
        assert_eq!(snapshot.character_id, Some(CharacterId::novo(33)));
        assert_eq!(snapshot.opened_at_ms, 1_700_000_000_000);
        assert_eq!(snapshot.released_at_ms, Some(1_700_000_005_000));
        assert_eq!(
            snapshot.released_reason,
            Some(ReleaseReason::CharacterDeleted)
        );
        assert!(!snapshot.esta_viva());
    }

    #[test]
    fn snapshot_de_sessao_viva_nao_tem_motivo_nem_liberacao() {
        let mut linha = linha_sessao();
        linha.character_id = None;
        linha.released_at_millis = None;
        linha.released_reason = None;
        let snapshot = sessao_para_snapshot(linha).expect("linha válida");
        assert!(snapshot.esta_viva());
        assert_eq!(snapshot.released_at_ms, None);
        assert_eq!(snapshot.released_reason, None);
    }

    #[test]
    fn linha_corrompida_nao_vira_invariante_de_leitura() {
        let mut linha = linha_sessao();
        linha.released_reason = Some("desconhecido".to_owned());
        assert_eq!(
            sessao_para_snapshot(linha),
            Err(StoreError::Unavailable { retryable: false })
        );
        let mut linha = linha_sessao();
        linha.opened_at_millis = -1;
        assert_eq!(
            sessao_para_snapshot(linha),
            Err(StoreError::Unavailable { retryable: false })
        );
    }

    #[test]
    fn snapshot_de_personagem_escopa_e_versao_de_conteudo() {
        let snapshot = character_para_snapshot(linha_personagem()).expect("linha válida");
        assert_eq!(snapshot.character_id, CharacterId::novo(33));
        assert_eq!(snapshot.account_id, AccountId::novo(22));
        assert_eq!(snapshot.deleted_at_ms, None);
        assert_eq!(snapshot.content_version, 7);
    }

    #[test]
    fn valores_negativos_ou_grandes_demais_sao_rejeitados() {
        assert_eq!(i64_de_u64(u64::MAX), None);
        assert_eq!(i64_de_u64(i64::MAX as u64), Some(i64::MAX));
        assert_eq!(
            sem_sinal(-1),
            Err(StoreError::Unavailable { retryable: false })
        );
    }
}
