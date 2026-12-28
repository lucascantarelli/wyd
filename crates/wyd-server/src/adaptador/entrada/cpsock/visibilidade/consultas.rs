//! Consultas e ajustes pontuais da cena usados pelos handlers do CPSock.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::CreateMob;

use super::super::selecao::i16_coordenada;
use super::CentralDeCena;
use crate::dominio::bau::eh_guarda_do_cargo;
use crate::dominio::cidade::posicao_de_entrada;
use crate::dominio::npc::NpcPronto;
use crate::dominio::visibilidade::na_vista;

impl CentralDeCena {
    /// NPC da cena pelo `mob_id`, se existir.
    pub(in crate::adaptador::entrada::cpsock) fn npc_por_mob_id(
        &self,
        mob_id: u16,
    ) -> Option<NpcPronto> {
        self.npcs.iter().find(|npc| npc.mob_id == mob_id).cloned()
    }

    /// Posição atual da sessão em cena (base do `GetInView` da loja).
    pub(in crate::adaptador::entrada::cpsock) fn posicao_da_sessao(
        &self,
        sessao: SessionId,
    ) -> Option<wyd_core::modelo::posicao::Ponto> {
        self.trancar().get(&sessao).map(|item| item.posicao)
    }

    /// `true` quando algum guarda do baú (`merchant = 2`) está na vista da sessão.
    pub(in crate::adaptador::entrada::cpsock) fn guarda_do_cargo_na_vista(
        &self,
        sessao: SessionId,
    ) -> bool {
        let Some(posicao) = self.posicao_da_sessao(sessao) else {
            return false;
        };
        self.npcs
            .iter()
            .any(|npc| eh_guarda_do_cargo(npc.merchant) && na_vista(posicao, npc.posicao))
    }

    /// Monta o `CreateMob` normal com a posição atual da cena, não a do resumo da seleção.
    pub(in crate::adaptador::entrada::cpsock) fn create_mob_normal(
        &self,
        sessao: SessionId,
        resumo: &PersonagemResumo,
    ) -> Result<CreateMob, super::super::Erro> {
        let posicao = self
            .trancar()
            .get(&sessao)
            .map(|item| item.posicao)
            .unwrap_or_else(|| posicao_de_entrada(resumo));
        super::entrega::mob_normal(resumo, sessao, posicao)
    }

    /// Envia o `CreateMob` normal do level-up aos observadores que têm a sessão na vista.
    pub(in crate::adaptador::entrada::cpsock) fn multicast_create_mob_level_up(
        &self,
        sessao: SessionId,
        mob: &CreateMob,
    ) {
        let filas: Vec<_> = self
            .trancar()
            .iter()
            .filter(|(id, item)| **id != sessao && item.visiveis.contains(&sessao))
            .map(|(_, item)| item.fila.clone())
            .collect();
        for fila in filas {
            fila.enviar(vec![super::fila::Quadro::Criar(*mob)]);
        }
    }

    /// Copia a posição atual da cena para o resumo; a posição da cena prevalece sobre o spawn da
    /// última cidade em um `CharacterLogin` repetido.
    pub(in crate::adaptador::entrada::cpsock) fn ajustar_posicao(
        &self,
        sessao: SessionId,
        personagem: &mut PersonagemResumo,
    ) {
        let posicao = self.trancar().get(&sessao).map(|item| item.posicao);
        if let Some(posicao) = posicao {
            personagem.pos_x = i16_coordenada(posicao.x);
            personagem.pos_y = i16_coordenada(posicao.y);
            personagem.last_city = None;
        }
    }
}
