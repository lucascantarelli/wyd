//! Caso de uso da troca de comércio persistida na sessão viva do canal.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{BauDeConta, ItemBau, PersonagemResumo};

use super::{ErroSessaoPersistida, SessoesDoCanal};
use crate::porta::bau::{MoedaDoBau, MovimentoDoBau};
use crate::porta::repositorio_sessao::TrocaDePersonagem;

impl SessoesDoCanal {
    /// Persiste a troca de moeda/item do personagem em cena.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa por conflito
    /// de saldo/slot, sessão inválida ou indisponibilidade.
    pub(crate) fn persistir_comercio(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        troca: TrocaDePersonagem,
    ) -> Result<(), ErroSessaoPersistida> {
        if troca.moeda_resultante < troca.moeda_esperada {
            self.validar_moeda_nao_reservada(sessao, troca.moeda_resultante)?;
        }
        self.repositorio
            .aplicar_comercio(sessao, conta, personagem, troca)
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Lê a moeda e os itens do baú em uma leitura consistente para abrir o `merchant=2`.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a leitura falha.
    pub(crate) fn carregar_bau(
        &self,
        conta: AccountId,
    ) -> Result<BauDeConta, ErroSessaoPersistida> {
        self.repositorio
            .carregar_bau(conta)
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Lê só o item de um slot do baú da conta para `TradingItem`, sem moeda nem outros slots.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a leitura falha.
    pub(crate) fn carregar_item_do_bau(
        &self,
        conta: AccountId,
        slot: u8,
    ) -> Result<Option<ItemBau>, ErroSessaoPersistida> {
        self.repositorio
            .carregar_item_do_bau(conta, slot)
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Lê só a moeda do baú da conta para depósito/saque.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a leitura da moeda falha.
    pub(crate) fn carregar_moeda_do_bau(
        &self,
        conta: AccountId,
    ) -> Result<i64, ErroSessaoPersistida> {
        self.repositorio
            .carregar_moeda_do_bau(conta)
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Relê o personagem da conta para ressincronizar a cena depois de conflito.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a leitura falha.
    pub(crate) fn recarregar_personagem(
        &self,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<Option<PersonagemResumo>, ErroSessaoPersistida> {
        let lista = self
            .repositorio
            .listar_personagens(conta)
            .map_err(ErroSessaoPersistida::Persistencia)?;
        Ok(lista
            .into_iter()
            .find(|resumo| resumo.character_id == personagem))
    }

    /// Persiste a troca de moeda entre personagem e baú.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa por conflito
    /// de saldo, sessão inválida ou indisponibilidade.
    pub(crate) fn persistir_moeda_do_bau(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        moeda: MoedaDoBau,
    ) -> Result<(), ErroSessaoPersistida> {
        if moeda.moeda_personagem_resultante < moeda.moeda_personagem_esperada {
            self.validar_moeda_nao_reservada(sessao, moeda.moeda_personagem_resultante)?;
        }
        self.repositorio
            .aplicar_moeda_do_bau(sessao, conta, personagem, moeda)
            .map_err(ErroSessaoPersistida::Persistencia)
    }

    /// Persiste a troca de um item entre dois slots (inclusive o baú).
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Persistencia`] quando a porta recusa por conflito
    /// de item, sessão inválida ou indisponibilidade.
    pub(crate) fn persistir_item_do_bau(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        movimento: MovimentoDoBau,
    ) -> Result<(), ErroSessaoPersistida> {
        self.repositorio
            .aplicar_item_do_bau(sessao, conta, personagem, movimento)
            .map_err(ErroSessaoPersistida::Persistencia)
    }
}
