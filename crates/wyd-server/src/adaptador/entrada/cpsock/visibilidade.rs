//! Deltas de visibilidade do movimento entre sessões do mesmo CPSock.
//!
//! O registro guarda fila, posição e resumo do personagem em cena por sessão. No passo válido
//! e no teleporte, os demais clientes recebem o `Action` autoritativo (`GridMulticast`),
//! `RemoveMob` ao sair da vista e `CreateMob` ao entrar; o `PKInfo` acompanha o `CreateMob` na
//! revelação da seleção e na vista do próprio movente, na ordem da referência
//! (`movement.go`/`view.go`). `multicast::mover` classifica, reconcilia e enfileira; a resposta ao
//! movente é escrita fora do lock, os quadros próprios saem depois dela e o movente espera a
//! confirmação da própria fila (assim como `registrar`), com teto por quadro em thread por destino.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard};

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{Action, CreateMob};

use super::conexao::Escritor;
use super::resposta;
use super::selecao::{client_id, i16_coordenada};
use crate::dominio::cidade::posicao_de_entrada;
use crate::dominio::visibilidade::na_vista;

mod entrega;
mod fila;
mod multicast;

struct SessaoEmCena {
    fila: fila::FilaDeSaida,
    posicao: Ponto,
    personagem: PersonagemResumo,
    visiveis: HashSet<SessionId>,
}

/// Sessões em cena registradas no processo do canal.
pub(super) struct CentralDeCena {
    sessoes: Mutex<HashMap<SessionId, SessaoEmCena>>,
}

/// Remove a sessão do registro ao fim da conexão.
pub(super) struct GuardaDeCena<'a> {
    central: &'a CentralDeCena,
    sessao: SessionId,
}

impl Drop for GuardaDeCena<'_> {
    fn drop(&mut self) {
        let aviso = {
            let mut mapa = self.central.trancar();
            if mapa.remove(&self.sessao).is_none() {
                return;
            }
            let mut alvos = Vec::new();
            for item in mapa.values_mut() {
                if item.visiveis.remove(&self.sessao) {
                    alvos.push(item.fila.clone());
                }
            }
            (!alvos.is_empty()).then(|| entrega::anunciar_saida(self.sessao, alvos))
        };
        if let Some(aviso) = aviso {
            entrega::emitir(vec![aviso]);
        }
    }
}

fn mob_normal(
    personagem: &PersonagemResumo,
    sessao: SessionId,
    posicao: Ponto,
) -> Result<CreateMob, super::Erro> {
    let mut resumo = personagem.clone();
    resumo.pos_x = i16_coordenada(posicao.x);
    resumo.pos_y = i16_coordenada(posicao.y);
    resposta::create_mob(&resumo, client_id(sessao)).map(|mut mob| {
        mob.create_type = CreateMob::CREATE_NORMAL;
        mob
    })
}

impl CentralDeCena {
    pub(super) fn nova() -> Self {
        Self {
            sessoes: Mutex::new(HashMap::new()),
        }
    }

    fn trancar(&self) -> MutexGuard<'_, HashMap<SessionId, SessaoEmCena>> {
        self.sessoes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) fn guardar(&self, sessao: SessionId) -> GuardaDeCena<'_> {
        GuardaDeCena {
            central: self,
            sessao,
        }
    }

    pub(super) fn registrar(
        &self,
        sessao: SessionId,
        escritor: Escritor,
        personagem: PersonagemResumo,
    ) {
        let posicao = posicao_de_entrada(&personagem);
        let fila = fila::FilaDeSaida::nova(sessao, escritor);
        let mut mapa = self.trancar();
        let mut ids = Vec::new();
        let mut presentes = Vec::new();
        let mut alvos = Vec::new();
        let mut visiveis = HashSet::new();
        for (id, item) in mapa.iter() {
            if *id == sessao || !na_vista(posicao, item.posicao) {
                continue;
            }
            let resultado = mob_normal(&item.personagem, *id, item.posicao);
            if resultado.is_ok() {
                visiveis.insert(*id);
            }
            ids.push(*id);
            alvos.push(item.fila.clone());
            presentes.push(resultado);
        }
        let criar_mob = (!presentes.is_empty()).then(|| mob_normal(&personagem, sessao, posicao));
        if criar_mob
            .as_ref()
            .is_some_and(|resultado| resultado.is_ok())
        {
            for id in &ids {
                if let Some(item) = mapa.get_mut(id) {
                    item.visiveis.insert(sessao);
                }
            }
        }
        mapa.insert(
            sessao,
            SessaoEmCena {
                fila: fila.clone(),
                posicao,
                personagem,
                visiveis,
            },
        );
        let mut avisos = vec![entrega::anunciar_pk_info_proprio(sessao, &fila)];
        if !presentes.is_empty() {
            avisos.extend(entrega::revelar_presentes(sessao, &fila, presentes));
        }
        let confirmacao = fila.confirmar();
        if let Some(criar_mob) = criar_mob {
            avisos.extend(entrega::anunciar_entrada(sessao, alvos, criar_mob));
        }
        drop(mapa);
        entrega::emitir(avisos);
        let _ = confirmacao.recv();
    }

    /// Copia a posição atual da cena para o resumo; a posição da cena prevalece sobre o spawn da
    /// última cidade em um `CharacterLogin` repetido.
    pub(super) fn ajustar_posicao(&self, sessao: SessionId, personagem: &mut PersonagemResumo) {
        let posicao = self.trancar().get(&sessao).map(|item| item.posicao);
        if let Some(posicao) = posicao {
            personagem.pos_x = i16_coordenada(posicao.x);
            personagem.pos_y = i16_coordenada(posicao.y);
            personagem.last_city = None;
        }
    }

    /// Atualiza a posição e reconcilia a visão sob o bloqueio do mapa; a resposta ao movente fica
    /// fora dele. O destino vem do alvo do `Action` autoritativo.
    pub(super) fn mover<F>(
        &self,
        sessao: SessionId,
        action: &Action,
        tick: u32,
        escrever_resposta: F,
    ) -> Result<(), super::Erro>
    where
        F: FnOnce() -> Result<(), super::Erro>,
    {
        multicast::mover(self, sessao, action, tick, escrever_resposta)
    }

    #[cfg(test)]
    pub(super) fn mover_sem_resposta(&self, sessao: SessionId, action: &Action, tick: u32) {
        let _ = multicast::mover(self, sessao, action, tick, || Ok(()));
    }

    /// Aguarda a fila de saída de uma sessão drenar os comandos já enfileirados.
    #[cfg(test)]
    pub(super) fn aguardar_fila(&self, sessao: SessionId) {
        let fila = self.trancar().get(&sessao).map(|item| item.fila.clone());
        if let Some(fila) = fila {
            let _ = fila.confirmar().recv();
        }
    }
}
