//! Payloads da troca de canal em jogo (`/srv`): `_MSG_MessageWhisper` e
//! `_MSG_DBCNFServerChange`.
//!
//! O servidor recebe um sussurro endereçado a `srv` (cliente 7662 envia 160 B;
//! os testes legados usam o prefixo de 28 B) e responde com o token opaco de 52
//! B que o cliente reenvia no campo `zero` do próximo `_MSG_AccountLogin`.

use crate::quadro::validacao::{nul_trimmed, wire_payload, PayloadError, WirePayload};

wire_payload!(
    MessageWhisper,
    MessageWhisper,
    160,
    [
        (12, mob_name, [u8; 16]),
        (28, text, [u8; 128]),
        (156, color, [u8; 4]),
    ]
);

impl MessageWhisper {
    /// Menor prefixo aceito do frame do cliente: `HEADER` + `mob_name` + início
    /// do texto.
    pub const TAMANHO_MINIMO: usize = 28;

    /// Decodifica o frame do cliente aceitando o layout curto de 29 B dos
    /// testes legados e o frame completo de 160 B do cliente 7662.
    ///
    /// # Errors
    ///
    /// [`PayloadError::BadLength`] quando o frame tem menos de 28 B ou mais de
    /// 160 B.
    pub fn decode_client(pacote: &[u8]) -> Result<Self, PayloadError> {
        if pacote.len() < Self::TAMANHO_MINIMO || pacote.len() > Self::WIRE_LEN {
            return Err(PayloadError::BadLength {
                expected: Self::WIRE_LEN,
                got: pacote.len(),
            });
        }
        if pacote.len() == Self::WIRE_LEN {
            return Self::decode(pacote);
        }
        let mut completo = [0u8; Self::WIRE_LEN];
        completo[..pacote.len()].copy_from_slice(pacote);
        Self::decode(&completo)
    }

    /// Nome do destinatário sem o padding `NUL`.
    #[must_use]
    pub fn mob_name_bytes(&self) -> &[u8] {
        nul_trimmed(&self.mob_name)
    }

    /// Texto do sussurro sem o padding `NUL`.
    #[must_use]
    pub fn text_bytes(&self) -> &[u8] {
        nul_trimmed(&self.text)
    }
}

wire_payload!(
    DBCNFServerChange,
    DBCNFServerChange,
    80,
    [(12, account_name, [u8; 16]), (28, enc, [u8; 52])]
);

impl DBCNFServerChange {
    /// Nome da conta sem o padding `NUL`.
    #[must_use]
    pub fn account_name_bytes(&self) -> &[u8] {
        nul_trimmed(&self.account_name)
    }

    /// Token opaco sem o padding `NUL`.
    #[must_use]
    pub fn enc_bytes(&self) -> &[u8] {
        nul_trimmed(&self.enc)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::wire::opcode::Opcode;

    #[test]
    fn whisper_aceita_prefixo_legado_e_frame_completo() {
        let mut curto = vec![0u8; 29];
        curto[..12].fill(0xAA);
        curto[12..16].copy_from_slice(b"srv\0");
        curto[28] = b'2';
        let lido = MessageWhisper::decode_client(&curto).expect("frame legado");
        assert_eq!(lido.mob_name_bytes(), b"srv");
        assert_eq!(lido.text_bytes(), b"2");
        assert_eq!(lido.color, [0u8; 4]);

        let mut completo = MessageWhisper {
            mob_name: [0u8; 16],
            text: [0u8; 128],
            color: [7u8; 4],
        };
        completo.mob_name[..4].copy_from_slice(b"/srv");
        completo.text[..3].copy_from_slice(b" 2\0");
        let mut bytes = vec![0u8; MessageWhisper::WIRE_LEN];
        completo.encode_into(&mut bytes).expect("encoda");
        assert_eq!(MessageWhisper::OPCODE, Opcode::MessageWhisper);
        assert_eq!(&bytes[12..16], b"/srv");
        assert_eq!(&bytes[28..30], b" 2");
        assert_eq!(&bytes[156..160], &[7u8; 4]);
        let relido = MessageWhisper::decode_client(&bytes).expect("frame 7662");
        assert_eq!(relido.mob_name_bytes(), b"/srv");
        assert_eq!(relido.text_bytes(), b" 2");
        assert_eq!(relido.color, [7u8; 4]);
    }

    #[test]
    fn whisper_recusa_tamanhos_fora_da_faixa() {
        assert!(matches!(
            MessageWhisper::decode_client(&[0u8; 27]),
            Err(PayloadError::BadLength { .. })
        ));
        assert!(matches!(
            MessageWhisper::decode_client(&[0u8; 161]),
            Err(PayloadError::BadLength { .. })
        ));
    }

    #[test]
    fn server_change_tem_conta_e_token_nos_offsets_do_legado() {
        assert_eq!(DBCNFServerChange::WIRE_LEN, 80);
        assert_eq!(DBCNFServerChange::OPCODE, Opcode::DBCNFServerChange);
        let mut payload = DBCNFServerChange {
            account_name: [0u8; 16],
            enc: [0u8; 52],
        };
        payload.account_name[..7].copy_from_slice(b"teste01");
        payload.enc[..5].copy_from_slice(b"*2 2 ");
        let mut bytes = vec![0u8; DBCNFServerChange::WIRE_LEN];
        payload.encode_into(&mut bytes).expect("encoda");
        assert_eq!(&bytes[12..19], b"teste01");
        assert_eq!(&bytes[28..33], b"*2 2 ");
        let relido = DBCNFServerChange::decode(&bytes).expect("decodifica");
        assert_eq!(relido.account_name_bytes(), b"teste01");
        assert_eq!(relido.enc_bytes(), b"*2 2 ");
    }
}
