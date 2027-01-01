//! Operações de cena usadas pelos comandos de GM (teleporte, ajuste e aviso).

use wyd_core::modelo::gm::GmAjuste;
use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::posicao::Ponto;

use super::super::conexao::Escritor;
use super::super::despacho::PRAZO_DESPACHO;
use super::super::resposta;
use super::fila::Quadro;
use super::mobs::MobEmCena;
use super::CentralDeCena;
use crate::dominio::npc::{MAX_MOB, MAX_USER};
use crate::dominio::visibilidade::na_vista;

fn i16_de_i32(valor: i32) -> i16 {
    i16::try_from(valor).unwrap_or(if valor < 0 { i16::MIN } else { i16::MAX })
}

fn aplicar_no_resumo(personagem: &mut PersonagemResumo, ajuste: &GmAjuste) {
    if let Some(level) = ajuste.level {
        personagem.level = level;
    }
    if let Some(exp) = ajuste.exp {
        personagem.exp = exp;
    }
    if let Some(coin) = ajuste.coin {
        personagem.coin = coin;
    }
    if let Some(magic) = ajuste.magic {
        personagem.magic = magic;
    }
    if let Some(mask) = ajuste.learned_skill_mask {
        personagem.learned_skill_mask = mask;
    }
    if let Some(valor) = ajuste.score_bonus {
        personagem.score_bonus = valor;
    }
    if let Some(valor) = ajuste.special_bonus {
        personagem.special_bonus = valor;
    }
    if let Some(valor) = ajuste.skill_bonus {
        personagem.skill_bonus = valor;
    }
    if let Some(valor) = ajuste.critical {
        personagem.critical = valor;
    }
    if let Some(valor) = ajuste.save_mana {
        personagem.save_mana = valor;
    }
    if let Some(hp) = ajuste.hp {
        personagem.hp = hp;
        personagem.current_score.hp = hp;
    }
    if let Some(mp) = ajuste.mp {
        personagem.mp = mp;
        personagem.current_score.mp = mp;
    }
    if let Some(valor) = ajuste.strength {
        personagem.base_score.strength = valor;
        personagem.current_score.strength = valor;
    }
    if let Some(valor) = ajuste.intelligence {
        personagem.base_score.intelligence = valor;
        personagem.current_score.intelligence = valor;
    }
    if let Some(valor) = ajuste.dexterity {
        personagem.base_score.dexterity = valor;
        personagem.current_score.dexterity = valor;
    }
    if let Some(valor) = ajuste.constitution {
        personagem.base_score.constitution = valor;
        personagem.current_score.constitution = valor;
    }
    if let Some(valor) = ajuste.ac {
        personagem.base_score.ac = valor;
        personagem.current_score.ac = valor;
    }
    if let Some(valor) = ajuste.damage {
        personagem.base_score.damage = valor;
        personagem.current_score.damage = valor;
    }
    if let Some(valor) = ajuste.attack_run {
        let byte = u8::try_from(valor).unwrap_or(u8::MAX);
        personagem.base_score.attack_run = byte;
        personagem.current_score.attack_run = byte;
    }
    if let Some(especiais) = ajuste.special {
        for (destino, valor) in personagem.special.iter_mut().zip(especiais) {
            *destino = i16_de_i32(valor);
        }
        // `score::recalcular` parte de `base_score`; sem atualizar os dois scores o
        // ajuste some no próximo `UpdateScore`.
        personagem.base_score.special = personagem.special;
        personagem.current_score.special = personagem.special;
    }
    if let Some(cp) = ajuste.cp {
        personagem.cp = cp;
    }
    if let Some(mudanca) = &ajuste.item {
        let slot = usize::from(mudanca.slot);
        if let Some(destino) = slot
            .checked_sub(16)
            .and_then(|i| personagem.carry.get_mut(i))
        {
            *destino = mudanca.after.unwrap_or(ItemResumo::VAZIO);
        } else if let Some(destino) = personagem.equip.get_mut(slot) {
            *destino = mudanca.after.unwrap_or(ItemResumo::VAZIO);
        }
    }
}

impl CentralDeCena {
    /// Sessão e posição do personagem em cena com o nome informado.
    pub(in crate::adaptador::entrada::cpsock) fn sessao_por_nome(
        &self,
        nome: &str,
    ) -> Option<(SessionId, Ponto)> {
        self.trancar()
            .iter()
            .find(|(_, item)| item.personagem.name.eq_ignore_ascii_case(nome))
            .map(|(id, item)| (*id, item.posicao))
    }

    /// Aplica o ajuste de GM já persistido ao personagem em cena.
    pub(in crate::adaptador::entrada::cpsock) fn aplicar_ajuste_gm(
        &self,
        sessao: SessionId,
        ajuste: &GmAjuste,
    ) -> Option<PersonagemResumo> {
        let mut mapa = self.trancar();
        let item = mapa.get_mut(&sessao)?;
        aplicar_no_resumo(&mut item.personagem, ajuste);
        if ajuste.hp.is_some() || ajuste.mp.is_some() {
            item.req_hp = item.personagem.hp_max;
            item.req_mp = item.personagem.mp_max;
        }
        Some(item.personagem.clone())
    }

    /// Sessões em cena com o escritor de cada uma, em ordem estável por identificador.
    pub(in crate::adaptador::entrada::cpsock) fn sessoes_em_cena(
        &self,
    ) -> Vec<(SessionId, Escritor)> {
        let mut itens: Vec<_> = self
            .trancar()
            .iter()
            .map(|(sessao, item)| (*sessao, item.escritor.clone()))
            .collect();
        itens.sort_by_key(|(sessao, _)| sessao.get());
        itens
    }

    /// Escritor de uma sessão em cena, se ela ainda estiver registrada.
    pub(in crate::adaptador::entrada::cpsock) fn escritor_da_sessao(
        &self,
        sessao: SessionId,
    ) -> Option<Escritor> {
        self.trancar()
            .get(&sessao)
            .map(|item| item.escritor.clone())
    }

    /// Encerra o socket de uma sessão pelo nome do personagem em cena.
    pub(in crate::adaptador::entrada::cpsock) fn encerrar_sessao_por_nome(
        &self,
        nome: &str,
    ) -> Option<SessionId> {
        let (sessao, escritor) = {
            let mapa = self.trancar();
            let (id, item) = mapa
                .iter()
                .find(|(_, item)| item.personagem.name.eq_ignore_ascii_case(nome))?;
            (*id, item.escritor.clone())
        };
        let _ = escritor.encerrar();
        Some(sessao)
    }

    /// Cria um mob combatente a partir do template em cena, na posição indicada.
    pub(in crate::adaptador::entrada::cpsock) fn criar_mob_em_cena(
        &self,
        template_mob_id: u16,
        posicao: Ponto,
    ) -> Option<u16> {
        let template = self
            .npcs
            .iter()
            .find(|npc| npc.mob_id == template_mob_id && npc.eh_mob_combatente())?
            .clone();
        let novo_id = {
            let mobs = super::mobs::trancar_mobs(self);
            (MAX_USER + 1..MAX_MOB)
                .find(|id| !mobs.contem(*id) && !self.npcs.iter().any(|npc| npc.mob_id == *id))?
        };
        let mut novo = template.clone();
        novo.mob_id = novo_id;
        novo.posicao = posicao;
        let criar = super::super::resposta_npc::create_mob_npc(&novo).ok()?;
        let hp = if template.score.hp > 0 {
            template.score.hp
        } else {
            template.score.max_hp.max(1)
        };
        {
            let mut mobs = super::mobs::trancar_mobs(self);
            mobs.inserir(
                novo_id,
                MobEmCena {
                    score: template.score,
                    posicao,
                    hp,
                    exp_reward: template.exp_reward,
                    coin_reward: template.coin_reward,
                    carry: template.carry,
                    vivo: true,
                },
            );
        }
        let mapa = self.trancar();
        for item in mapa.values() {
            if na_vista(item.posicao, posicao) {
                item.fila.enviar(vec![Quadro::Criar(criar)]);
            }
        }
        Some(novo_id)
    }

    /// Envia `MessagePanel` para todas as sessões em cena; devolve quantas receberam.
    pub(in crate::adaptador::entrada::cpsock) fn anunciar_painel_gm(&self, texto: &str) -> usize {
        let escritores: Vec<_> = self
            .trancar()
            .values()
            .map(|item| item.escritor.clone())
            .collect();
        escritores
            .iter()
            .filter(|escritor| {
                resposta::responder_mensagem_painel_com_limite(
                    escritor,
                    escritor.key_word(),
                    texto,
                    PRAZO_DESPACHO,
                )
                .is_ok()
            })
            .count()
    }

    /// Enfileira `UpdateScore` do estado atualizado para o próprio e a vista.
    pub(in crate::adaptador::entrada::cpsock) fn anunciar_ajuste_gm(
        &self,
        sessao: SessionId,
    ) -> bool {
        let mapa = self.trancar();
        let Some(alvo) = mapa.get(&sessao) else {
            return false;
        };
        let score = super::super::resposta_score::update_score_de(&alvo.personagem);
        let id = super::super::selecao::client_id(sessao);
        for (outra, peer) in mapa.iter() {
            if *outra == sessao || peer.visiveis.contains(&sessao) {
                peer.fila.enviar(vec![Quadro::UpdateScore { id, score }]);
            }
        }
        true
    }
}

#[cfg(test)]
mod testes;
