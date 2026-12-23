//! Handler de `_MSG_ChangeCity` (`0x0291`) no CPSock.
//!
//! O `ChangeCity` é aviso automático de cidade/posição do cliente: `MSG_STANDARDPARM`
//! de 16 B. O ramo decodifica o corpo, registra `result=change_city` e não responde;
//! não escreve em `Merchant` nem muda a cena (`wyd-server/lacunas.md` §40.5).

use wyd_protocol::payload::{ChangeCity, WirePayload};

use crate::aplicacao::sessao_persistida::SessaoAberta;

use super::leitura::Pedido;
use super::servidor::log;

pub(super) fn campos_log(sessao: Option<u64>, parm: i32) -> String {
    match sessao {
        Some(sessao) => format!("result=change_city sessao={sessao} parm={parm}"),
        None => format!("result=change_city parm={parm}"),
    }
}

fn campos_recusa(sessao: Option<u64>, erro: &dyn std::fmt::Display) -> String {
    match sessao {
        Some(sessao) => {
            format!("result=change_city_recusado sessao={sessao} motivo=corpo_invalido erro={erro}")
        }
        None => format!("result=change_city_recusado motivo=corpo_invalido erro={erro}"),
    }
}

pub(super) fn tratar(aberta: Option<&SessaoAberta>, pedido: &Pedido) {
    let sessao = aberta.map(|aberta| aberta.session_id.get());
    match ChangeCity::decode_checked(&pedido.pacote) {
        Ok(change) => log("info", "login", &campos_log(sessao, change.parm)),
        Err(erro) => log("warn", "login", &campos_recusa(sessao, &erro)),
    }
}
