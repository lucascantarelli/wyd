//! Resolução dos golpes de um ataque contra os alvos de jogador e de mob.

use std::collections::{HashMap, HashSet};

use crate::dominio::renascimento::{aplicar_item_de_morte, mudanca_do_nyerds};
use crate::dominio::vida::aplicar_dano_vida;
use wyd_core::dominio::combate::{
    alvo_de_personagem, resolver_golpe, AttackRules, CasterDeGolpe, DecisaoDeGolpe, GeradorMsvc,
    HabilidadeDeGolpe, PedidoDeGolpe,
};
use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_protocol::payload::TargetDamage;

use super::super::selecao::client_id;
use super::combate_alvos::{
    alvo_mob_valido, alvo_por_mob_id, aplicar_rodada_em_mob, dano_zero, registrar_atingido,
    AbateDeMob,
};
use super::combate_tipos::AlvoAtingido;
use super::mobs::MobsEmCena;
use super::vida::NyerdsSalvo;
use super::{mobs, SessaoEmCena};

/// Contexto imutável de um ataque já validado.
pub(super) struct Golpes<'a> {
    pub(super) sessao: SessionId,
    pub(super) alvos: &'a [i32],
    pub(super) visiveis: &'a HashSet<SessionId>,
    pub(super) posicao: Ponto,
    pub(super) caster: CasterDeGolpe,
    pub(super) habilidade: Option<HabilidadeDeGolpe>,
    pub(super) tempestade: bool,
    pub(super) limite_alvos: usize,
    pub(super) regras: AttackRules,
    pub(super) permite_proc: bool,
}

/// Saída acumulada dos golpes de um pacote de ataque.
pub(super) struct ResultadoDosGolpes {
    pub(super) danos: Vec<TargetDamage>,
    pub(super) acertos: usize,
    pub(super) fora_de_alcance: usize,
    pub(super) fora_da_vista: usize,
    pub(super) mortos: Vec<u16>,
    pub(super) sessoes_mortas: Vec<SessionId>,
    pub(super) abatidos: Vec<AbateDeMob>,
    pub(super) atingidos: Vec<AlvoAtingido>,
    pub(super) nyerds_salvos: Vec<NyerdsSalvo>,
    pub(super) resolveu: bool,
}

/// Resolve cada slot do pacote contra jogador ou mob, acumulando dano e mortes.
pub(super) fn resolver_alvos(
    mapa: &mut HashMap<SessionId, SessaoEmCena>,
    mobs_em_cena: &mut MobsEmCena,
    ctx: &Golpes<'_>,
    rng: &mut GeradorMsvc,
    critico_duplo: &mut u8,
) -> ResultadoDosGolpes {
    let mut danos = Vec::with_capacity(ctx.alvos.len());
    let mut acertos = 0;
    let mut fora_de_alcance = 0;
    let mut fora_da_vista = 0;
    let mut mortos = Vec::new();
    let mut sessoes_mortas = Vec::new();
    let mut abatidos = Vec::new();
    let mut atingidos = Vec::new();
    let mut nyerds_salvos = Vec::new();
    let mut resolveu = false;

    for (indice, &target_id) in ctx.alvos.iter().enumerate() {
        // Tempestade (79): legado copia `Dam[0]` para os slots 1..5.
        let alvo_id = if ctx.tempestade && indice < 6 {
            ctx.alvos[0]
        } else {
            target_id
        };
        let zero = dano_zero(alvo_id);
        if indice >= ctx.limite_alvos {
            danos.push(zero);
            continue;
        }
        if let Some(alvo_sessao) = alvo_por_mob_id(mapa, ctx.sessao, alvo_id) {
            if !ctx.visiveis.contains(&alvo_sessao) {
                fora_da_vista += 1;
                danos.push(zero);
                continue;
            }
            let Some(alvo) = mapa.get(&alvo_sessao) else {
                danos.push(zero);
                continue;
            };
            if alvo.personagem.hp <= 0 {
                danos.push(zero);
                continue;
            }
            let pedido = PedidoDeGolpe {
                regras: ctx.regras,
                atacante: (ctx.posicao.x, ctx.posicao.y),
                alvo: (alvo.posicao.x, alvo.posicao.y),
                vida_alvo: u32::try_from(alvo.personagem.hp).unwrap_or(0),
                caster: ctx.caster,
                alvo_estado: alvo_de_personagem(&alvo.personagem),
                habilidade: ctx.habilidade,
                critico_duplo: *critico_duplo,
                indice_alvo: u16::try_from(indice).unwrap_or(u16::MAX),
                permite_proc_aereo: ctx.permite_proc && indice == 0,
                clima: 0,
            };
            match resolver_golpe(&pedido, rng) {
                DecisaoDeGolpe::ForaDeAlcance => {
                    fora_de_alcance += 1;
                    danos.push(zero);
                }
                DecisaoDeGolpe::Golpe(rodada) => {
                    resolveu = true;
                    *critico_duplo |= rodada.critico_duplo;
                    let mut salvo_por_nyerds = false;
                    if let Some(alvo) = mapa.get_mut(&alvo_sessao) {
                        let antes = alvo.personagem.hp;
                        if rodada.morte {
                            if let Some(salvo) =
                                salvar_por_nyerds(alvo, alvo_sessao, &mut atingidos)
                            {
                                nyerds_salvos.push(salvo);
                                salvo_por_nyerds = true;
                            }
                        }
                        if !salvo_por_nyerds {
                            let vida = i32::try_from(rodada.vida_restante).unwrap_or(i32::MAX);
                            let dano = (antes - vida).max(0);
                            let (hp, req_hp) = aplicar_dano_vida(antes, alvo.req_hp, dano);
                            alvo.personagem.hp = hp;
                            alvo.personagem.current_score.hp = hp;
                            alvo.req_hp = req_hp;
                            if hp != antes {
                                registrar_atingido(
                                    &mut atingidos,
                                    alvo_sessao,
                                    &alvo.personagem,
                                    hp,
                                );
                            }
                        }
                    }
                    if rodada.acertou {
                        acertos += 1;
                    }
                    if rodada.morte && !salvo_por_nyerds {
                        mortos.push(client_id(alvo_sessao));
                        sessoes_mortas.push(alvo_sessao);
                    }
                    danos.push(TargetDamage {
                        target_id: alvo_id,
                        damage: rodada.dano,
                    });
                }
            }
            continue;
        }
        let Some((mob_id, alvo_mob)) = alvo_mob_valido(mobs_em_cena, alvo_id, ctx.posicao) else {
            fora_da_vista += 1;
            danos.push(zero);
            continue;
        };
        let alvo_estado = mobs::alvo_de_mob(alvo_mob);
        let pedido = PedidoDeGolpe {
            regras: ctx.regras,
            atacante: (ctx.posicao.x, ctx.posicao.y),
            alvo: (alvo_mob.posicao.x, alvo_mob.posicao.y),
            vida_alvo: u32::try_from(alvo_mob.hp).unwrap_or(0),
            caster: ctx.caster,
            alvo_estado,
            habilidade: ctx.habilidade,
            critico_duplo: *critico_duplo,
            indice_alvo: u16::try_from(indice).unwrap_or(u16::MAX),
            permite_proc_aereo: ctx.permite_proc && indice == 0,
            clima: 0,
        };
        match resolver_golpe(&pedido, rng) {
            DecisaoDeGolpe::ForaDeAlcance => {
                fora_de_alcance += 1;
                danos.push(zero);
            }
            DecisaoDeGolpe::Golpe(rodada) => {
                resolveu = true;
                *critico_duplo |= rodada.critico_duplo;
                if let Some(abate) =
                    aplicar_rodada_em_mob(mobs_em_cena, mob_id, rodada.vida_restante, rodada.morte)
                {
                    abatidos.push(abate);
                }
                if rodada.acertou {
                    acertos += 1;
                }
                if rodada.morte {
                    mortos.push(mob_id);
                }
                danos.push(TargetDamage {
                    target_id: alvo_id,
                    damage: rodada.dano,
                });
            }
        }
    }
    ResultadoDosGolpes {
        danos,
        acertos,
        fora_de_alcance,
        fora_da_vista,
        mortos,
        sessoes_mortas,
        abatidos,
        atingidos,
        nyerds_salvos,
        resolveu,
    }
}

/// Nyerds (769) em `Equip[13]`: consome uma carga, cura `HP=MaxHp`, mantém a
/// sessão em cena e devolve a mudança de equipamento a persistir. `H` no 7662.
fn salvar_por_nyerds(
    alvo: &mut SessaoEmCena,
    alvo_sessao: SessionId,
    atingidos: &mut Vec<AlvoAtingido>,
) -> Option<NyerdsSalvo> {
    let mudanca = mudanca_do_nyerds(&alvo.personagem.equip)?;
    aplicar_item_de_morte(&mut alvo.personagem.equip, &mudanca);
    let hp = alvo.personagem.hp_max.max(1);
    alvo.personagem.hp = hp;
    alvo.personagem.current_score.hp = hp;
    alvo.req_hp = hp;
    registrar_atingido(atingidos, alvo_sessao, &alvo.personagem, hp);
    let personagem = &alvo.personagem;
    let save = CharacterRewardSave {
        exp_expected: personagem.exp,
        exp_after: personagem.exp,
        level_expected: personagem.level,
        level_after: personagem.level,
        coin_expected: personagem.coin,
        coin_after: personagem.coin,
        items: Vec::new(),
        equip: Some(mudanca.clone()),
        chaos: None,
        bonus_de_nivel: None,
    };
    Some(NyerdsSalvo {
        sessao: alvo_sessao,
        conta: personagem.account_id,
        personagem: personagem.character_id,
        item_depois: mudanca.after_item,
        save,
    })
}
