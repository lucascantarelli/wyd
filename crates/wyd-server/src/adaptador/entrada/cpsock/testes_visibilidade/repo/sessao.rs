//! Implementação de [`RepositorioSessao`] do repositório de teste com clientes em cena.

use wyd_core::dominio::arch::{ConsumoDeArch, CriacaoDeArchGravada, EstadoDeArch, QuestArch};
use wyd_core::modelo::bonus::AlteracaoDeBonus;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{BauDeConta, ItemBau, PersonagemResumo};
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::modelo::skill::AlteracaoDeSkill;
use wyd_core::porta::core_repository::StoreError;

use super::recarga::{aplicar_premio_de_nivel, aplicar_recompensa};
use super::sessao_apoio::{listar_personagens, sessao_confere, snapshot};
use super::RepoClientes;
use crate::dominio::personagem::NovoPersonagem;
use crate::dominio::quest::EstadoDaQuest;
use crate::dominio::skill_master::DadosDeSkillMaster;
use crate::porta::bau::{MoedaDoBau, MovimentoDoBau};
use crate::porta::quest::AlteracaoDeQuest;
use crate::porta::repositorio_sessao::{RepositorioSessao, TrocaDePersonagem};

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
        Ok(self.por_sessao(sessao).map(|cliente| {
            let mut sessao = snapshot(AccountId::novo(cliente.conta), sessao);
            sessao.character_id = Some(CharacterId::novo(cliente.personagem));
            sessao
        }))
    }

    fn carregar_personagem(
        &self,
        _personagem: CharacterId,
        _conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        Ok(None)
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        listar_personagens(self, conta)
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
        let premio = self.comercio.premio_de_nivel();
        self.atualizar_personagem(conta, personagem, |item| {
            aplicar_recompensa(item, &save);
            if save.level_after > save.level_expected {
                if let Some(premio) = premio {
                    aplicar_premio_de_nivel(item, premio);
                }
            }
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

    fn estado_de_arch(&self, personagem: CharacterId) -> Result<Option<EstadoDeArch>, StoreError> {
        if !self
            .clientes
            .iter()
            .any(|cliente| cliente.personagem == personagem.get())
        {
            return Ok(None);
        }
        self.comercio.estado_de_arch()
    }

    fn concluir_quest_arch(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        quest: QuestArch,
    ) -> Result<Vec<ConsumoDeArch>, StoreError> {
        if !sessao_confere(self, sessao, conta, personagem) {
            return Err(StoreError::VersionConflict);
        }
        self.comercio.concluir_quest_arch(quest)
    }

    fn criar_arch(
        &self,
        sessao: SessionId,
        conta: AccountId,
        mortal: CharacterId,
        novo: NovoPersonagem,
    ) -> Result<CriacaoDeArchGravada, StoreError> {
        if !sessao_confere(self, sessao, conta, mortal) {
            return Err(StoreError::VersionConflict);
        }
        self.comercio.criar_arch(novo)
    }

    fn aplicar_bonus(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: AlteracaoDeBonus,
    ) -> Result<(), StoreError> {
        self.gravar_bonus(sessao, conta, personagem, &alteracao)
    }
    fn dados_de_skill_master(&self, detail: i16) -> Result<Option<DadosDeSkillMaster>, StoreError> {
        self.comercio.dados_de_skill_master(detail)
    }
    fn aplicar_skill(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: AlteracaoDeSkill,
    ) -> Result<(), StoreError> {
        self.gravar_skill(sessao, conta, personagem, &alteracao)
    }
}
