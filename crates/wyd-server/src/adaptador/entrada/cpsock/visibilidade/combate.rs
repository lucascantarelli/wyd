//! Resolução do ataque na cena (`Attack`/`AttackOne`/`AttackTwo`): cooldown,
//! skill, vista, alcance, fórmula, MP, morte, `RemoveMob::DEATH` e persistência.

use super::combate_alvos::{
    anunciar_mortes_de_jogadores, anunciar_mortes_de_mobs, aplicar_efeitos_de_skill,
    registrar_atingido,
};
use super::combate_chaos::aplicar_chaos_nas_mortes;
use super::combate_golpes::{resolver_alvos, Golpes, ResultadoDosGolpes};
use super::combate_tipos::{
    motivo_de_recusa, DadosDeAtaque, RecompensaDeMembro, RelatoDeAtaque, ResultadoDeAtaqueNaCena,
};
use super::entrega;
use super::equipe_exp::acumular_em;
use super::mobs;
use super::CentralDeCena;
use std::collections::HashMap;
use wyd_core::dominio::combate::{
    caster_de_personagem, custo_de_skill, double_critical, pronto_para_atacar, validar_habilidade,
    AttackRules, GeradorMsvc,
};

use wyd_core::dominio::exp_equipe::{distribuir_exp, MembroDaEquipe, ParametrosDeRateio};
use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::recompensa::CharacterRewardSave;

/// Alcance padrão do corpo a corpo em tiles (Chebyshev); `H` até a captura.
pub(super) const ALCANCE_ATAQUE_TILES: u32 = 2;
/// Intervalo mínimo entre ataques da mesma sessão em ms (`_MSG_Attack.md`); `H` na captura.
pub(super) const COOLDOWN_ATAQUE_MS: u64 = 800;

impl CentralDeCena {
    /// Resolve um ataque de `sessao` contra os `alvos` (`target_id` do fio) sob o
    /// lock da cena. Só marca cooldown/MP/progresso quando ao menos um alvo
    /// entra no alcance.
    pub(crate) fn atacar(
        &self,
        sessao: SessionId,
        agora_ms: u64,
        alvos: &[i32],
        dados: &DadosDeAtaque,
    ) -> ResultadoDeAtaqueNaCena {
        let mut mapa = self.trancar();
        let mut mobs = mobs::trancar_mobs(self);
        let (ultimo_ataque, posicao, visiveis, personagem, progresso_anterior) = {
            let Some(atacante) = mapa.get(&sessao) else {
                return ResultadoDeAtaqueNaCena::Recusado("sem_cena");
            };
            (
                atacante.ultimo_ataque_ms,
                atacante.posicao,
                atacante.visiveis.clone(),
                atacante.personagem.clone(),
                atacante.progresso_critico,
            )
        };
        if !pronto_para_atacar(ultimo_ataque, agora_ms, COOLDOWN_ATAQUE_MS) {
            return ResultadoDeAtaqueNaCena::Recusado("cooldown");
        }
        let caster_base = caster_de_personagem(&personagem);
        let mut habilidade = None;
        let mut custo_mp = 0i32;
        let mut limite_alvos = usize::MAX;
        let tempestade = dados.usar_skill && dados.habilidade.is_some_and(|hab| hab.indice == 79);
        if dados.usar_skill {
            let Some(hab) = dados.habilidade else {
                return ResultadoDeAtaqueNaCena::Recusado("habilidade_ausente");
            };
            if let Err(recusa) = validar_habilidade(&caster_base, &hab) {
                return ResultadoDeAtaqueNaCena::Recusado(motivo_de_recusa(recusa));
            }
            custo_mp = custo_de_skill(&caster_base, &hab);
            if personagem.mp < custo_mp {
                return ResultadoDeAtaqueNaCena::Recusado("mp_insuficiente");
            }
            limite_alvos = if tempestade {
                6
            } else {
                usize::from(hab.max_target).max(1)
            };
            habilidade = Some(hab);
        }
        let alcance = habilidade.map_or(ALCANCE_ATAQUE_TILES, |hab| {
            if hab.range_tiles > 0 {
                u32::from(hab.range_tiles)
            } else {
                ALCANCE_ATAQUE_TILES
            }
        });
        let Some(regras) = AttackRules::new(alcance, COOLDOWN_ATAQUE_MS) else {
            return ResultadoDeAtaqueNaCena::Recusado("regras_invalidas");
        };
        let mut rng = GeradorMsvc::novo(dados.semente);
        let mut progresso_cliente = dados.progresso;
        let mut progresso_servidor = progresso_anterior;
        let mut critico_duplo = 0u8;
        if !dados.usar_skill {
            critico_duplo = double_critical(
                &mut rng,
                personagem.current_score.attack_run,
                caster_base.critico_efetivo(),
                &mut progresso_servidor,
                &mut progresso_cliente,
            );
        }
        let resultado = resolver_alvos(
            &mut mapa,
            &mut mobs,
            &Golpes {
                sessao,
                alvos,
                visiveis: &visiveis,
                posicao,
                caster: caster_base,
                habilidade,
                tempestade,
                limite_alvos,
                regras,
                permite_proc: dados.permite_proc,
            },
            &mut rng,
            &mut critico_duplo,
        );
        if !resultado.resolveu {
            let motivo = match (resultado.fora_de_alcance, resultado.fora_da_vista) {
                (0, 0) => "sem_alvo",
                (_, 0) => "fora_de_alcance",
                (0, _) => "fora_da_vista",
                _ => "alvos_todos_recusados",
            };
            return ResultadoDeAtaqueNaCena::Recusado(motivo);
        }
        let ResultadoDosGolpes {
            danos,
            acertos,
            fora_de_alcance,
            fora_da_vista,
            mortos,
            sessoes_mortas,
            abatidos,
            mut atingidos,
            nyerds_salvos,
            ..
        } = resultado;
        let (hp, mp, mp_antes, req_mp) = {
            let Some(atacante) = mapa.get_mut(&sessao) else {
                return ResultadoDeAtaqueNaCena::Recusado("sem_cena");
            };
            atacante.ultimo_ataque_ms = Some(agora_ms);
            if !dados.usar_skill {
                atacante.progresso_critico = progresso_servidor;
            }
            let (hp_antes, mp_antes) = (atacante.personagem.hp, atacante.personagem.mp);
            aplicar_efeitos_de_skill(&mut atacante.personagem, habilidade, custo_mp);
            let (hp, mp) = (atacante.personagem.hp, atacante.personagem.mp);
            if mp != mp_antes {
                let gasto = (mp_antes - mp).max(0);
                atacante.req_mp = atacante.req_mp.saturating_sub(gasto).max(mp);
            }
            let req_mp = i16::try_from(atacante.req_mp).unwrap_or(i16::MAX);
            if hp != hp_antes {
                registrar_atingido(&mut atingidos, sessao, &atacante.personagem, hp);
            }
            (hp, mp, mp_antes, req_mp)
        };
        let mut recompensa = None;
        let mut recompensas_equipe: HashMap<SessionId, CharacterRewardSave> = HashMap::new();
        for abate in &abatidos {
            let Some(atacante_ref) = mapa.get(&sessao) else {
                break;
            };
            let exp_total = mobs::exp_base(&atacante_ref.personagem, &abate.mob, &self.catalogo);
            let nivel_matador = atacante_ref.personagem.level;
            let mut ids = dados.party.clone();
            if !ids.contains(&sessao) {
                ids.push(sessao);
            }
            let membros: Vec<MembroDaEquipe> = ids
                .into_iter()
                .filter_map(|id| {
                    mapa.get(&id).map(|item| MembroDaEquipe {
                        sessao: id,
                        nivel: item.personagem.level,
                        posicao: item.posicao,
                        vivo: item.personagem.hp > 0,
                    })
                })
                .collect();
            let cotas = distribuir_exp(
                exp_total,
                &membros,
                abate.mob.posicao,
                nivel_matador,
                ParametrosDeRateio::default(),
            );
            let cota_matador = cotas
                .iter()
                .find(|(membro, _)| *membro == sessao)
                .map_or(0, |(_, cota)| *cota);
            if let Some(atacante) = mapa.get_mut(&sessao) {
                if let Some(nova) = mobs::conceder_com_exp(
                    &mut atacante.personagem,
                    &abate.mob,
                    cota_matador,
                    &mut rng,
                    &self.catalogo,
                ) {
                    mobs::acumular(&mut recompensa, nova);
                }
            }
            for (membro, cota) in cotas {
                if membro == sessao {
                    continue;
                }
                let Some(item) = mapa.get_mut(&membro) else {
                    continue;
                };
                if let Some(nova) = mobs::conceder_com_exp(
                    &mut item.personagem,
                    &abate.mob,
                    cota,
                    &mut rng,
                    &self.catalogo,
                ) {
                    acumular_em(&mut recompensas_equipe, membro, nova);
                }
            }
        }
        let exp = mapa.get(&sessao).map_or(0, |item| item.personagem.exp);
        let recompensas_de_equipe: Vec<RecompensaDeMembro> = recompensas_equipe
            .into_iter()
            .filter_map(|(id, save)| {
                mapa.get(&id).map(|item| RecompensaDeMembro {
                    sessao: id,
                    conta: item.personagem.account_id,
                    personagem: item.personagem.character_id,
                    save,
                })
            })
            .collect();
        let chaos_vitimas =
            aplicar_chaos_nas_mortes(&mut mapa, sessao, &sessoes_mortas, &mut recompensa);
        let morto_em = self.agora_segundos();
        let mut registro = self.trancar_mortos();
        let mut avisos = anunciar_mortes_de_jogadores(
            &mut mapa,
            &mut registro,
            sessao,
            &sessoes_mortas,
            morto_em,
        );
        for alvo in &chaos_vitimas {
            if let Some(morto) = registro.get_mut(&alvo.sessao) {
                morto.cp_penalidade = alvo.cp_penalidade;
            }
        }
        drop(registro);
        avisos.extend(anunciar_mortes_de_mobs(&mut mapa, sessao, &abatidos));
        drop(mobs);
        drop(mapa);
        entrega::emitir(avisos);
        #[cfg(test)]
        self.avisar_ataque_resolvido(sessao);
        ResultadoDeAtaqueNaCena::Resolvido(Box::new(RelatoDeAtaque {
            danos,
            atingidos,
            hp,
            mp,
            mp_alterado: mp != mp_antes,
            exp,
            posicao,
            progresso: if dados.usar_skill {
                dados.progresso
            } else {
                progresso_servidor
            },
            critico_duplo,
            req_mp,
            acertos,
            mortos,
            fora_de_alcance,
            fora_da_vista,
            recompensa,
            recompensas_de_equipe,
            chaos_vitimas,
            nyerds_salvos,
        }))
    }
}
