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
use std::sync::{Arc, Mutex, MutexGuard};

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{Action, CreateMob};

use super::conexao::Escritor;
use super::resposta;
use super::selecao::{client_id, i16_coordenada};
use crate::dominio::cidade::posicao_de_entrada;
use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::npc::NpcPronto;
use crate::dominio::visibilidade::na_vista;
use crate::infra::metricas_operacoes::MetricasDeOperacoes;

mod entrega;
mod fila;
mod multicast;
mod npcs;

struct SessaoEmCena {
    fila: fila::FilaDeSaida,
    posicao: Ponto,
    personagem: PersonagemResumo,
    visiveis: HashSet<SessionId>,
}

/// Sessões em cena registradas no processo do canal.
pub(super) struct CentralDeCena {
    sessoes: Mutex<HashMap<SessionId, SessaoEmCena>>,
    npcs: Arc<Vec<NpcPronto>>,
    catalogo: Arc<CatalogoDeLoja>,
    operacoes: Arc<MetricasDeOperacoes>,
}

/// Remove a sessão do registro ao fim da conexão.
pub(super) struct GuardaDeCena<'a> {
    central: &'a CentralDeCena,
    sessao: SessionId,
}

impl Drop for GuardaDeCena<'_> {
    fn drop(&mut self) {
        self.central.operacoes.esquecer_sessao(self.sessao.get());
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
    #[cfg(test)]
    pub(super) fn nova() -> Self {
        Self::com_npcs(Arc::new(Vec::new()))
    }

    #[cfg(test)]
    pub(super) fn com_npcs(npcs: Arc<Vec<NpcPronto>>) -> Self {
        Self::com_npcs_e_catalogo(npcs, Arc::new(CatalogoDeLoja::default()))
    }

    #[cfg(test)]
    pub(super) fn com_npcs_e_catalogo(
        npcs: Arc<Vec<NpcPronto>>,
        catalogo: Arc<CatalogoDeLoja>,
    ) -> Self {
        Self::com_npcs_e_catalogo_e_operacoes(
            npcs,
            catalogo,
            Arc::new(MetricasDeOperacoes::default()),
        )
    }

    pub(super) fn com_npcs_e_catalogo_e_operacoes(
        npcs: Arc<Vec<NpcPronto>>,
        catalogo: Arc<CatalogoDeLoja>,
        operacoes: Arc<MetricasDeOperacoes>,
    ) -> Self {
        Self {
            sessoes: Mutex::new(HashMap::new()),
            npcs,
            catalogo,
            operacoes,
        }
    }

    pub(super) fn operacoes(&self) -> Arc<MetricasDeOperacoes> {
        Arc::clone(&self.operacoes)
    }

    pub(super) fn catalogo(&self) -> Arc<CatalogoDeLoja> {
        Arc::clone(&self.catalogo)
    }

    /// Cópia do personagem em cena para validar uma troca antes de persistir.
    pub(super) fn personagem_da_sessao(&self, sessao: SessionId) -> Option<PersonagemResumo> {
        self.trancar()
            .get(&sessao)
            .map(|item| item.personagem.clone())
    }

    /// Aplica a troca já persistida ao personagem em cena (sob o lock do mapa).
    pub(super) fn com_personagem_mut<R>(
        &self,
        sessao: SessionId,
        mutacao: impl FnOnce(&mut PersonagemResumo) -> R,
    ) -> Option<R> {
        let mut mapa = self.trancar();
        mapa.get_mut(&sessao)
            .map(|item| mutacao(&mut item.personagem))
    }

    /// Substitui moeda e inventário do personagem em cena pelo estado relido do banco.
    pub(super) fn sincronizar_inventario(
        &self,
        sessao: SessionId,
        fresco: &PersonagemResumo,
    ) -> bool {
        let mut mapa = self.trancar();
        let Some(item) = mapa.get_mut(&sessao) else {
            return false;
        };
        item.personagem.coin = fresco.coin;
        item.personagem.equip = fresco.equip;
        item.personagem.carry = fresco.carry;
        true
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
        avisos.extend(npcs::revelar_na_entrada(sessao, &self.npcs, posicao, &fila));
        let confirmacao = fila.confirmar();
        if let Some(criar_mob) = criar_mob {
            avisos.extend(entrega::anunciar_entrada(sessao, alvos, criar_mob));
        }
        drop(mapa);
        entrega::emitir(avisos);
        let _ = confirmacao.recv();
    }

    /// NPC da cena pelo `mob_id`, se existir.
    pub(super) fn npc_por_mob_id(&self, mob_id: u16) -> Option<NpcPronto> {
        self.npcs.iter().find(|npc| npc.mob_id == mob_id).cloned()
    }

    /// Posição atual da sessão em cena (base do `GetInView` da loja).
    pub(super) fn posicao_da_sessao(&self, sessao: SessionId) -> Option<Ponto> {
        self.trancar().get(&sessao).map(|item| item.posicao)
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
