//! Implementação de [`RepositorioSessao`] do repositório de teste com clientes em cena.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{BauDeConta, ItemBau, PersonagemResumo};
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::StoreError;

use super::super::super::testes_selecao::personagem;
use super::recarga::aplicar_recompensa;
use super::RepoClientes;
use crate::dominio::quest::EstadoDaQuest;
use crate::porta::bau::{MoedaDoBau, MovimentoDoBau};
use crate::porta::quest::AlteracaoDeQuest;
use crate::porta::repositorio_sessao::{RepositorioSessao, TrocaDePersonagem};

fn snapshot(conta: AccountId, sessao: SessionId) -> SessionSnapshot {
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

impl RepositorioSessao for RepoClientes {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        Ok(self
            .por_login(login)
            .map(|cliente| AccountId::novo(cliente.conta)))
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        _grupo: i16,
        _canal: i16,
        _versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        let cliente = self.por_conta(conta).ok_or(StoreError::NotFound)?;
        Ok(snapshot(conta, SessionId::novo(cliente.sessao)))
    }

    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError> {
        match self.por_conta(conta) {
            Some(cliente)
                if cliente.sessao == sessao.get() && cliente.personagem == personagem.get() =>
            {
                Ok(())
            }
            _ => Err(StoreError::VersionConflict),
        }
    }

    fn liberar_sessao(&self, _sessao: SessionId, _motivo: ReleaseReason) -> Result<(), StoreError> {
        Ok(())
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        Ok(self
            .por_sessao(sessao)
            .map(|cliente| snapshot(AccountId::novo(cliente.conta), sessao)))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        let Some(cliente) = self.por_conta(conta) else {
            return Ok(Vec::new());
        };
        if let Some(recarregado) = self.comercio.personagem_recarregado() {
            return Ok(vec![recarregado]);
        }
        if let Some(inicial) = self.iniciais.get(&conta.get()) {
            let mut escolhido = inicial.clone();
            escolhido.account_id = conta;
            if let Some(persistido) = self
                .comercio
                .personagem_persistido(escolhido.character_id.get())
            {
                return Ok(vec![persistido]);
            }
            return Ok(vec![escolhido]);
        }
        let mut escolhido = personagem(3, cliente.nome, cliente.personagem);
        escolhido.account_id = conta;
        escolhido.pos_x = cliente.pos_x;
        escolhido.pos_y = cliente.pos_y;
        if self.divergir {
            let mut listagens = self.listagens.lock().expect("listagens");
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
        if let Some(persistido) = self
            .comercio
            .personagem_persistido(escolhido.character_id.get())
        {
            return Ok(vec![persistido]);
        }
        Ok(vec![escolhido])
    }

    fn salvar_hp(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        hp: i32,
    ) -> Result<(), StoreError> {
        let Some(cliente) = self.por_conta(conta) else {
            return Err(StoreError::NotFound);
        };
        if cliente.sessao != sessao.get() || cliente.personagem != personagem.get() {
            return Err(StoreError::VersionConflict);
        }
        if let Some(erro) = self.comercio.tomar_falha_hp(personagem.get()) {
            return Err(erro);
        }
        if let Some(portao) = &self.portao_hp {
            portao.antes_de_gravar(hp);
        }
        self.hp
            .lock()
            .expect("hp gravado")
            .push((sessao.get(), personagem.get(), hp));
        self.atualizar_personagem(conta, personagem, |item| {
            item.hp = hp;
            item.current_score.hp = hp;
        });
        Ok(())
    }

    fn salvar_mp(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        mp: i32,
    ) -> Result<(), StoreError> {
        let Some(cliente) = self.por_conta(conta) else {
            return Err(StoreError::NotFound);
        };
        if cliente.sessao != sessao.get() || cliente.personagem != personagem.get() {
            return Err(StoreError::VersionConflict);
        }
        self.atualizar_personagem(conta, personagem, |item| {
            item.mp = mp;
            item.current_score.mp = mp;
        });
        Ok(())
    }

    fn salvar_recompensa(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        save: CharacterRewardSave,
    ) -> Result<(), StoreError> {
        let Some(cliente) = self.por_conta(conta) else {
            return Err(StoreError::NotFound);
        };
        if cliente.sessao != sessao.get() || cliente.personagem != personagem.get() {
            return Err(StoreError::VersionConflict);
        }
        if let Some(erro) = self.comercio.falha.lock().expect("falha").take() {
            return Err(erro);
        }
        self.atualizar_personagem(conta, personagem, |item| {
            aplicar_recompensa(item, &save);
        });
        self.comercio.aplicar_recompensa(save)
    }

    fn aplicar_comercio(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        troca: TrocaDePersonagem,
    ) -> Result<(), StoreError> {
        if let Some(erro) = self.comercio.falha.lock().expect("falha").take() {
            return Err(erro);
        }
        self.comercio
            .registros
            .lock()
            .expect("registros")
            .push(troca);
        Ok(())
    }

    fn carregar_bau(&self, _conta: AccountId) -> Result<BauDeConta, StoreError> {
        self.comercio.registro_carregar_bau()
    }

    fn carregar_item_do_bau(
        &self,
        _conta: AccountId,
        slot: u8,
    ) -> Result<Option<ItemBau>, StoreError> {
        self.comercio.registro_carregar_item_bau(slot)
    }

    fn carregar_moeda_do_bau(&self, _conta: AccountId) -> Result<i64, StoreError> {
        self.comercio.registro_carregar_moeda_bau()
    }

    fn aplicar_moeda_do_bau(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        moeda: MoedaDoBau,
    ) -> Result<(), StoreError> {
        self.comercio.aplicar_moeda(moeda)
    }

    fn aplicar_item_do_bau(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        movimento: MovimentoDoBau,
    ) -> Result<(), StoreError> {
        self.comercio.aplicar_item(movimento)
    }

    fn estado_da_quest(&self, _personagem: CharacterId) -> Result<EstadoDaQuest, StoreError> {
        self.comercio.estado_da_quest()
    }

    fn aplicar_quest(
        &self,
        _sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        alteracao: AlteracaoDeQuest,
    ) -> Result<(), StoreError> {
        self.comercio.aplicar_quest(alteracao)
    }
}
