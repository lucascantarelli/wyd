//! Consumo dos comandos administrativos pelo processo CPSock.
//!
//! O `wyd-admin` entrega `kick`/`broadcast` ao HTTP de controle; o CPSock mantém um registro
//! das sessões com escritor serializado, consome a fila enquanto o listener está no ar e aplica
//! o comando: `kick` encerra o socket alvo, `broadcast` escreve `_MSG_MessagePanel` (CP1252,
//! 128 B com truncamento) em cada sessão registrada. Log não inclui o texto da mensagem.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use wyd_core::modelo::id::SessionId;

use crate::aplicacao::consumir_controle::{ConsumirControle, ESPERA_CONTROLE};
use crate::dominio::controle::EscopoBroadcast;
use crate::porta::controle::{FilaControle, SessoesDeControle};

use super::conexao::Escritor;
use super::despacho::{limite_por_destino, PRAZO_DESPACHO};
use super::resposta;
use super::servidor::log;
use crate::aplicacao::sessao_persistida::SessaoAberta;

/// Registro de sessões abertas e aplicação dos comandos de controle do processo.
#[derive(Default)]
pub(super) struct CentralDeControle {
    sessoes: Arc<Mutex<BTreeMap<u64, Arc<Registro>>>>,
}

struct Registro {
    escritor: Escritor,
    expulsa: AtomicBool,
}

/// Vínculo de uma conexão com o controle; remove o registro ao sair.
pub(super) struct SessaoControlada {
    central: Arc<Mutex<BTreeMap<u64, Arc<Registro>>>>,
    registro: Arc<Registro>,
    session_id: u64,
}

impl SessaoControlada {
    /// `true` quando um `kick` marcou esta sessão; o release usa motivo `Admin`.
    pub(super) fn foi_expulsa(&self) -> bool {
        self.registro.expulsa.load(Ordering::SeqCst)
    }
}

impl Drop for SessaoControlada {
    fn drop(&mut self) {
        if let Ok(mut mapa) = self.central.lock() {
            if mapa
                .get(&self.session_id)
                .is_some_and(|registro| Arc::ptr_eq(registro, &self.registro))
            {
                mapa.remove(&self.session_id);
            }
        }
    }
}

impl CentralDeControle {
    /// Cria um registro vazio de sessões controláveis.
    pub(super) fn nova() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Registra a sessão e devolve o guarda que a remove no fim da conexão.
    pub(super) fn registrar(&self, sessao: SessionId, escritor: Escritor) -> SessaoControlada {
        let registro = Arc::new(Registro {
            escritor,
            expulsa: AtomicBool::new(false),
        });
        if let Ok(mut mapa) = self.sessoes.lock() {
            mapa.insert(sessao.get(), Arc::clone(&registro));
        }
        SessaoControlada {
            central: Arc::clone(&self.sessoes),
            registro,
            session_id: sessao.get(),
        }
    }
}

/// Registra a conexão no controle somente quando há sessão persistida e central ativa.
pub(super) fn registrar(
    central: Option<&CentralDeControle>,
    sessoes_presentes: bool,
    aberta: Option<&SessaoAberta>,
    escritor: Escritor,
) -> Option<SessaoControlada> {
    match (central, sessoes_presentes, aberta) {
        (Some(central), true, Some(aberta)) => Some(central.registrar(aberta.session_id, escritor)),
        _ => None,
    }
}

impl SessoesDeControle for CentralDeControle {
    fn expulsar(&self, session_id: u64) -> bool {
        let registro = self
            .sessoes
            .lock()
            .ok()
            .and_then(|mapa| mapa.get(&session_id).cloned());
        let Some(registro) = registro else {
            log(
                "info",
                "control",
                &format!("result=kick_ignorado sessao={session_id} motivo=ausente"),
            );
            return false;
        };
        registro.expulsa.store(true, Ordering::SeqCst);
        if let Err(erro) = registro.escritor.encerrar() {
            log(
                "warn",
                "control",
                &format!("result=kick_erro sessao={session_id} motivo={erro}"),
            );
        }
        log(
            "info",
            "control",
            &format!("result=kick_aplicado sessao={session_id}"),
        );
        true
    }

    fn transmitir(&self, _escopo: EscopoBroadcast, mensagem: &str) -> usize {
        let alvos: Vec<Escritor> = self
            .sessoes
            .lock()
            .map(|mapa| {
                mapa.values()
                    .map(|registro| registro.escritor.clone())
                    .collect()
            })
            .unwrap_or_default();
        let mut entregues = 0;
        let inicio = Instant::now();
        let por_destino = limite_por_destino(alvos.len());
        for escritor in alvos {
            let restante = PRAZO_DESPACHO.saturating_sub(inicio.elapsed());
            if restante.is_zero() {
                log("warn", "control", "result=broadcast_falhou");
                continue;
            }
            let limite = por_destino.min(restante);
            match resposta::responder_mensagem_painel_com_limite(
                &escritor,
                escritor.key_word(),
                mensagem,
                limite,
            ) {
                Ok(()) => entregues += 1,
                Err(_) => log("warn", "control", "result=broadcast_falhou"),
            }
        }
        log(
            "info",
            "control",
            &format!("result=broadcast entregues={entregues}"),
        );
        entregues
    }
}

/// Inicia a thread que consome a fila de controle enquanto o listener CPSock está no ar.
pub(super) fn iniciar_consumo(
    fila: Arc<dyn FilaControle>,
    central: Arc<CentralDeControle>,
    grupo: i16,
    canal: i16,
) {
    std::thread::spawn(move || loop {
        let caso = ConsumirControle::nova(fila.as_ref(), central.as_ref(), grupo, canal);
        let resumo = caso.aguardar(ESPERA_CONTROLE);
        if resumo.comandos > 0 {
            log(
                "info",
                "control",
                &format!(
                    "result=controle_aplicado comandos={} expulsas={} entregues={}",
                    resumo.comandos, resumo.expulsas, resumo.entregues
                ),
            );
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sessao_controlada_remove_registro_ao_sair() {
        let central = CentralDeControle::nova();
        let (cliente, servidor) = super::super::testes::par_tcp();
        let runtime = wyd_net::adaptador::tokio::RuntimeTokio::novo().expect("runtime");
        let rede = super::super::rede::RedeCpsock::medido(Arc::new(
            wyd_net::observability::Metricas::novas(),
        ))
        .expect("rede");
        let conexao_rede = rede.conexao_de_std(servidor, &runtime).expect("conexão");
        let escritor = super::super::conexao::Conexao::nova(conexao_rede, 0).escritor();
        let guarda = central.registrar(SessionId::novo(11), escritor);
        assert_eq!(central.sessoes.lock().expect("mapa").len(), 1);
        drop(guarda);
        assert!(central.sessoes.lock().expect("mapa").is_empty());
        drop(cliente);
    }
}
