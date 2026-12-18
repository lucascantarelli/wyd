//! Cliente CPSock de login e movimento (`B4`/`B5`).
//!
//! Fala o handshake medido do cliente 7662: `INITCODE` + `HEADER` + corpo
//! ofuscado, com `_MSG_AccountLogin` e checksum estrito na resposta. Aceite é
//! `_MSG_CNFAccountLogin` de 2008 B; recusa é `_MSG_AlreadyPlaying` header-only.
//! O passo de jogo envia `_MSG_CharacterLogin` e `_MSG_Action` na mesma conexão.
//! Nenhuma credencial ou payload entra em log ou em mensagem de erro.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use wyd_protocol::codec::checksum::{self, ChecksumPolicy};
use wyd_protocol::codec::ofuscacao::{decode_in_place, encode_in_place};
use wyd_protocol::payload::autenticacao::AccountLogin;
use wyd_protocol::payload::{
    Action, CNFAccountLogin, CNFCharacterLogin, CharacterLogin, CharacterLoginFail, CreateMob,
    WirePayload,
};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::{Header, HEADER_SIZE, MAX_MESSAGE_SIZE, MIN_MESSAGE_SIZE};
use wyd_protocol::wire::opcode::Opcode;
use wyd_protocol::PROTOCOL_VERSION;

use crate::modelo::cenario::CenarioMovimento;
use crate::porta::ambiente::Alvo;
use crate::porta::cliente_cpsock::{PortaDeClienteCpsock, ResultadoLogin, ResultadoMovimento};

const MAX_CONTA: usize = 16;
const MAX_SENHA: usize = 12;

/// Cliente CPSock associado a um alvo já validado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClienteCpsock {
    alvo: Alvo,
}

impl ClienteCpsock {
    /// Cria o cliente para o alvo informado.
    #[must_use]
    pub fn novo(alvo: Alvo) -> Self {
        Self { alvo }
    }
}

impl ClienteCpsock {
    fn autenticar(
        &self,
        conta: &str,
        senha: &str,
        timeout: Duration,
    ) -> Result<Option<TcpStream>, String> {
        let nome = campo_fixo::<MAX_CONTA>(conta, "conta")?;
        let segredo = campo_fixo::<MAX_SENHA>(senha, "senha")?;
        let frame = montar_login(&nome, &segredo)?;
        let mut stream = TcpStream::connect_timeout(&self.alvo.endereco, timeout)
            .map_err(|e| format!("conexão CPSock: {e}"))?;
        stream
            .set_read_timeout(Some(timeout))
            .map_err(|e| format!("timeout de leitura: {e}"))?;
        stream
            .set_write_timeout(Some(timeout))
            .map_err(|e| format!("timeout de escrita: {e}"))?;
        stream.set_nodelay(true).ok();
        stream
            .write_all(&INITCODE.to_le_bytes())
            .map_err(|e| format!("INITCODE: {e}"))?;
        stream
            .write_all(&frame)
            .map_err(|e| format!("escrita do login: {e}"))?;
        let pacote = ler_resposta(&mut stream)?;
        match classificar(&pacote)? {
            ResultadoLogin::Aceito => Ok(Some(stream)),
            ResultadoLogin::Recusado => Ok(None),
        }
    }
}

impl PortaDeClienteCpsock for ClienteCpsock {
    fn login(&self, conta: &str, senha: &str, timeout: Duration) -> Result<ResultadoLogin, String> {
        match self.autenticar(conta, senha, timeout)? {
            Some(_stream) => Ok(ResultadoLogin::Aceito),
            None => Ok(ResultadoLogin::Recusado),
        }
    }

    fn mover(
        &self,
        conta: &str,
        senha: &str,
        cenario: CenarioMovimento,
        timeout: Duration,
    ) -> Result<ResultadoMovimento, String> {
        let mut stream = self
            .autenticar(conta, senha, timeout)?
            .ok_or_else(|| String::from("login recusado no cenário de movimento"))?;
        stream
            .write_all(&montar_character_login(cenario.slot)?)
            .map_err(|e| format!("escrita da seleção: {e}"))?;
        let selecao = ler_resposta(&mut stream)?;
        let cabecalho_selecao =
            Header::decode(&selecao).map_err(|e| format!("cabeçalho da seleção: {e}"))?;
        match Opcode::from_wire(cabecalho_selecao.message_type) {
            Some(Opcode::CharacterLoginFail) => {
                CharacterLoginFail::decode_checked(&selecao)
                    .map_err(|e| format!("corpo da recusa: {e}"))?;
                return Ok(ResultadoMovimento::SelecaoRecusada);
            }
            Some(Opcode::CNFCharacterLogin) => {
                CNFCharacterLogin::decode_checked(&selecao)
                    .map_err(|e| format!("corpo da seleção: {e}"))?;
            }
            _ => {
                return Err(format!(
                    "opcode inesperado na seleção: {:#06x}",
                    cabecalho_selecao.message_type
                ));
            }
        }
        let entrada = ler_resposta(&mut stream)?;
        CreateMob::decode_checked(&entrada)
            .map_err(|e| format!("corpo da entrada em cena: {e}"))?;
        stream
            .write_all(&montar_action(
                cenario.tick,
                cenario.destino_x,
                cenario.destino_y,
            )?)
            .map_err(|e| format!("escrita do passo: {e}"))?;
        let pacote = ler_resposta(&mut stream)?;
        let cabecalho = Header::decode(&pacote).map_err(|e| format!("cabeçalho do passo: {e}"))?;
        if Opcode::from_wire(cabecalho.message_type) != Some(Opcode::Action) {
            return Err(format!(
                "opcode inesperado no passo: {:#06x}",
                cabecalho.message_type
            ));
        }
        if cabecalho.client_tick != cenario.tick {
            return Err(format!(
                "ClientTick divergente: esperado {}, obtido {}",
                cenario.tick, cabecalho.client_tick
            ));
        }
        let action = Action::decode_checked(&pacote).map_err(|e| format!("corpo do passo: {e}"))?;
        Ok(ResultadoMovimento::Concluido {
            tick: cabecalho.client_tick,
            pos_x: action.pos_x,
            pos_y: action.pos_y,
        })
    }
}

fn campo_fixo<const N: usize>(valor: &str, rotulo: &str) -> Result<[u8; N], String> {
    let bytes = valor.as_bytes();
    if bytes.len() > N {
        return Err(format!("{rotulo} maior que {N} bytes"));
    }
    let mut campo = [0u8; N];
    campo[..bytes.len()].copy_from_slice(bytes);
    Ok(campo)
}

fn finalizar_quadro(frame: &mut [u8], message_type: u16, client_tick: u32) -> Result<(), String> {
    let size = u16::try_from(frame.len())
        .map_err(|_| "quadro grande demais para o cabeçalho".to_string())?;
    Header {
        size,
        key_word: 0,
        checksum: 0,
        message_type,
        id: 1,
        client_tick,
    }
    .encode(frame)
    .map_err(|e| format!("cabeçalho do quadro: {e}"))?;
    encode_in_place(frame, 0).map_err(|e| format!("ofuscação do quadro: {e}"))?;
    Ok(())
}

fn montar_character_login(slot: i16) -> Result<Vec<u8>, String> {
    let mut frame = vec![0u8; CharacterLogin::WIRE_LEN_CLIENTE];
    CharacterLogin {
        slot: i32::from(slot),
        force: 1,
    }
    .encode_into(&mut frame[..CharacterLogin::WIRE_LEN])
    .map_err(|e| format!("corpo da seleção: {e}"))?;
    finalizar_quadro(&mut frame, Opcode::CharacterLogin.wire(), 0)?;
    Ok(frame)
}

fn montar_action(tick: u32, destino_x: i16, destino_y: i16) -> Result<Vec<u8>, String> {
    let action = Action {
        pos_x: destino_x,
        pos_y: destino_y,
        effect: 0,
        speed: 4,
        route: [0u8; 24],
        target_x: destino_x,
        target_y: destino_y,
    };
    let mut frame = vec![0u8; Action::WIRE_LEN];
    action
        .encode_into(&mut frame)
        .map_err(|e| format!("corpo do passo: {e}"))?;
    finalizar_quadro(&mut frame, Opcode::Action.wire(), tick)?;
    Ok(frame)
}

fn montar_login(nome: &[u8; MAX_CONTA], senha: &[u8; MAX_SENHA]) -> Result<Vec<u8>, String> {
    let mut frame = vec![0u8; AccountLogin::WIRE_LEN];
    let login = AccountLogin {
        account_password: *senha,
        account_name: *nome,
        zero: [0u8; 52],
        client_version: i32::from(PROTOCOL_VERSION),
        db_need_save: 1,
        adapter_name: [0; 4],
    };
    login
        .encode_into(&mut frame)
        .map_err(|e| format!("corpo do login: {e}"))?;
    finalizar_quadro(&mut frame, AccountLogin::OPCODE.wire(), 0)?;
    Ok(frame)
}

fn ler_resposta(stream: &mut TcpStream) -> Result<Vec<u8>, String> {
    let mut head = [0u8; HEADER_SIZE];
    stream
        .read_exact(&mut head)
        .map_err(|e| format!("cabeçalho da resposta: {e}"))?;
    let tamanho = usize::from(u16::from_le_bytes([head[0], head[1]]));
    if !(MIN_MESSAGE_SIZE..=MAX_MESSAGE_SIZE).contains(&tamanho) {
        return Err(format!("Size {tamanho} fora da faixa"));
    }
    let mut pacote = vec![0u8; tamanho];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    if tamanho > HEADER_SIZE {
        stream
            .read_exact(&mut pacote[HEADER_SIZE..])
            .map_err(|e| format!("corpo da resposta: {e}"))?;
    }
    let calculado =
        decode_in_place(&mut pacote).map_err(|e| format!("desofuscação da resposta: {e}"))?;
    checksum::verify(calculado, pacote[3], ChecksumPolicy::Strict)
        .map_err(|e| format!("checksum da resposta: {e}"))?;
    Ok(pacote)
}

fn classificar(pacote: &[u8]) -> Result<ResultadoLogin, String> {
    let cabecalho = Header::decode(pacote).map_err(|e| format!("cabeçalho: {e}"))?;
    match Opcode::from_wire(cabecalho.message_type) {
        Some(Opcode::CNFAccountLogin) => {
            CNFAccountLogin::decode_checked(pacote)
                .map_err(|e| format!("corpo do CNFAccountLogin: {e}"))?;
            Ok(ResultadoLogin::Aceito)
        }
        Some(Opcode::AlreadyPlaying) => {
            if pacote.len() != HEADER_SIZE {
                return Err(format!(
                    "AlreadyPlaying com {} bytes; esperado {HEADER_SIZE}",
                    pacote.len()
                ));
            }
            Ok(ResultadoLogin::Recusado)
        }
        _ => Err(format!(
            "opcode inesperado no login: {:#06x}",
            cabecalho.message_type
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campos_acima_do_tamanho_sao_recusados_sem_socket() {
        assert!(campo_fixo::<4>("1234", "conta").is_ok());
        assert_eq!(
            campo_fixo::<4>("12345", "conta").unwrap_err(),
            "conta maior que 4 bytes"
        );
        assert!(campo_fixo::<MAX_SENHA>("123456789012", "senha").is_ok());
        assert!(campo_fixo::<MAX_SENHA>("1234567890123", "senha").is_err());
    }
}
