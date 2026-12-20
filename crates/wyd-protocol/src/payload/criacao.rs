//! Respostas de criação e exclusão de personagem: `_MSG_CNFNewCharacter`
//! (`0x0110`), `_MSG_CNFDeleteCharacter` (`0x0112`) e as falhas header-only.
//!
//! `Basedef.h` define os dois sucessos com `STRUCT_SELCHAR` após o `_MSG`. Como
//! `STRUCT_SELCHAR` contém `long long Exp[4]` (alinhamento 8 no MSVC x86), o struct
//! recebe 4 B de padding depois do header de 12 B: o corpo tem 844 B (4 B + 840 B)
//! e o pacote tem 856 B. O porte Go do cliente 7662 (`selchar.go`) usa o mesmo
//! layout e header `ID = 30001`.

use crate::modelo::opcode::Opcode;
use crate::payload::selecao::SelChar;
use crate::quadro::validacao::{check_len, PayloadError, WirePayload};
use crate::wire::header::HEADER_SIZE;

const PADDING: usize = 4;
const CORPO_SELCHAR: usize = HEADER_SIZE + PADDING;

fn encode_selecao(sel: &SelChar, packet: &mut [u8]) -> Result<(), PayloadError> {
    check_len(HEADER_SIZE + PADDING + 840, packet.len())?;
    packet[HEADER_SIZE..CORPO_SELCHAR].fill(0);
    sel.write_into(&mut packet[CORPO_SELCHAR..]);
    Ok(())
}

fn decode_selecao(packet: &[u8]) -> Result<SelChar, PayloadError> {
    check_len(HEADER_SIZE + PADDING + 840, packet.len())?;
    Ok(SelChar::read_from(&packet[CORPO_SELCHAR..]))
}

/// `_MSG_CNFNewCharacter` (`0x0110`): lista de seleção atualizada após criar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CNFNewCharacter {
    /// Quatro vagas da tela de seleção.
    pub sel: SelChar,
}

impl WirePayload for CNFNewCharacter {
    const OPCODE: Opcode = Opcode::CNFNewCharacter;
    const WIRE_LEN: usize = 856;

    fn decode(packet: &[u8]) -> Result<Self, PayloadError> {
        Ok(Self {
            sel: decode_selecao(packet)?,
        })
    }

    fn encode_into(&self, packet: &mut [u8]) -> Result<(), PayloadError> {
        encode_selecao(&self.sel, packet)
    }
}

/// `_MSG_CNFDeleteCharacter` (`0x0112`): lista de seleção atualizada após excluir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CNFDeleteCharacter {
    /// Quatro vagas da tela de seleção.
    pub sel: SelChar,
}

impl WirePayload for CNFDeleteCharacter {
    const OPCODE: Opcode = Opcode::CNFDeleteCharacter;
    const WIRE_LEN: usize = 856;

    fn decode(packet: &[u8]) -> Result<Self, PayloadError> {
        Ok(Self {
            sel: decode_selecao(packet)?,
        })
    }

    fn encode_into(&self, packet: &mut [u8]) -> Result<(), PayloadError> {
        encode_selecao(&self.sel, packet)
    }
}

/// `_MSG_NewCharacterFail` (`0x011A`): header-only de 12 B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NewCharacterFail;

impl WirePayload for NewCharacterFail {
    const OPCODE: Opcode = Opcode::NewCharacterFail;
    const WIRE_LEN: usize = HEADER_SIZE;

    fn decode(packet: &[u8]) -> Result<Self, PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())?;
        Ok(Self)
    }

    fn encode_into(&self, packet: &mut [u8]) -> Result<(), PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())
    }
}

/// `_MSG_DeleteCharacterFail` (`0x011B`): header-only de 12 B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeleteCharacterFail;

impl WirePayload for DeleteCharacterFail {
    const OPCODE: Opcode = Opcode::DeleteCharacterFail;
    const WIRE_LEN: usize = HEADER_SIZE;

    fn decode(packet: &[u8]) -> Result<Self, PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())?;
        Ok(Self)
    }

    fn encode_into(&self, packet: &mut [u8]) -> Result<(), PayloadError> {
        check_len(Self::WIRE_LEN, packet.len())
    }
}

#[cfg(test)]
mod tests {
    use super::super::round_trip;
    use super::*;

    fn sel_com_personagem() -> SelChar {
        let mut sel = SelChar::default();
        sel.spx[1] = 2096;
        sel.spy[1] = 2096;
        sel.name[1][..9].copy_from_slice(b"AutoTeste");
        sel.score[1].level = 1;
        sel.score[1].max_hp = 80;
        sel.score[1].hp = 80;
        sel.equip[1][0].index = 1;
        sel.coin[1] = 0;
        sel
    }

    #[test]
    fn cnf_new_e_delete_tem_padding_e_selchar_no_offset_16() {
        let sel = sel_com_personagem();
        let novo = CNFNewCharacter { sel };
        let mut packet = vec![0xAAu8; CNFNewCharacter::WIRE_LEN];
        novo.encode_into(&mut packet).expect("encode");
        assert_eq!(CNFNewCharacter::WIRE_LEN, 856);
        assert_eq!(CNFNewCharacter::OPCODE.wire(), 0x0110);
        assert_eq!(&packet[HEADER_SIZE..CORPO_SELCHAR], &[0u8; 4]);
        assert_eq!(
            &packet[CORPO_SELCHAR + 16 + 16..CORPO_SELCHAR + 16 + 25],
            b"AutoTeste"
        );
        assert_eq!(CNFNewCharacter::decode(&packet).expect("decode"), novo);
        assert_eq!(round_trip(novo), novo);

        let removido = CNFDeleteCharacter { sel };
        let mut packet = vec![0u8; CNFDeleteCharacter::WIRE_LEN];
        removido.encode_into(&mut packet).expect("encode");
        assert_eq!(CNFDeleteCharacter::WIRE_LEN, 856);
        assert_eq!(CNFDeleteCharacter::OPCODE.wire(), 0x0112);
        assert_eq!(
            CNFDeleteCharacter::decode(&packet).expect("decode"),
            removido
        );
        assert_eq!(round_trip(removido), removido);
    }

    #[test]
    fn falhas_de_criacao_e_exclusao_sao_header_only() {
        assert_eq!(NewCharacterFail::WIRE_LEN, 12);
        assert_eq!(NewCharacterFail::OPCODE.wire(), 0x011a);
        assert_eq!(round_trip(NewCharacterFail), NewCharacterFail);
        assert_eq!(DeleteCharacterFail::WIRE_LEN, 12);
        assert_eq!(DeleteCharacterFail::OPCODE.wire(), 0x011b);
        assert_eq!(round_trip(DeleteCharacterFail), DeleteCharacterFail);
    }
}
