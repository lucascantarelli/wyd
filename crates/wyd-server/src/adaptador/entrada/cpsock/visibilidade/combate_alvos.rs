//! Alvos de mob no ataque: resolução, morte e remoção para observadores.

use std::collections::HashMap;

use wyd_core::dominio::combate::HabilidadeDeGolpe;
use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{RemoveMob, TargetDamage};

use crate::dominio::renascimento::TipoDeMorte;

use super::combate_tipos::AlvoAtingido;
use super::entrega::Aviso;
use super::fila::Quadro;
use super::mobs::{MobEmCena, MobsEmCena};
use crate::dominio::visibilidade::na_vista;

/// Mob abatido por um golpe; guarda a cópia usada na recompensa.
pub(super) struct AbateDeMob {
    pub(super) mob_id: u16,
    pub(super) mob: MobEmCena,
}

/// Valida o mob pelo id, vida e vista do atacante e devolve o empréstimo para o golpe.
pub(super) fn alvo_mob_valido(
    mobs: &MobsEmCena,
    target_id: i32,
    posicao: Ponto,
) -> Option<(u16, &MobEmCena)> {
    let mob_id = u16::try_from(target_id).ok()?;
    let mob = mobs.obter(mob_id)?;
    (mob.vivo && mob.hp > 0 && na_vista(posicao, mob.posicao)).then_some((mob_id, mob))
}

/// `TargetDamage` zerado que preserva o id do alvo no slot da resposta.
pub(super) fn dano_zero(target_id: i32) -> TargetDamage {
    TargetDamage {
        target_id,
        ..TargetDamage::default()
    }
}

/// Guarda o HP final do alvo uma única vez no pacote, mesmo com slot repetido.
pub(super) fn registrar_atingido(
    atingidos: &mut Vec<AlvoAtingido>,
    sessao: SessionId,
    personagem: &PersonagemResumo,
    hp: i32,
) {
    let novo = AlvoAtingido {
        sessao,
        conta: personagem.account_id,
        personagem: personagem.character_id,
        hp,
    };
    if let Some(anterior) = atingidos.iter_mut().find(|item| item.sessao == sessao) {
        *anterior = novo;
    } else {
        atingidos.push(novo);
    }
}

/// Aplica custo de MP e efeitos de HP das skills 22/30 no atacante.
pub(super) fn aplicar_efeitos_de_skill(
    personagem: &mut PersonagemResumo,
    habilidade: Option<HabilidadeDeGolpe>,
    custo_mp: i32,
) {
    let Some(hab) = habilidade else {
        return;
    };
    if hab.indice == 22 {
        personagem.mp = 0;
        personagem.current_score.mp = 0;
    } else {
        let novo_mp = (personagem.mp - custo_mp).max(0);
        personagem.mp = novo_mp;
        personagem.current_score.mp = novo_mp;
    }
    if hab.indice == 30 {
        let novo_hp = personagem.hp / 6 + 1;
        personagem.hp = novo_hp;
        personagem.current_score.hp = novo_hp;
    }
}

/// Envia `RemoveMob::DEATH` aos jogadores com o alvo morto na vista, guarda o corpo em `mortos`
/// com a fila do próprio morto (o ack sai depois de `SaveCharacterHp(0)`) e remove a sessão da cena.
pub(super) fn anunciar_mortes_de_jogadores(
    mapa: &mut HashMap<SessionId, super::SessaoEmCena>,
    mortos: &mut HashMap<SessionId, super::renascimento::Morto>,
    sessao: SessionId,
    sessoes_mortas: &[SessionId],
    morto_em: i64,
) -> Vec<Aviso> {
    let mut avisos = Vec::new();
    for &morta in sessoes_mortas {
        let id = super::super::selecao::client_id(morta);
        let removido = mapa.remove(&morta);
        if let Some(morto) = removido {
            let cp_penalidade = morto.personagem.cp;
            mortos.insert(
                morta,
                super::renascimento::Morto {
                    tipo_morte: TipoDeMorte::de(morto.posicao, true),
                    personagem: morto.personagem,
                    escritor: morto.escritor,
                    ack: Some(morto.fila),
                    hp0: super::renascimento::hp0_pendente(),
                    morto_em,
                    cp_penalidade,
                },
            );
        }
        let mut remocoes = 0usize;
        for (outra, item) in mapa.iter_mut() {
            if !item.visiveis.remove(&morta) || *outra == sessao {
                continue;
            }
            item.fila.enviar(vec![Quadro::Remover {
                id,
                tipo: RemoveMob::DEATH,
            }]);
            remocoes += 1;
        }
        if remocoes > 0 {
            avisos.push(Aviso::info(format!(
                "result=visibilidade_morte sessao={} remocoes={remocoes}",
                morta.get()
            )));
        }
    }
    avisos
}

/// Localiza a sessão de jogador pelo `client_id` do alvo.
pub(super) fn alvo_por_mob_id(
    mapa: &HashMap<SessionId, super::SessaoEmCena>,
    sessao: SessionId,
    target_id: i32,
) -> Option<SessionId> {
    match u16::try_from(target_id).ok()? {
        id if id == super::super::selecao::client_id(sessao) => None,
        id => mapa
            .keys()
            .copied()
            .find(|outra| super::super::selecao::client_id(*outra) == id),
    }
}

/// Aplica o resultado do golpe no mob e devolve o abate quando ele morreu.
pub(super) fn aplicar_rodada_em_mob(
    mobs: &mut MobsEmCena,
    mob_id: u16,
    vida_restante: u32,
    morte: bool,
) -> Option<AbateDeMob> {
    let mob = mobs.obter_mut(mob_id)?;
    mob.hp = i32::try_from(vida_restante).unwrap_or(i32::MAX).max(0);
    if !morte {
        return None;
    }
    mob.vivo = false;
    Some(AbateDeMob {
        mob_id,
        mob: mob.clone(),
    })
}

/// Envia `RemoveMob::DEATH` aos demais jogadores com o mob abatido na vista.
pub(super) fn anunciar_mortes_de_mobs(
    mapa: &mut HashMap<SessionId, super::SessaoEmCena>,
    sessao: SessionId,
    abatidos: &[AbateDeMob],
) -> Vec<Aviso> {
    let mut avisos = Vec::new();
    for abate in abatidos {
        let mut remocoes = 0usize;
        for (outra, item) in mapa.iter_mut() {
            if *outra == sessao || !na_vista(item.posicao, abate.mob.posicao) {
                continue;
            }
            item.fila.enviar(vec![Quadro::Remover {
                id: abate.mob_id,
                tipo: RemoveMob::DEATH,
            }]);
            remocoes += 1;
        }
        if remocoes > 0 {
            avisos.push(Aviso::info(format!(
                "result=visibilidade_morte_mob sessao={} mob={} remocoes={remocoes}",
                sessao.get(),
                abate.mob_id
            )));
        }
    }
    avisos
}
