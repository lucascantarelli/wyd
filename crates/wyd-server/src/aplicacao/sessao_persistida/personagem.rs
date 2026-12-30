//! Caso de uso de criação e exclusão de personagem sobre a sessão persistida.
//!
//! O handler CPSock valida a entrada com `dominio::personagem`; aqui apenas se
//! encadeia a escrita na porta, que devolve a lista viva atualizada na mesma
//! transação para responder ao cliente com o `STRUCT_SELCHAR`.

use wyd_core::dominio::party::EstadoDoMembro;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::recompensa::CharacterRewardSave;
use wyd_core::porta::core_repository::StoreError;

use crate::dominio::cidade::posicao_de_entrada;
use crate::dominio::conversa::PresencaDeChat;
use crate::dominio::encodacao::codificar_cp1252;
use crate::dominio::personagem::NovoPersonagem;
use crate::dominio::renascimento::hp_de_renascimento;

use super::{ErroSessaoPersistida, SessoesDoCanal};

impl SessoesDoCanal {
    /// Lista os personagens vivos da conta para preencher o `CNFAccountLogin`.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] com o erro tipado da porta.
    pub fn listar_personagens(
        &self,
        conta: AccountId,
    ) -> Result<Vec<PersonagemResumo>, ErroSessaoPersistida> {
        Ok(self.repositorio.listar_personagens(conta)?)
    }

    /// Seleciona o personagem em uma sessão viva do processo.
    ///
    /// Devolve o resumo fresco carregado para o mundo ou para a conversa, quando
    /// houver; sem mundo nem conversa, devolve `None` para o chamador manter o
    /// resumo já conhecido. Personagem carregado com HP zerado (morto que
    /// desconectou sem `Restart`) é revivido por [`hp_de_renascimento`] e gravado
    /// por `SaveCharacterHp`, como `ProcessDBMessage.cpp:765-766`.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa ou falha.
    pub fn selecionar_personagem(
        &self,
        sessao: SessionId,
        personagem: CharacterId,
    ) -> Result<Option<PersonagemResumo>, ErroSessaoPersistida> {
        let snapshot = self
            .repositorio
            .carregar_sessao(sessao)?
            .ok_or(ErroSessaoPersistida::Persistencia(StoreError::NotFound))?;
        let conta = snapshot.account_id;
        self.repositorio
            .selecionar_personagem(sessao, conta, personagem)?;
        let mut resumo = self.entrar_no_mundo(sessao, conta, personagem)?;
        if let Some(carregado) = resumo.as_mut().filter(|item| item.hp <= 0) {
            let hp = hp_de_renascimento(carregado.hp_max);
            carregado.hp = hp;
            carregado.current_score.hp = hp;
            self.persistir_hp(sessao, conta, personagem, hp)?;
        }
        if let Some(resumo) = resumo.as_ref() {
            self.party_atualizar_estado(
                sessao,
                EstadoDoMembro {
                    hp: resumo.hp,
                    hp_max: resumo.hp_max,
                    posicao: posicao_de_entrada(resumo),
                },
            );
        }
        if let Some(resumo) = resumo.as_ref().filter(|_| self.tem_conversa()) {
            let atributos = self.repositorio.atributos_de_chat(personagem, conta)?;
            let nome = codificar_cp1252(&resumo.name)
                .map_err(|erro| ErroSessaoPersistida::Conversa(erro.to_string()))?;
            self.registrar_na_conversa(
                sessao,
                PresencaDeChat {
                    nome,
                    posicao: posicao_de_entrada(resumo),
                    party: atributos.party,
                    guilda: atributos.guilda,
                    staff: atributos.staff,
                },
            );
        }
        Ok(resumo)
    }

    /// Cria o personagem e devolve a lista viva atualizada da conta.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando o slot/nome colide ou a
    /// porta falha.
    pub fn criar_personagem(
        &self,
        conta: AccountId,
        novo: NovoPersonagem,
    ) -> Result<Vec<PersonagemResumo>, ErroSessaoPersistida> {
        Ok(self.repositorio.criar_personagem(conta, novo)?)
    }

    /// Persiste o HP atual do alvo atingido em cena.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa por conflito
    /// de sessão/personagem ou indisponibilidade.
    pub(crate) fn persistir_hp(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        hp: i32,
    ) -> Result<(), ErroSessaoPersistida> {
        let resultado = self
            .repositorio
            .salvar_hp(sessao, conta, personagem, hp)
            .map_err(ErroSessaoPersistida::Persistencia);
        if resultado.is_ok() {
            self.atualizar_vida_visivel(sessao, hp);
        }
        resultado
    }

    /// Persiste o MP atual do personagem em cena.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa por conflito
    /// de sessão/personagem ou indisponibilidade.
    pub(crate) fn persistir_mp(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        mp: i32,
    ) -> Result<(), ErroSessaoPersistida> {
        self.repositorio
            .salvar_mp(sessao, conta, personagem, mp)
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Persiste EXP, nível, ouro e drops do abate do personagem em cena.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa por conflito
    /// de sessão/personagem ou indisponibilidade.
    pub(crate) fn persistir_recompensa(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        save: &CharacterRewardSave,
    ) -> Result<(), ErroSessaoPersistida> {
        if save.coin_after < save.coin_expected {
            self.validar_moeda_nao_reservada(sessao, save.coin_after)?;
        }
        self.repositorio
            .salvar_recompensa(sessao, conta, personagem, save.clone())
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Exclui o personagem do slot/nome e devolve a lista viva atualizada.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] com `StoreError::NotFound` quando o
    /// personagem não existe, ou o erro da porta quando a transação falha.
    pub fn excluir_personagem(
        &self,
        conta: AccountId,
        slot: i16,
        nome: &str,
    ) -> Result<Vec<PersonagemResumo>, ErroSessaoPersistida> {
        Ok(self.repositorio.excluir_personagem(conta, slot, nome)?)
    }
}
