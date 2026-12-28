//! Resposta `_MSG_Motion` (`0x036a`) para efeitos de entidade.
//!
//! O level-up do legado envia `Motion=14`, `Parm=3` ao dono depois do
//! `UpdateScore` e antes do `UpdateEtc`; o layout de 20 B vem da referência
//! OpenWYD (`EncodeMotion`) e o cliente 7662 segue `H` até a captura.

use wyd_protocol::payload::Motion;

use super::conexao::Escritor;
use super::resposta::responder_payload_com_tick;
use super::Erro;

/// `Motion` do efeito de level-up na referência OpenWYD.
pub(super) const MOTION_LEVEL_UP: u16 = 14;
/// `Parm` do efeito de level-up (efeito visual/sonoro no cliente).
pub(super) const PARM_LEVEL_UP: u16 = 3;

/// `_MSG_Motion` de 20 B do level-up com `HEADER.ID = client_id`.
pub(super) fn responder_motion_level_up(
    escritor: &Escritor,
    key_word: u8,
    client_id: u16,
) -> Result<(), Erro> {
    let motion = Motion {
        motion: MOTION_LEVEL_UP,
        parm: PARM_LEVEL_UP,
        not_used: 0,
    };
    responder_payload_com_tick(escritor, key_word, client_id, 0, &motion)
}
