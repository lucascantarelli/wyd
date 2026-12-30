//! Tick de regeneração natural de HP/MP (1 s) e anúncio na cena.

use std::sync::atomic::Ordering;

use wyd_protocol::payload::SetHpMp;

use crate::dominio::vida::{aplicar_regeneracao, incremento_natural, TICKS_REGEN_NATURAL};

use super::super::resposta_score::update_score_de;
use super::super::selecao::client_id;
use super::fila::Quadro;
use super::vida::AlteracaoDeVida;
use super::CentralDeCena;

impl CentralDeCena {
    /// Processa um tick de 1 s de regeneração natural em todas as sessões em cena.
    ///
    /// A cada 10º tick o alvo cresce por [`incremento_natural`]; todo tick puxa até
    /// 2000 do alvo. HP alterado gera `UpdateScore` ao próprio e aos visíveis; só
    /// MP alterado gera `SetHpMp` ao próprio. Devolve as sessões que mudaram para o
    /// chamador persistir.
    pub(crate) fn processar_tick_regen(&self) -> Vec<AlteracaoDeVida> {
        let tick = self.tick_regen.fetch_add(1, Ordering::SeqCst) + 1;
        let natural = tick.is_multiple_of(TICKS_REGEN_NATURAL);
        let mut mapa = self.trancar();
        let mut mudancas = Vec::new();
        for (sessao, item) in mapa.iter_mut() {
            let personagem = &mut item.personagem;
            if personagem.hp <= 0 {
                continue;
            }
            let incremento = if natural {
                incremento_natural(personagem.level)
            } else {
                0
            };
            let (hp, mp, req_hp, req_mp) = aplicar_regeneracao(
                personagem.hp,
                personagem.hp_max,
                item.req_hp,
                personagem.mp,
                personagem.mp_max,
                item.req_mp,
                incremento,
            );
            let hp_mudou = hp != personagem.hp;
            let mp_mudou = mp != personagem.mp;
            personagem.hp = hp;
            personagem.mp = mp;
            personagem.current_score.hp = hp;
            personagem.current_score.mp = mp;
            item.req_hp = req_hp;
            item.req_mp = req_mp;
            if !hp_mudou && !mp_mudou {
                continue;
            }
            mudancas.push(AlteracaoDeVida {
                sessao: *sessao,
                conta: personagem.account_id,
                personagem: personagem.character_id,
                hp,
                mp,
                hp_mudou,
                mp_mudou,
            });
        }
        for mudanca in &mudancas {
            let Some(item) = mapa.get(&mudanca.sessao) else {
                continue;
            };
            let id = client_id(mudanca.sessao);
            if mudanca.hp_mudou {
                let score = update_score_de(&item.personagem);
                for (outra, peer) in mapa.iter() {
                    if *outra == mudanca.sessao || peer.visiveis.contains(&mudanca.sessao) {
                        peer.fila.enviar(vec![Quadro::UpdateScore { id, score }]);
                    }
                }
            } else if mudanca.mp_mudou {
                item.fila.enviar(vec![Quadro::HpMp {
                    id,
                    payload: SetHpMp {
                        hp: mudanca.hp,
                        mp: mudanca.mp,
                        req_hp: item.req_hp,
                        req_mp: item.req_mp,
                    },
                }]);
            }
        }
        mudancas
    }
}
