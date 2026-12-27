//! Despacho de `_MSG_Buy` (`0x0379`) e `_MSG_Sell` (`0x037A`) no CPSock (`G-08`).
//!
//! Decodifica o corpo, exige sessão/personagem em cena e delega a compra ou a
//! venda aos submódulos; erros de persistência comuns são logados e ficam sem
//! resposta (`CommitUncertain` encerra a conexão, sem reenviar a troca).

use wyd_protocol::payload::{Buy, Sell, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use crate::dominio::npc::{texto_de_aviso, Aviso};
use wyd_core::porta::core_repository::StoreError;

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::resposta;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;

mod compra;
mod venda;

pub(crate) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    slot_em_cena: Option<i16>,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let (Some(aberta), Some(sessoes), Some(cena)) = (aberta, sessoes, cena) else {
        log(
            "warn",
            "login",
            "result=loja_comercio_recusado motivo=sessao_ausente",
        );
        return Ok(());
    };
    if slot_em_cena.is_none() {
        log(
            "warn",
            "login",
            &format!(
                "result=loja_comercio_recusado sessao={} motivo=sem_personagem",
                aberta.session_id.get()
            ),
        );
        return Ok(());
    }
    let sessao = aberta.session_id;
    match pedido.opcode {
        Some(Opcode::Buy) => match Buy::decode_checked(&pedido.pacote) {
            Ok(compra) => compra::tratar(
                escritor,
                pedido.key_word,
                sessao,
                aberta,
                cena,
                sessoes,
                &compra,
            ),
            Err(erro) => {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=loja_compra_recusada sessao={} motivo=corpo_invalido erro={erro}",
                        sessao.get()
                    ),
                );
                Ok(())
            }
        },
        Some(Opcode::Sell) => match Sell::decode_checked(&pedido.pacote) {
            Ok(venda) => venda::tratar(
                escritor,
                pedido.key_word,
                sessao,
                aberta,
                cena,
                sessoes,
                &venda,
            ),
            Err(erro) => {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=loja_venda_recusada sessao={} motivo=corpo_invalido erro={erro}",
                        sessao.get()
                    ),
                );
                Ok(())
            }
        },
        _ => Ok(()),
    }
}

pub(super) fn responder_painel(
    escritor: &Escritor,
    key_word: u8,
    aviso: Aviso,
) -> Result<(), Erro> {
    let texto = match texto_de_aviso(aviso) {
        Ok(texto) => texto,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!("result=loja_painel_invalido erro={erro}"),
            );
            return Ok(());
        }
    };
    resposta::responder_mensagem_painel(escritor, key_word, texto)
}

pub(super) fn erro_de_persistencia(
    sessao: u64,
    operacao: &str,
    erro: ErroSessaoPersistida,
) -> Result<(), Erro> {
    log(
        "warn",
        "login",
        &format!("result=loja_{operacao}_recusada sessao={sessao} motivo=persistencia erro={erro}"),
    );
    if matches!(
        erro,
        ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
    ) {
        return Err(Erro::Persistencia(format!("comércio incerto: {erro}")));
    }
    Ok(())
}
