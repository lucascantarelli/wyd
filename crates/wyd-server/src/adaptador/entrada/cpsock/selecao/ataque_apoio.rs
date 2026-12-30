//! Apoio do handler de ataque: persistência do chaos, ack de morte, recusa e
//! respostas da recompensa no level-up.

use wyd_core::modelo::id::{AccountId, SessionId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_core::porta::core_repository::StoreError;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessoesDoCanal};

use super::super::conexao::Escritor;
use super::super::item_wire::item_bytes;
use super::super::resposta;
use super::super::resposta_comercio;
use super::super::resposta_motion;
use super::super::resposta_score;
use super::super::servidor::log;
use super::super::visibilidade::{CentralDeCena, RelatoDeAtaque};
use super::super::Erro;

const PRIMEIRO_SLOT_MOCHILA: usize = 16;

pub(super) fn u16_coordenada(valor: i32) -> u16 {
    u16::try_from(valor.clamp(0, i32::from(u16::MAX))).unwrap_or(0)
}

/// Dados da recompensa visível do abate.
pub(super) struct RecompensaVisivel<'a> {
    pub(super) escritor: &'a Escritor,
    pub(super) key_word: u8,
    pub(super) sessao: SessionId,
    pub(super) sessao_id: u16,
    pub(super) resumo: &'a PersonagemResumo,
    pub(super) save: &'a CharacterRewardSave,
    pub(super) itens_nivel: &'a [(u8, ItemResumo)],
    pub(super) cena: &'a CentralDeCena,
}

/// Responde a recompensa visível do abate: no level-up envia `UpdateScore`,
/// `Motion(14,3)` e `CreateMob` normal do próprio personagem antes do
/// `UpdateEtc` e dos `SendItem` dos drops; o `CreateMob` também é multicast aos
/// observadores com a sessão na vista.
pub(super) fn responder_recompensa(dados: RecompensaVisivel<'_>) -> Result<(), Erro> {
    let RecompensaVisivel {
        escritor,
        key_word,
        sessao,
        sessao_id,
        resumo,
        save,
        itens_nivel,
        cena,
    } = dados;
    let visivel = save.level_after != save.level_expected
        || save.exp_after != save.exp_expected
        || save.coin_after != save.coin_expected
        || !save.items.is_empty();
    if !visivel {
        return Ok(());
    }
    if save.level_after > save.level_expected {
        resposta_score::responder_update_score(escritor, key_word, sessao_id, resumo)?;
        resposta_motion::responder_motion_level_up(escritor, key_word, sessao_id)?;
        let mob = cena.create_mob_normal(sessao, resumo)?;
        resposta::responder_create_mob(escritor, key_word, &mob)?;
        cena.multicast_create_mob_level_up(sessao, &mob);
    }
    resposta_comercio::responder_update_etc(escritor, key_word, sessao_id, resumo)?;
    for mudanca in &save.items {
        if let Some(item) = mudanca.after_item {
            resposta_comercio::responder_send_item_carry(
                escritor,
                key_word,
                sessao_id,
                i16::from(mudanca.slot),
                item,
                resumo.class,
            )?;
        }
    }
    for (slot, item) in itens_nivel {
        resposta_comercio::responder_send_item_carry(
            escritor,
            key_word,
            sessao_id,
            i16::from(*slot),
            *item,
            resumo.class,
        )?;
    }
    Ok(())
}

/// Recarrega o personagem após o save de level-up, alinha a cena ao inventário gravado e devolve os
/// itens novos da mochila (prêmios de nível) para o `SendItem`.
pub(super) fn sincronizar_premios_de_nivel(
    sessoes: &SessoesDoCanal,
    cena: &CentralDeCena,
    sessao: SessionId,
    conta: AccountId,
    resumo: &PersonagemResumo,
    save: &CharacterRewardSave,
) -> Vec<(u8, ItemResumo)> {
    if save.level_after <= save.level_expected {
        return Vec::new();
    }
    match sessoes.recarregar_personagem(conta, resumo.character_id) {
        Ok(Some(fresco)) => {
            let mut antes = resumo.carry;
            for mudanca in &save.items {
                if let Some(slot) = antes.get_mut(usize::from(mudanca.slot)) {
                    *slot = mudanca.after_item.unwrap_or(ItemResumo::VAZIO);
                }
            }
            let novos = itens_novos_na_mochila(&antes, &fresco.carry);
            cena.sincronizar_inventario(sessao, &fresco);
            novos
        }
        Ok(None) => Vec::new(),
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=ataque_recompensa_recarga_recusada sessao={} personagem={} erro={erro}",
                    sessao.get(),
                    resumo.character_id.get()
                ),
            );
            Vec::new()
        }
    }
}

/// Itens novos na mochila depois da recarga do save, no índice relativo do carry (`0..=63`).
pub(super) fn itens_novos_na_mochila(
    antes: &[ItemResumo; 64],
    depois: &[ItemResumo; 64],
) -> Vec<(u8, ItemResumo)> {
    let mut novos = Vec::new();
    for (indice, (antigo, novo)) in antes.iter().zip(depois.iter()).enumerate() {
        if antigo != novo && novo.index != 0 {
            if let Ok(slot) = u8::try_from(indice) {
                novos.push((slot, *novo));
            }
        }
    }
    novos
}

/// Sincroniza os prêmios de nível de um membro da equipe e enfileira o `SendItem` na sessão dele.
pub(super) fn enfileirar_premios_de_nivel(
    sessoes: &SessoesDoCanal,
    cena: &CentralDeCena,
    sessao: SessionId,
    conta: AccountId,
    resumo: &PersonagemResumo,
    save: &CharacterRewardSave,
) {
    for (slot, item) in sincronizar_premios_de_nivel(sessoes, cena, sessao, conta, resumo, save) {
        let slot_banco = PRIMEIRO_SLOT_MOCHILA + usize::from(slot);
        let bytes = item_bytes(item, slot_banco, resumo.class);
        cena.enfileirar_send_item(sessao, 1, u16::from(slot), bytes);
    }
}

/// Persiste as recompensas dos demais membros da equipe e enfileira os prêmios de nível deles.
pub(super) fn persistir_recompensas_de_equipe(
    sessoes: &SessoesDoCanal,
    cena: &CentralDeCena,
    sessao: SessionId,
    relato: &RelatoDeAtaque,
) -> Option<ErroSessaoPersistida> {
    for membro in &relato.recompensas_de_equipe {
        match sessoes.persistir_recompensa(
            membro.sessao,
            membro.conta,
            membro.personagem,
            &membro.save,
        ) {
            Ok(()) => {
                if let Some(resumo) = cena.personagem_da_sessao(membro.sessao) {
                    enfileirar_premios_de_nivel(
                        sessoes,
                        cena,
                        membro.sessao,
                        membro.conta,
                        &resumo,
                        &membro.save,
                    );
                }
            }
            Err(erro) => {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=ataque_recompensa_equipe_recusada sessao={} membro_sessao={} personagem={} erro={erro}",
                        sessao.get(),
                        membro.sessao.get(),
                        membro.personagem.get()
                    ),
                );
                if matches!(
                    erro,
                    ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
                ) {
                    return Some(erro);
                }
            }
        }
    }
    None
}

pub(super) fn resposta_recusada(sessao: SessionId, motivo: &'static str) {
    log(
        "warn",
        "login",
        &format!(
            "result=ataque_recusado sessao={} motivo={motivo}",
            sessao.get()
        ),
    );
}

/// Grava o chaos das vítimas jogadoras e libera o ack de morte só depois do
/// HP 0 e do chaos persistidos. Devolve o primeiro erro incerto, se houver.
pub(super) fn persistir_chaos_e_acks(
    sessoes: &SessoesDoCanal,
    cena: &CentralDeCena,
    sessao: SessionId,
    relato: &RelatoDeAtaque,
) -> Option<ErroSessaoPersistida> {
    let mut incerto = None;
    for alvo in &relato.chaos_vitimas {
        let Some(save) = alvo.save.as_ref() else {
            continue;
        };
        if let Err(erro) =
            sessoes.persistir_recompensa(alvo.sessao, alvo.conta, alvo.personagem, save)
        {
            log(
                "warn",
                "login",
                &format!(
                    "result=ataque_chaos_recusado sessao={} alvo_sessao={} personagem={} erro={erro}",
                    sessao.get(),
                    alvo.sessao.get(),
                    alvo.personagem.get()
                ),
            );
            if matches!(
                erro,
                ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
            ) && incerto.is_none()
            {
                incerto = Some(erro);
            }
        }
    }
    for alvo in &relato.atingidos {
        if alvo.hp <= 0 {
            cena.enviar_ack_de_morte(alvo.sessao);
        }
    }
    incerto
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn item_novo_da_mochila_usa_indice_relativo_do_carry() {
        let antes = [ItemResumo::VAZIO; 64];
        let mut depois = antes;
        depois[0] = ItemResumo {
            index: 1147,
            qty: 1,
            ..ItemResumo::VAZIO
        };
        depois[63] = ItemResumo {
            index: 854,
            qty: 1,
            ..ItemResumo::VAZIO
        };
        let novos = itens_novos_na_mochila(&antes, &depois);
        assert_eq!(novos.len(), 2);
        assert_eq!((novos[0].0, novos[0].1.index), (0, 1147));
        assert_eq!((novos[1].0, novos[1].1.index), (63, 854));
    }

    #[test]
    fn mochila_sem_mudanca_nao_gera_item() {
        let antes = [ItemResumo::VAZIO; 64];
        assert!(itens_novos_na_mochila(&antes, &antes).is_empty());
    }
}
