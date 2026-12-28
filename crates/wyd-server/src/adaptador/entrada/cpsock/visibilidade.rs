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
use wyd_protocol::payload::Action;

use super::conexao::Escritor;
use crate::dominio::cidade::posicao_de_entrada;
use crate::dominio::comercio_npc::CatalogoDeLoja;
use crate::dominio::npc::NpcPronto;
use crate::dominio::visibilidade::na_vista;
use crate::infra::metricas_operacoes::MetricasDeOperacoes;
use crate::infra::relogio::RelogioDeParedeSistema;
use crate::porta::relogio::RelogioDeParede;
use entrega::mob_normal;

mod combate;
mod combate_alvos;
mod combate_chaos;
mod combate_golpes;
mod combate_tipos;
mod consultas;
mod entrega;
mod fila;
mod mobs;
mod multicast;
mod npcs;
mod renascimento;
#[cfg(test)]
mod testes_apoio;

pub(super) use combate_tipos::{DadosDeAtaque, RelatoDeAtaque, ResultadoDeAtaqueNaCena};
pub(in crate::adaptador::entrada::cpsock) use renascimento::{Morto, RetiradaDoMorto};

struct SessaoEmCena {
    fila: fila::FilaDeSaida,
    escritor: Escritor,
    posicao: Ponto,
    personagem: PersonagemResumo,
    visiveis: HashSet<SessionId>,
    ultimo_ataque_ms: Option<u64>,
    progresso_critico: u16,
}

/// Sessões em cena registradas no processo do canal.
pub(super) struct CentralDeCena {
    sessoes: Mutex<HashMap<SessionId, SessaoEmCena>>,
    mortos: Mutex<HashMap<SessionId, renascimento::Morto>>,
    renascendo: Mutex<HashSet<SessionId>>,
    persistencia_hp: Mutex<()>,
    npcs: Arc<Vec<NpcPronto>>,
    mobs: Mutex<mobs::MobsEmCena>,
    catalogo: Arc<CatalogoDeLoja>,
    operacoes: Arc<MetricasDeOperacoes>,
    relogio: Arc<dyn RelogioDeParede>,
    #[cfg(test)]
    espera_hp0: Mutex<Option<std::sync::mpsc::Sender<SessionId>>>,
    #[cfg(test)]
    espera_renovacao: Mutex<Option<std::sync::mpsc::Sender<SessionId>>>,
    #[cfg(test)]
    observacao_ataque: Mutex<Option<std::sync::mpsc::Sender<SessionId>>>,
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
            let em_cena = mapa.remove(&self.sessao).is_some();
            self.central.esquecer_morto(self.sessao);
            if !em_cena {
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
        let mobs = Mutex::new(mobs::MobsEmCena::de_npcs(&npcs));
        Self {
            sessoes: Mutex::new(HashMap::new()),
            mortos: Mutex::new(HashMap::new()),
            renascendo: Mutex::new(HashSet::new()),
            persistencia_hp: Mutex::new(()),
            npcs,
            mobs,
            catalogo,
            operacoes,
            relogio: Arc::new(RelogioDeParedeSistema),
            #[cfg(test)]
            espera_hp0: Mutex::new(None),
            #[cfg(test)]
            espera_renovacao: Mutex::new(None),
            #[cfg(test)]
            observacao_ataque: Mutex::new(None),
        }
    }

    /// Injeta o relógio usado no prazo do respawn automático.
    #[cfg(test)]
    pub(super) fn com_relogio(mut self, relogio: Arc<dyn RelogioDeParede>) -> Self {
        self.relogio = relogio;
        self
    }

    pub(super) fn agora_segundos(&self) -> i64 {
        self.relogio.agora_segundos()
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
        let fila = fila::FilaDeSaida::nova(sessao, escritor.clone());
        let mut mapa = self.trancar();
        self.esquecer_morto(sessao);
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
                escritor,
                posicao,
                personagem,
                visiveis,
                ultimo_ataque_ms: None,
                progresso_critico: 0,
            },
        );
        let mut avisos = vec![entrega::anunciar_pk_info_proprio(sessao, &fila)];
        if !presentes.is_empty() {
            avisos.extend(entrega::revelar_presentes(sessao, &fila, presentes));
        }
        let mobs = mobs::trancar_mobs(self);
        avisos.extend(npcs::revelar_na_entrada(
            sessao, &self.npcs, posicao, &fila, &mobs,
        ));
        drop(mobs);
        let confirmacao = fila.confirmar();
        if let Some(criar_mob) = criar_mob {
            avisos.extend(entrega::anunciar_entrada(sessao, alvos, criar_mob));
        }
        drop(mapa);
        entrega::emitir(avisos);
        let _ = confirmacao.recv();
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
}
