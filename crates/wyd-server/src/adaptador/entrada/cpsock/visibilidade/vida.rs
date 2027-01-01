//! Vida em cena: poção (`_MSG_UseItem`), regeneração de HP/MP e Nyerds (769).
//!
//! O estado por sessão (`req_hp`, `req_mp`, `ultimo_uso_pocao_ms`) fica em
//! [`SessaoEmCena`]. A poção é decidida sob o lock da cena, persistida no handler
//! (`SaveCharacterReward` com a mudança de pilha) e só depois aplicada; a
//! regeneração roda um tick por segundo e persiste HP/MP fora do lock.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::modelo::recompensa::{CarryItemChange, CharacterRewardSave};

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::vida::{
    aplicar_pocao, consumir_unidade, efeito_de_pocao, EfeitoDePocao, POTION_DELAY_MS,
};

use super::super::resposta_score::update_score_de;
use super::super::selecao::client_id;
use super::fila::Quadro;
use super::CentralDeCena;

/// Recusa imediata do pedido de uso de item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecusaDeUso {
    /// Sessão sem personagem em cena.
    ForaDaCena,
    /// Tipo/posição de origem inválidos.
    ItemInvalido,
}

/// Desfecho da decisão de uso de poção.
pub(crate) enum DecisaoDeUso {
    /// Uso dentro da janela de `PotionDelay`: reenviar o slot sem consumir.
    RecusadaPorDelay(ItemResumo),
    /// Uso válido; o handler persiste `save` e depois chama [`Self::aplicar`].
    Usar(Box<UsoDePocao>),
}

/// Plano de uso de poção já validado na cena.
pub(crate) struct UsoDePocao {
    /// Sessão que usa o item.
    pub(crate) sessao: SessionId,
    /// Conta dona da sessão.
    pub(crate) conta: AccountId,
    /// Personagem em cena.
    pub(crate) personagem: CharacterId,
    /// Slot da mochila (`0..63`).
    pub(crate) slot: u8,
    /// Item antes do consumo.
    pub(crate) item_antes: ItemResumo,
    /// Item depois do consumo; `None` limpa o slot.
    pub(crate) item_depois: Option<ItemResumo>,
    /// Efeito da poção.
    pub(crate) efeito: EfeitoDePocao,
    /// Classe do personagem (serialização do item).
    pub(crate) classe: i16,
    /// `SaveCharacterReward` da pilha consumida.
    pub(crate) save: CharacterRewardSave,
}

/// Resultado aplicado da poção na cena.
pub(crate) struct RelatoDeUso {
    /// Item que ficou no slot (ou `VAZIO`).
    pub(crate) item_depois: ItemResumo,
    /// HP atual (não muda com poção).
    pub(crate) hp: i32,
    /// MP atual (não muda com poção).
    pub(crate) mp: i32,
    /// Alvo de HP após a poção.
    pub(crate) req_hp: i32,
    /// Alvo de MP após a poção.
    pub(crate) req_mp: i32,
}

/// Mudança de vida produzida por um tick de regeneração.
pub(crate) struct AlteracaoDeVida {
    /// Sessão alterada.
    pub(crate) sessao: SessionId,
    /// Conta dona.
    pub(crate) conta: AccountId,
    /// Personagem alterado.
    pub(crate) personagem: CharacterId,
    /// HP atual.
    pub(crate) hp: i32,
    /// MP atual.
    pub(crate) mp: i32,
    /// `true` quando o HP mudou (gera `UpdateScore` próprio e na vista).
    pub(crate) hp_mudou: bool,
    /// `true` quando o MP mudou.
    pub(crate) mp_mudou: bool,
}

/// Nyerds (769) salvou a vítima da morte: mudança de `Equip[13]` a persistir e anunciar.
pub(crate) struct NyerdsSalvo {
    /// Sessão salva.
    pub(crate) sessao: SessionId,
    /// Conta da vítima.
    pub(crate) conta: AccountId,
    /// Personagem salvo.
    pub(crate) personagem: CharacterId,
    /// Item que ficou em `Equip[13]` (ou limpo ao zerar a carga).
    pub(crate) item_depois: Option<ItemResumo>,
    /// `SaveCharacterReward` da carga consumida.
    pub(crate) save: CharacterRewardSave,
}

impl CentralDeCena {
    /// Decide o uso de poção no slot `sour_pos` da mochila (`sour_type == 1`).
    ///
    /// # Errors
    ///
    /// [`RecusaDeUso`] quando a sessão não está em cena ou o tipo/posição/slot não é
    /// uma poção conhecida.
    pub(crate) fn decidir_uso_de_pocao(
        &self,
        sessao: SessionId,
        sour_type: i32,
        sour_pos: i32,
        agora_ms: u64,
    ) -> Result<DecisaoDeUso, RecusaDeUso> {
        if sour_type != 1 {
            return Err(RecusaDeUso::ItemInvalido);
        }
        let slot = usize::try_from(sour_pos)
            .ok()
            .filter(|pos| *pos < 64)
            .ok_or(RecusaDeUso::ItemInvalido)?;
        let mapa = self.trancar();
        let item = mapa.get(&sessao).ok_or(RecusaDeUso::ForaDaCena)?;
        let antes = item.personagem.carry[slot];
        if antes.index == 0 {
            return Err(RecusaDeUso::ItemInvalido);
        }
        let efeito = efeito_de_pocao(antes.index).ok_or(RecusaDeUso::ItemInvalido)?;
        if item
            .ultimo_uso_pocao_ms
            .is_some_and(|ultimo| agora_ms.saturating_sub(ultimo) < POTION_DELAY_MS)
        {
            return Ok(DecisaoDeUso::RecusadaPorDelay(antes));
        }
        let item_depois = consumir_unidade(antes);
        let personagem = &item.personagem;
        let save = CharacterRewardSave {
            exp_expected: personagem.exp,
            exp_after: personagem.exp,
            level_expected: personagem.level,
            level_after: personagem.level,
            coin_expected: personagem.coin,
            coin_after: personagem.coin,
            items: vec![CarryItemChange {
                slot: u8::try_from(slot).unwrap_or(0),
                expected_item: Some(antes),
                after_item: item_depois,
            }],
            equip: None,
            chaos: None,
            bonus_de_nivel: None,
        };
        Ok(DecisaoDeUso::Usar(Box::new(UsoDePocao {
            sessao,
            conta: personagem.account_id,
            personagem: personagem.character_id,
            slot: u8::try_from(slot).unwrap_or(0),
            item_antes: antes,
            item_depois,
            efeito,
            classe: personagem.class,
            save,
        })))
    }

    /// Aplica na cena a poção já persistida; devolve `None` se a sessão saiu ou o
    /// slot mudou desde a decisão.
    pub(crate) fn aplicar_uso_de_pocao(
        &self,
        plano: &UsoDePocao,
        agora_ms: u64,
    ) -> Option<RelatoDeUso> {
        let mut mapa = self.trancar();
        let item = mapa.get_mut(&plano.sessao)?;
        let slot = usize::from(plano.slot);
        if item.personagem.carry.get(slot).copied() != Some(plano.item_antes) {
            return None;
        }
        item.personagem.carry[slot] = plano.item_depois.unwrap_or(ItemResumo::VAZIO);
        let (req_hp, req_mp) = aplicar_pocao(
            item.personagem.hp,
            item.personagem.hp_max,
            item.personagem.mp,
            item.personagem.mp_max,
            item.req_hp,
            item.req_mp,
            plano.efeito,
        );
        item.req_hp = req_hp;
        item.req_mp = req_mp;
        item.ultimo_uso_pocao_ms = Some(agora_ms);
        Some(RelatoDeUso {
            item_depois: item.personagem.carry[slot],
            hp: item.personagem.hp,
            mp: item.personagem.mp,
            req_hp,
            req_mp,
        })
    }

    /// Enfileira `SendItem` no próprio destino (Nyerds em `Equip[13]`).
    pub(crate) fn enfileirar_send_item(
        &self,
        sessao: SessionId,
        inv_type: u16,
        slot: u16,
        item: [u8; 8],
    ) -> bool {
        let mapa = self.trancar();
        let Some(destino) = mapa.get(&sessao) else {
            return false;
        };
        destino.fila.enviar(vec![Quadro::SendItem {
            id: client_id(sessao),
            inv_type,
            slot,
            item,
        }]);
        true
    }

    /// Envia `UpdateScore` atualizado ao próprio personagem e aos jogadores com ele na vista.
    pub(crate) fn anunciar_vida(&self, sessao: SessionId) -> bool {
        let mapa = self.trancar();
        let Some(alvo) = mapa.get(&sessao) else {
            return false;
        };
        let score = update_score_de(&alvo.personagem);
        let id = client_id(sessao);
        for (outra, peer) in mapa.iter() {
            if *outra == sessao || peer.visiveis.contains(&sessao) {
                peer.fila.enviar(vec![Quadro::UpdateScore { id, score }]);
            }
        }
        true
    }

    /// Persiste HP e MP atuais da sessão em cena, sob o lock de persistência de HP.
    ///
    /// Devolve `None` quando a sessão não está mais em cena.
    pub(in crate::adaptador::entrada::cpsock) fn persistir_vida_da_sessao(
        &self,
        sessoes: &SessoesDoCanal,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Option<Result<(), ErroSessaoPersistida>> {
        let _turno = self
            .persistencia_hp
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (hp, mp) = {
            let mapa = self.trancar();
            let item = mapa.get(&sessao)?;
            (item.personagem.hp, item.personagem.mp)
        };
        let hp_resultado = sessoes.persistir_hp(sessao, conta, personagem, hp);
        let mp_resultado = sessoes.persistir_mp(sessao, conta, personagem, mp);
        Some(match (hp_resultado, mp_resultado) {
            (Err(erro), _) | (_, Err(erro)) => Err(erro),
            (Ok(()), Ok(())) => Ok(()),
        })
    }
}
