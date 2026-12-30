//! Implementação da porta [`RepositorioSessao`] sobre [`super::SessaoPostgres`].

use wyd_core::dominio::arch::{ConsumoDeArch, CriacaoDeArchGravada, EstadoDeArch, QuestArch};
use wyd_core::modelo::gm::GmAjuste;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{BauDeConta, ItemBau, PersonagemResumo};
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};

use super::bau;
use super::{gm, personagem, quest, troca, SessaoPostgres};
use crate::dominio::canal_regras::{ConfiguracaoDoCanal, EstadoDoCanal, PapelDoCanal};
use crate::dominio::conversa::AtributosDeChat;
use crate::dominio::personagem::NovoPersonagem;
use crate::dominio::quest::EstadoDaQuest;
use crate::porta::bau::{MoedaDoBau, MovimentoDoBau};
use crate::porta::quest::AlteracaoDeQuest;
use crate::porta::repositorio_sessao::{RepositorioSessao, TrocaDePersonagem};

impl RepositorioSessao for SessaoPostgres {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        self.em_contexto(|| self.core().conta_por_login(login))
    }
    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::sessao::abrir_sessao(
                &mut repositorio,
                conta,
                grupo,
                canal,
                versao_cliente,
            )
            .map(|recibo| recibo.estado_final)
        })
    }
    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::sessao::selecionar_personagem(
                &mut repositorio,
                sessao,
                conta,
                personagem,
            )
            .map(|_| ())
        })
    }
    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::sessao::liberar_sessao(&mut repositorio, sessao, motivo)
                .map(|_| ())
        })
    }
    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        self.em_contexto(|| self.core().load_session(sessao))
    }
    fn carregar_personagem(
        &self,
        personagem: CharacterId,
        conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        self.em_contexto(|| self.core().load_character(personagem, conta))
    }
    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        self.em_contexto(|| self.core().listar_personagens(conta))
    }
    fn carregar_bau(&self, conta: AccountId) -> Result<BauDeConta, StoreError> {
        self.em_contexto(|| self.core().bau_da_conta(conta))
    }
    fn carregar_item_do_bau(
        &self,
        conta: AccountId,
        slot: u8,
    ) -> Result<Option<ItemBau>, StoreError> {
        self.em_contexto(|| self.core().item_do_bau(conta, slot))
    }
    fn carregar_moeda_do_bau(&self, conta: AccountId) -> Result<i64, StoreError> {
        self.em_contexto(|| self.core().moeda_do_bau(conta))
    }
    fn criar_personagem(
        &self,
        conta: AccountId,
        novo: NovoPersonagem,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        let banco = personagem::banco_de(&novo);
        self.em_contexto(|| self.core().criar_personagem(conta, &banco))
    }
    fn estado_de_arch(&self, personagem: CharacterId) -> Result<Option<EstadoDeArch>, StoreError> {
        self.em_contexto(|| self.core().estado_de_arch(personagem))
    }
    fn concluir_quest_arch(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        quest: QuestArch,
    ) -> Result<Vec<ConsumoDeArch>, StoreError> {
        self.em_contexto(|| {
            self.core()
                .concluir_quest_arch(sessao, conta, personagem, quest)
        })
    }
    fn criar_arch(
        &self,
        sessao: SessionId,
        conta: AccountId,
        mortal: CharacterId,
        novo: NovoPersonagem,
    ) -> Result<CriacaoDeArchGravada, StoreError> {
        let banco = personagem::banco_de_arch(&novo);
        self.em_contexto(|| self.core().criar_arch(sessao, conta, mortal, &banco))
    }
    fn excluir_personagem(
        &self,
        conta: AccountId,
        slot: i16,
        nome: &str,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        self.em_contexto(|| self.core().excluir_personagem(conta, slot, nome))
    }
    fn abrir_sessao_com_troca(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
        digest: [u8; 32],
        expira_em: i64,
    ) -> Result<SessionSnapshot, StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::sessao::abrir_sessao_com_troca(
                &mut repositorio,
                conta,
                grupo,
                canal,
                versao_cliente,
                digest,
                expira_em,
            )
            .map(|recibo| recibo.estado_final)
        })
    }
    fn atributos_de_chat(
        &self,
        personagem: CharacterId,
        conta: AccountId,
    ) -> Result<AtributosDeChat, StoreError> {
        let lidos = self.em_contexto(|| self.core().atributos_de_chat(personagem, conta))?;
        let padrao = AtributosDeChat::padrao();
        Ok(lidos.map_or(padrao, |banco| AtributosDeChat {
            party: None,
            guilda: banco.guilda.and_then(|id| u64::try_from(id).ok()),
            staff: banco.staff,
        }))
    }
    fn aplicar_troca_entre_jogadores(
        &self,
        troca: wyd_core::modelo::troca::TrocaEntrePersonagens,
    ) -> Result<(), StoreError> {
        self.em_contexto(|| self.core().aplicar_troca_entre_jogadores(troca))
    }
    fn aplicar_comercio(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        troca: TrocaDePersonagem,
    ) -> Result<(), StoreError> {
        troca::aplicar(self, sessao, conta, personagem, troca)
    }
    fn aplicar_moeda_do_bau(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        moeda: MoedaDoBau,
    ) -> Result<(), StoreError> {
        bau::aplicar_moeda(self, sessao, conta, personagem, moeda)
    }
    fn aplicar_item_do_bau(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        movimento: MovimentoDoBau,
    ) -> Result<(), StoreError> {
        bau::aplicar_item(self, sessao, conta, personagem, movimento)
    }
    fn estado_da_quest(&self, personagem: CharacterId) -> Result<EstadoDaQuest, StoreError> {
        quest::estado(self, personagem)
    }
    fn aplicar_quest(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: AlteracaoDeQuest,
    ) -> Result<(), StoreError> {
        quest::aplicar(self, sessao, conta, personagem, alteracao)
    }
    fn salvar_hp(
        &self,
        sessao: SessionId,
        _conta: AccountId,
        personagem: CharacterId,
        hp: i32,
    ) -> Result<(), StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::vida::salvar_hp_personagem(
                &mut repositorio,
                sessao,
                personagem,
                hp,
            )
            .map(|_| ())
        })
    }
    fn salvar_mp(
        &self,
        sessao: SessionId,
        _conta: AccountId,
        personagem: CharacterId,
        mp: i32,
    ) -> Result<(), StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::vida::salvar_mp_personagem(
                &mut repositorio,
                sessao,
                personagem,
                mp,
            )
            .map(|_| ())
        })
    }
    fn salvar_recompensa(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        save: CharacterRewardSave,
    ) -> Result<(), StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::recompensa::salvar_recompensa_personagem(
                &mut repositorio,
                sessao,
                conta,
                personagem,
                save,
            )
            .map(|_| ())
        })
    }
    fn aplicar_gm(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        ajuste: GmAjuste,
    ) -> Result<(), StoreError> {
        gm::aplicar(self, sessao, conta, personagem, ajuste)
    }
    fn estado_do_canal(&self, grupo: i16, canal: i16) -> Result<Option<EstadoDoCanal>, StoreError> {
        self.em_contexto(|| {
            let Some(linha) = self.core().canal_do_grupo(grupo, canal)? else {
                return Ok(None);
            };
            let papel = PapelDoCanal::de_texto(&linha.role)
                .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
            let sessoes_vivas = u32::try_from(linha.sessoes_vivas)
                .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
            Ok(Some(EstadoDoCanal {
                configuracao: ConfiguracaoDoCanal {
                    enabled: linha.enabled,
                    max_players: linha.max_players,
                    maintenance: linha.maintenance,
                    papel,
                },
                sessoes_vivas,
            }))
        })
    }
}
