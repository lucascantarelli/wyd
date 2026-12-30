//! Logout explícito C2S: responde `_MSG_CNFCharacterLogout` `0x0116` header-only
//! e pede o fim da conexão para salvar e liberar a sessão.
//!
//! O cliente 7662 real envia `0x03ae` (16 B, corpo zerado) ao confirmar
//! `ESC -> Personagem`; o catálogo Basedef também declara `0x0215`
//! (`_MSG_CharacterLogout`). Os dois caminhos usam o mesmo tratamento.

use wyd_protocol::wire::opcode::Opcode;

use super::conexao::Escritor;
use super::leitura::Pedido;
use super::resposta;
use super::servidor::log;
use super::Erro;
use crate::aplicacao::sessao_persistida::SessaoAberta;

/// Opcode C2S observado no cliente 7662 ao escolher `ESC -> Personagem`.
pub(super) const OPCODE_ESCAPE_PERSONAGEM: u16 = 0x03ae;

/// Reconhece `_MSG_CharacterLogout` (`0x0215`) ou o `0x03ae` do ESC do 7662.
pub(super) fn eh_pedido_logout(pedido: &Pedido) -> bool {
    if pedido.opcode == Some(Opcode::CharacterLogout) {
        return true;
    }
    if pedido.opcode.is_some() || pedido.pacote.len() < 6 {
        return false;
    }
    u16::from_le_bytes([pedido.pacote[4], pedido.pacote[5]]) == OPCODE_ESCAPE_PERSONAGEM
}

pub(super) fn tratar(
    escritor: &Escritor,
    aberta: Option<&SessaoAberta>,
    pedido: &Pedido,
    slot_em_cena: Option<i16>,
    encerrar: &mut bool,
) -> Result<(), Erro> {
    resposta::responder_logout(escritor, pedido.key_word)?;
    log(
        "info",
        "login",
        &format!(
            "result=logout_explicito sessao={} em_cena={}",
            aberta.map_or(0, |aberta| aberta.session_id.get()),
            slot_em_cena.is_some()
        ),
    );
    *encerrar = true;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pedido(tipo: u16, tamanho: usize) -> Pedido {
        let mut pacote = vec![0u8; tamanho];
        pacote[0..2].copy_from_slice(&(u16::try_from(tamanho).expect("tamanho")).to_le_bytes());
        pacote[4..6].copy_from_slice(&tipo.to_le_bytes());
        Pedido {
            key_word: 0,
            opcode: Opcode::from_wire(tipo),
            pacote,
            client_tick: 0,
        }
    }

    #[test]
    fn reconhece_logout_do_catalogo_e_do_escape_7662() {
        assert!(eh_pedido_logout(&pedido(0x0215, 12)));
        assert!(eh_pedido_logout(&pedido(OPCODE_ESCAPE_PERSONAGEM, 16)));
        assert!(!eh_pedido_logout(&pedido(0x0291, 16)));
    }
}
