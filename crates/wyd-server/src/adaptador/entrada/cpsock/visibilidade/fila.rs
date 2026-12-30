//! Fila ordenada de entrega de visibilidade por sessão.
//!
//! O lock global de `CentralDeCena` cobre só o estado e o enfileiramento dos quadros de cada
//! destino; uma thread própria de cada sessão drena a fila e faz a escrita no socket e o log
//! fora do lock. A ordem FIFO preserva por destino `CreateMob` antes de `PKInfo`/`Action` e
//! `Action` antes de `RemoveMob`, e um destino lento prende apenas a própria fila. O `Portao` segura os quadros do
//! próprio movente até a resposta sair; `Confirmar` só responde depois de processar todos os
//! comandos anteriores. Cada escrita tem o teto `PRAZO_DESPACHO`: estourado o prazo, o socket é
//! desligado, a sessão sai do mapa no release da conexão e a fila drena em erro até o canal fechar.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::{Action, CreateMob, PKInfo, RemoveMob, SendItem, SetHpMp, UpdateScore};

use super::super::conexao::Escritor;
use super::super::despacho::PRAZO_DESPACHO;
use super::super::resposta::{self, ID_CENA};
use super::super::servidor::log;

pub(super) enum Quadro {
    Criar(CreateMob),
    PkInfo(u16),
    Remover {
        id: u16,
        tipo: i32,
    },
    Acao {
        id: u16,
        tick: u32,
        action: Action,
    },
    SendItem {
        id: u16,
        inv_type: u16,
        slot: u16,
        item: [u8; 8],
    },
    UpdateScore {
        id: u16,
        score: UpdateScore,
    },
    HpMp {
        id: u16,
        payload: SetHpMp,
    },
}

pub(super) struct Portao {
    aberto: Mutex<bool>,
    espera: Condvar,
}

impl Portao {
    pub(super) fn novo() -> Arc<Self> {
        Arc::new(Self {
            aberto: Mutex::new(false),
            espera: Condvar::new(),
        })
    }

    fn abrir(&self) {
        let mut aberto = self
            .aberto
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *aberto = true;
        self.espera.notify_all();
    }

    fn esperar(&self) {
        let mut aberto = self
            .aberto
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while !*aberto {
            aberto = self
                .espera
                .wait(aberto)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

pub(super) struct Abertura(pub(super) Arc<Portao>);

impl Drop for Abertura {
    fn drop(&mut self) {
        self.0.abrir();
    }
}

enum Comando {
    Quadros(Vec<Quadro>),
    Portao(Arc<Portao>),
    Confirmar(Sender<()>),
}

#[derive(Clone)]
pub(super) struct FilaDeSaida {
    tx: Sender<Comando>,
}

impl FilaDeSaida {
    pub(super) fn nova(sessao: SessionId, escritor: Escritor) -> Self {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || trabalhar(sessao, escritor, rx));
        Self { tx }
    }

    pub(super) fn enviar(&self, quadros: Vec<Quadro>) {
        if !quadros.is_empty() {
            let _ = self.tx.send(Comando::Quadros(quadros));
        }
    }

    pub(super) fn portao(&self, portao: Arc<Portao>) {
        let _ = self.tx.send(Comando::Portao(portao));
    }

    pub(super) fn confirmar(&self) -> Receiver<()> {
        let (tx, rx) = mpsc::channel();
        let _ = self.tx.send(Comando::Confirmar(tx));
        rx
    }
}

fn trabalhar(sessao: SessionId, escritor: Escritor, comandos: Receiver<Comando>) {
    for comando in comandos {
        match comando {
            Comando::Portao(portao) => portao.esperar(),
            Comando::Confirmar(aviso) => {
                let _ = aviso.send(());
            }
            Comando::Quadros(quadros) => escrever_lote(sessao, &escritor, quadros),
        }
    }
}

fn escrever_lote(sessao: SessionId, escritor: &Escritor, quadros: Vec<Quadro>) {
    let mut falhas_entrega = 0usize;
    let mut ultimo = None;
    for quadro in quadros {
        if let Err(erro) = escrever(escritor, quadro) {
            falhas_entrega += 1;
            ultimo = Some(erro);
        }
    }
    if let Some(erro) = ultimo {
        log(
            "warn",
            "login",
            &format!(
                "result=visibilidade_entrega_falhou sessao={} falhas_entrega={falhas_entrega} erro={erro}",
                sessao.get()
            ),
        );
    }
}

fn escrever(escritor: &Escritor, quadro: Quadro) -> Result<(), super::super::Erro> {
    let key_word = escritor.key_word();
    let limite = Some(PRAZO_DESPACHO);
    match quadro {
        Quadro::Criar(mob) => {
            resposta::escrever_payload_com_tick(escritor, key_word, ID_CENA, 0, &mob, limite)
        }
        Quadro::PkInfo(id) => resposta::escrever_payload_com_tick(
            escritor,
            key_word,
            id,
            0,
            &PKInfo {
                parm: PKInfo::NORMAL,
            },
            limite,
        ),
        Quadro::Remover { id, tipo } => resposta::escrever_payload_com_tick(
            escritor,
            key_word,
            id,
            0,
            &RemoveMob { remove_type: tipo },
            limite,
        ),
        Quadro::Acao { id, tick, action } => {
            resposta::escrever_payload_com_tick(escritor, key_word, id, tick, &action, limite)
        }
        Quadro::SendItem {
            id,
            inv_type,
            slot,
            item,
        } => resposta::escrever_payload_com_tick(
            escritor,
            key_word,
            id,
            0,
            &SendItem {
                inv_type,
                slot,
                item,
            },
            limite,
        ),
        Quadro::UpdateScore { id, score } => {
            resposta::escrever_payload_com_tick(escritor, key_word, id, 0, &score, limite)
        }
        Quadro::HpMp { id, payload } => {
            resposta::escrever_payload_com_tick(escritor, key_word, id, 0, &payload, limite)
        }
    }
}
