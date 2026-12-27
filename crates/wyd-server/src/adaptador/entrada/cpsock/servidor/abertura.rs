//! Abertura do listener CPSock: sonda UDP, log de `listening` e entrega do estado da cena.

use std::net::TcpListener;
use std::sync::Arc;

use wyd_protocol::PROTOCOL_VERSION;

use super::super::listener::{atender_listener, ConteudoCpsock};
use super::super::rede::RedeCpsock;
use super::super::servidor::log;
use super::super::Erro;
use crate::aplicacao::sessao_persistida::SessoesDoCanal;
use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::npc::NpcPronto;
use crate::porta::contas::FonteContas;
use crate::porta::controle::FilaControle;

/// Serve um listener com estado de rede e métricas compartilhadas pelo processo.
///
/// A sonda UDP só sobe depois de o TCP ser convertido para o runtime: falha de
/// conversão ou de bind não deixa thread órfã nem loga `listening`.
pub(crate) fn servir_listener_com_rede(
    listener: TcpListener,
    contas: Arc<dyn FonteContas>,
    sessoes: Option<Arc<SessoesDoCanal>>,
    controle: Option<Arc<dyn FilaControle>>,
    rede: RedeCpsock,
    npcs: Arc<Vec<NpcPronto>>,
    catalogo: Arc<CatalogoDeLoja>,
) -> Result<(), Erro> {
    let contas_log = Arc::clone(&contas);
    atender_listener(
        listener,
        contas,
        sessoes,
        controle,
        rede,
        ConteudoCpsock { npcs, catalogo },
        move |endereco| {
            let sonda = std::net::UdpSocket::bind(endereco).map_err(Erro::Io)?;
            std::thread::spawn(move || crate::status::servir_sonda_udp(sonda));
            log_listening(&endereco.to_string(), contas_log.as_ref());
            Ok(())
        },
    )
}

fn log_listening(bind: &str, contas: &dyn FonteContas) {
    log(
        "info",
        "login",
        &format!(
            "result=listening bind={bind} contas={} versao={PROTOCOL_VERSION}",
            contas.total()
        ),
    );
}
