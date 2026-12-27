//! Decisão das etapas 1–4 da quest do Campo de Treinamento.

use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::sorteio::Sorteio;

use super::super::npc::{texto_de_aviso, Aviso, ErroNpc};
use super::dialogo;
use super::{
    AcaoDeQuest, EstadoDaQuest, Estagio, LugarDoItem, MudancaDeItem, CAIXA_DE_CURA,
    CAIXA_QUANTIDADE, CHAVES, NIVEL_LIMITE, RECOMPENSAS_CHEFE, REFINO_ETAPA_3, SLOTS_MOCHILA,
};

fn primeiro_slot_com(carry: &[ItemResumo; 64], indice: i16) -> Option<usize> {
    (0..SLOTS_MOCHILA).find(|slot| carry[*slot].index == indice)
}

fn primeiro_slot_livre(carry: &[ItemResumo; 64]) -> Option<usize> {
    (0..SLOTS_MOCHILA).find(|slot| carry[*slot].index == 0)
}

fn item_de_mochila(slot: u8, esperado: Option<ItemResumo>, item: ItemResumo) -> MudancaDeItem {
    MudancaDeItem {
        lugar: LugarDoItem::Mochila,
        slot,
        esperado,
        resultado: Some(item),
    }
}

fn limpar_mochila(slot: u8, item: ItemResumo) -> MudancaDeItem {
    MudancaDeItem {
        lugar: LugarDoItem::Mochila,
        slot,
        esperado: Some(item),
        resultado: None,
    }
}

fn caixa_de_cura() -> ItemResumo {
    ItemResumo {
        index: CAIXA_DE_CURA,
        qty: CAIXA_QUANTIDADE,
        ..ItemResumo::VAZIO
    }
}

fn recompensa_do_chefe(sorteio: &mut Sorteio) -> ItemResumo {
    let escolha = usize::try_from(sorteio.proximo() % 3).unwrap_or(0);
    let index = RECOMPENSAS_CHEFE
        .iter()
        .copied()
        .nth(escolha)
        .unwrap_or(CAIXA_DE_CURA);
    let qty = if index == CAIXA_DE_CURA {
        CAIXA_QUANTIDADE
    } else {
        1
    };
    ItemResumo {
        index,
        qty,
        ..ItemResumo::VAZIO
    }
}

fn mudancas_da_etapa_3(personagem: &PersonagemResumo) -> Vec<MudancaDeItem> {
    if personagem.equip[6].index <= 0 {
        return Vec::new();
    }
    let mut mudancas = Vec::new();
    for (slot, atual) in personagem.equip.iter().enumerate().take(8).skip(1) {
        let atual = *atual;
        if atual.index <= 0 {
            continue;
        }
        let novo = ItemResumo {
            refine: REFINO_ETAPA_3,
            gem_effect: 0,
            gem_value: 0,
            ..atual
        };
        if novo != atual {
            mudancas.push(MudancaDeItem {
                lugar: LugarDoItem::Equipamento,
                slot: u8::try_from(slot).unwrap_or(0),
                esperado: Some(atual),
                resultado: Some(novo),
            });
        }
    }
    mudancas
}

fn recompensa_na_mochila(
    personagem: &PersonagemResumo,
    item: ItemResumo,
) -> (Vec<MudancaDeItem>, bool) {
    if let Some(slot) = primeiro_slot_livre(&personagem.carry) {
        let slot = u8::try_from(slot).unwrap_or(0);
        (vec![item_de_mochila(slot, None, item)], false)
    } else {
        (Vec::new(), true)
    }
}

fn concluir(
    estagio: Estagio,
    progresso_novo: super::Progresso,
    sem_espaco: bool,
    mudancas: Vec<MudancaDeItem>,
) -> Result<AcaoDeQuest, ErroNpc> {
    Ok(AcaoDeQuest::Concluir {
        estagio,
        progresso_novo,
        fala: dialogo::completa(estagio)?,
        recompensa: dialogo::recompensa(estagio)?,
        sem_espaco,
        mudancas,
    })
}

/// Decide a interação de quest com o NPC para o estado atual do personagem.
///
/// # Errors
///
/// Devolve [`ErroNpc::DialogoInvalido`] se o asset de diálogo não carrega.
pub fn decidir_quest(
    estagio: Estagio,
    personagem: &PersonagemResumo,
    estado: EstadoDaQuest,
    sorteio: &mut Sorteio,
) -> Result<AcaoDeQuest, ErroNpc> {
    let numero = estagio.numero();
    if !estado.mortal || personagem.level >= NIVEL_LIMITE || estado.progresso.etapas() + 1 != numero
    {
        return Ok(AcaoDeQuest::Fala(dialogo::ja(estagio)?));
    }
    let chave = CHAVES[usize::from(numero - 1)];
    let Some(slot_chave) = primeiro_slot_com(&personagem.carry, chave) else {
        return Ok(AcaoDeQuest::Fala(dialogo::sem_chave(estagio)?));
    };
    let Some(progresso_novo) = super::Progresso::de_etapas(numero) else {
        return Ok(AcaoDeQuest::Fala(dialogo::ja(estagio)?));
    };
    match estagio {
        Estagio::Um => {
            let _ = texto_de_aviso(Aviso::SemEspaco)?;
            let (mudancas, sem_espaco) = recompensa_na_mochila(personagem, caixa_de_cura());
            concluir(estagio, progresso_novo, sem_espaco, mudancas)
        }
        Estagio::Dois => concluir(estagio, progresso_novo, false, Vec::new()),
        Estagio::Tres => concluir(
            estagio,
            progresso_novo,
            false,
            mudancas_da_etapa_3(personagem),
        ),
        Estagio::Quatro => {
            let chave_item = personagem.carry[slot_chave];
            let slot_chave = u8::try_from(slot_chave).unwrap_or(0);
            let mut carry = personagem.carry;
            carry[usize::from(slot_chave)] = ItemResumo::VAZIO;
            let item = recompensa_do_chefe(sorteio);
            // O emblema libera o próprio slot; a recompensa sempre cabe.
            let livre =
                u8::try_from(primeiro_slot_livre(&carry).unwrap_or(usize::from(slot_chave)))
                    .unwrap_or(slot_chave);
            let mudancas = if livre == slot_chave {
                vec![item_de_mochila(livre, Some(chave_item), item)]
            } else {
                vec![
                    limpar_mochila(slot_chave, chave_item),
                    item_de_mochila(livre, None, item),
                ]
            };
            concluir(estagio, progresso_novo, false, mudancas)
        }
    }
}
