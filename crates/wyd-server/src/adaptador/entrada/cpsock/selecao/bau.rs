//! Despacho de `_MSG_TradingItem` (`0x0376`), `_MSG_Deposit` (`0x0388`) e `_MSG_Withdraw`
//! (`0x0387`) no CPSock (`G-08`).
//!
//! Decodifica o corpo, exige sessão/personagem em cena e delega a moeda ou a troca de
//! itens aos submódulos; erros de persistência comuns são logados e ficam sem resposta
//! (`CommitUncertain` encerra a conexão, sem reenviar a operação).

use wyd_protocol::payload::{Deposit, TradingItem, WirePayload, Withdraw};
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use wyd_core::porta::core_repository::StoreError;

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;

mod item;
mod moeda;

pub(crate) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    slot_em_cena: Option<i16>,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let (Some(aberta), Some(sessoes), Some(cena)) = (aberta, sessoes, cena) else {
        log("warn", "login", "result=bau_recusado motivo=sessao_ausente");
        return Ok(());
    };
    if slot_em_cena.is_none() {
        log(
            "warn",
            "login",
            &format!(
                "result=bau_recusado sessao={} motivo=sem_personagem",
                aberta.session_id.get()
            ),
        );
        return Ok(());
    }
    let sessao = aberta.session_id;
    match pedido.opcode {
        Some(Opcode::Deposit) => match Deposit::decode_checked(&pedido.pacote) {
            Ok(deposito) => moeda::tratar_deposito(
                escritor,
                pedido.key_word,
                sessao,
                aberta,
                cena,
                sessoes,
                &deposito,
            ),
            Err(erro) => {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=bau_moeda_recusada sessao={} motivo=corpo_invalido erro={erro}",
                        sessao.get()
                    ),
                );
                Ok(())
            }
        },
        Some(Opcode::Withdraw) => match Withdraw::decode_checked(&pedido.pacote) {
            Ok(saque) => moeda::tratar_saque(
                escritor,
                pedido.key_word,
                sessao,
                aberta,
                cena,
                sessoes,
                &saque,
            ),
            Err(erro) => {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=bau_moeda_recusada sessao={} motivo=corpo_invalido erro={erro}",
                        sessao.get()
                    ),
                );
                Ok(())
            }
        },
        Some(Opcode::TradingItem) => match TradingItem::decode_checked(&pedido.pacote) {
            Ok(movimento) => item::tratar(
                escritor,
                pedido.key_word,
                sessao,
                aberta,
                cena,
                sessoes,
                &movimento,
            ),
            Err(erro) => {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=bau_item_recusado sessao={} motivo=corpo_invalido erro={erro}",
                        sessao.get()
                    ),
                );
                Ok(())
            }
        },
        _ => Ok(()),
    }
}

pub(super) fn erro_de_persistencia(
    sessao: u64,
    operacao: &str,
    erro: ErroSessaoPersistida,
) -> Result<(), Erro> {
    log(
        "warn",
        "login",
        &format!("result=bau_{operacao}_recusada sessao={sessao} motivo=persistencia erro={erro}"),
    );
    if matches!(
        erro,
        ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
    ) {
        return Err(Erro::Persistencia(format!("baú incerto: {erro}")));
    }
    Ok(())
}
