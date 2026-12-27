//! Casos de uso do baú da conta ligados ao [super::SessaoPostgres].

use wyd_core::modelo::bau::{CargoCoinSave, CargoItemMove, LocalDeItem as LocalCore, LugarDeItem};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::StoreError;

use super::SessaoPostgres;
use crate::porta::bau::{LocalDeItem, MoedaDoBau, MovimentoDoBau};

fn local(local: LocalDeItem) -> LocalCore {
    match local {
        LocalDeItem::Equipamento { slot } => LocalCore {
            lugar: LugarDeItem::Equip,
            slot,
        },
        LocalDeItem::Mochila { slot } => LocalCore {
            lugar: LugarDeItem::Carry,
            slot,
        },
        LocalDeItem::Bau { slot } => LocalCore {
            lugar: LugarDeItem::Cargo,
            slot,
        },
    }
}

pub(super) fn aplicar_moeda(
    banco: &SessaoPostgres,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    moeda: MoedaDoBau,
) -> Result<(), StoreError> {
    let save = CargoCoinSave {
        coin_expected: moeda.moeda_personagem_esperada,
        coin_after: moeda.moeda_personagem_resultante,
        vault_coin_expected: moeda.moeda_bau_esperada,
        vault_coin_after: moeda.moeda_bau_resultante,
    };
    banco.em_contexto(|| {
        let mut repositorio = banco.core();
        wyd_core::aplicacao::bau::salvar_moeda_do_bau(
            &mut repositorio,
            sessao,
            conta,
            personagem,
            save,
        )
        .map(|_| ())
    })
}

pub(super) fn aplicar_item(
    banco: &SessaoPostgres,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
    movimento: MovimentoDoBau,
) -> Result<(), StoreError> {
    let mov = CargoItemMove {
        origem: local(movimento.origem),
        destino: local(movimento.destino),
        origem_esperada: movimento.origem_esperada,
        origem_resultante: movimento.origem_resultante,
        destino_esperado: movimento.destino_esperado,
        destino_resultante: movimento.destino_resultante,
    };
    banco.em_contexto(|| {
        let mut repositorio = banco.core();
        wyd_core::aplicacao::bau::salvar_item_do_bau(
            &mut repositorio,
            sessao,
            conta,
            personagem,
            mov,
        )
        .map(|_| ())
    })
}
