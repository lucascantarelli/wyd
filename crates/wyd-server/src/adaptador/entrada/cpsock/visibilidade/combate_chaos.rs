//! Chaos da morte PvP na cena: aplica CP e streaks ao assassino e à vítima e
//! devolve as mudanças a persistir junto da morte (`SaveCharacterReward`).

use std::collections::HashMap;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::recompensa::{ChaosSave, CharacterRewardSave};

use crate::dominio::renascimento::{calcular_chaos_pvp, AlteracaoDeChaos, TipoDeMorte};

use super::combate_tipos::ChaosDeAlvo;
use super::SessaoEmCena;

/// Aplica o chaos PvP de cada vítima da morte no atacante e nas vítimas.
///
/// Retorna a alteração acumulada do assassino e a lista de vítimas com o `cp`
/// anterior à recuperação (para a penalidade de EXP) e o CAS de chaos delas.
pub(super) fn aplicar_chaos_de_mortes_pvp(
    mapa: &mut HashMap<SessionId, SessaoEmCena>,
    sessao: SessionId,
    sessoes_mortas: &[SessionId],
) -> (Option<AlteracaoDeChaos>, Vec<ChaosDeAlvo>) {
    let Some(original) = mapa.get(&sessao).map(|item| item.personagem.clone()) else {
        return (None, Vec::new());
    };
    let mut assassino = original.clone();
    let mut vitimas = Vec::new();
    for &vitima_sessao in sessoes_mortas {
        let Some((posicao, vitima)) = mapa
            .get(&vitima_sessao)
            .map(|item| (item.posicao, item.personagem.clone()))
        else {
            continue;
        };
        let tipo = TipoDeMorte::de(posicao, true);
        let Some((alteracao_assassino, alteracao_vitima)) =
            calcular_chaos_pvp(&assassino, &vitima, tipo)
        else {
            continue;
        };
        if alteracao_assassino.mudou() {
            assassino.cp = alteracao_assassino.cp_depois;
            assassino.cur_kill = alteracao_assassino.cur_kill_depois;
            assassino.tot_kill = alteracao_assassino.tot_kill_depois;
        }
        if alteracao_vitima.mudou() {
            if let Some(item) = mapa.get_mut(&vitima_sessao) {
                item.personagem.cp = alteracao_vitima.cp_depois;
                item.personagem.cur_kill = alteracao_vitima.cur_kill_depois;
                item.personagem.tot_kill = alteracao_vitima.tot_kill_depois;
            }
        }
        let save = alteracao_vitima.mudou().then(|| CharacterRewardSave {
            exp_expected: vitima.exp,
            exp_after: vitima.exp,
            level_expected: vitima.level,
            level_after: vitima.level,
            coin_expected: vitima.coin,
            coin_after: vitima.coin,
            items: Vec::new(),
            equip: None,
            chaos: Some(alteracao_vitima.como_save()),
            bonus_de_nivel: None,
        });
        vitimas.push(ChaosDeAlvo {
            sessao: vitima_sessao,
            conta: vitima.account_id,
            personagem: vitima.character_id,
            cp_penalidade: alteracao_vitima.cp_antes,
            save,
        });
    }
    let mudou = original.cp != assassino.cp
        || original.cur_kill != assassino.cur_kill
        || original.tot_kill != assassino.tot_kill;
    if !mudou {
        return (None, vitimas);
    }
    if let Some(atacante) = mapa.get_mut(&sessao) {
        atacante.personagem.cp = assassino.cp;
        atacante.personagem.cur_kill = assassino.cur_kill;
        atacante.personagem.tot_kill = assassino.tot_kill;
    }
    (
        Some(AlteracaoDeChaos {
            cp_antes: original.cp,
            cp_depois: assassino.cp,
            cur_kill_antes: original.cur_kill,
            cur_kill_depois: assassino.cur_kill,
            tot_kill_antes: original.tot_kill,
            tot_kill_depois: assassino.tot_kill,
        }),
        vitimas,
    )
}

/// Aplica o chaos das vítimas e anexa a mudança do assassino à recompensa.
pub(super) fn aplicar_chaos_nas_mortes(
    mapa: &mut HashMap<SessionId, SessaoEmCena>,
    sessao: SessionId,
    sessoes_mortas: &[SessionId],
    recompensa: &mut Option<CharacterRewardSave>,
) -> Vec<ChaosDeAlvo> {
    let (chaos_assassino, vitimas) = aplicar_chaos_de_mortes_pvp(mapa, sessao, sessoes_mortas);
    if let Some(alteracao) = chaos_assassino {
        let save = alteracao.como_save();
        if let Some(salva) = recompensa.as_mut() {
            salva.chaos = Some(save);
        } else if let Some(atacante) = mapa.get(&sessao) {
            *recompensa = Some(save_de_chaos_do_assassino(&atacante.personagem, save));
        }
    }
    vitimas
}

/// `SaveCharacterReward` só de chaos para o assassino sem recompensa de mob.
fn save_de_chaos_do_assassino(
    personagem: &PersonagemResumo,
    chaos: ChaosSave,
) -> CharacterRewardSave {
    CharacterRewardSave {
        exp_expected: personagem.exp,
        exp_after: personagem.exp,
        level_expected: personagem.level,
        level_after: personagem.level,
        coin_expected: personagem.coin,
        coin_after: personagem.coin,
        items: Vec::new(),
        equip: None,
        chaos: Some(chaos),
        bonus_de_nivel: None,
    }
}
