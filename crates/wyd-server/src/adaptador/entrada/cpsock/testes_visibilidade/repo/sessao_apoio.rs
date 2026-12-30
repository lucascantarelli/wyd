//! Apoio do dublê de sessão: snapshot, validação e listagem de personagens.

use wyd_core::dominio::personagem::Classe;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::SessionSnapshot;
use wyd_core::porta::core_repository::StoreError;

use super::super::super::testes_selecao::personagem;
use super::RepoClientes;

pub(super) fn snapshot(conta: AccountId, sessao: SessionId) -> SessionSnapshot {
    SessionSnapshot {
        session_id: sessao,
        account_id: conta,
        character_id: None,
        group_id: 1,
        channel: 1,
        client_version: 7662,
        opened_at_ms: 1,
        released_at_ms: None,
        released_reason: None,
    }
}

pub(super) fn sessao_confere(
    repo: &RepoClientes,
    sessao: SessionId,
    conta: AccountId,
    personagem: CharacterId,
) -> bool {
    repo.por_sessao(sessao).is_some_and(|cliente| {
        cliente.conta == conta.get() && cliente.personagem == personagem.get()
    })
}

pub(super) fn listar_personagens(
    repo: &RepoClientes,
    conta: AccountId,
) -> Result<Vec<PersonagemResumo>, StoreError> {
    let Some(cliente) = repo.por_conta(conta) else {
        return Ok(Vec::new());
    };
    if let Some(recarregado) = repo.comercio.personagem_recarregado() {
        return Ok(com_arch(repo, vec![recarregado]));
    }
    if let Some(inicial) = repo.iniciais.get(&conta.get()) {
        let mut escolhido = inicial.clone();
        escolhido.account_id = conta;
        if let Some(persistido) = repo
            .comercio
            .personagem_persistido(escolhido.character_id.get())
        {
            return Ok(com_arch(repo, vec![persistido]));
        }
        return Ok(com_arch(repo, vec![escolhido]));
    }
    let mut escolhido = personagem(3, cliente.nome, cliente.personagem);
    escolhido.account_id = conta;
    escolhido.pos_x = cliente.pos_x;
    escolhido.pos_y = cliente.pos_y;
    if repo.divergir {
        let mut listagens = repo.listagens.lock().expect("listagens");
        let contagem = listagens.entry(conta.get()).or_insert(0);
        *contagem += 1;
        if *contagem == 1 {
            escolhido.name = format!("{}V", cliente.nome);
            escolhido.level = 1;
            escolhido.exp = 0;
            escolhido.coin = 0;
            escolhido.hp = 1;
            escolhido.mp = 1;
            escolhido.hp_max = 1;
            escolhido.mp_max = 1;
            escolhido.current_score.level = 1;
            escolhido.current_score.hp = 1;
            escolhido.current_score.max_hp = 1;
            escolhido.equip[0].index = 0;
            escolhido.equip[1].index = 0;
            escolhido.pos_x = 100;
            escolhido.pos_y = 100;
        }
    }
    if let Some(persistido) = repo
        .comercio
        .personagem_persistido(escolhido.character_id.get())
    {
        return Ok(com_arch(repo, vec![persistido]));
    }
    Ok(com_arch(repo, vec![escolhido]))
}

fn com_arch(repo: &RepoClientes, mut lista: Vec<PersonagemResumo>) -> Vec<PersonagemResumo> {
    let Some(novo) = repo.comercio.arch_criado() else {
        return lista;
    };
    let Some(mortal) = lista.first().cloned() else {
        return lista;
    };
    let mut arch = mortal;
    arch.character_id = CharacterId::novo(99);
    arch.slot = novo.slot;
    arch.name = novo.nome;
    arch.level = 1;
    arch.exp = 0;
    arch.class = match novo.classe {
        Classe::TransKnight => 0,
        Classe::Foema => 1,
        Classe::BeastMaster => 2,
        Classe::Huntress => 3,
    };
    lista.push(arch);
    lista
}
