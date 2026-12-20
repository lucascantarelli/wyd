//! Caso de uso de criação e exclusão de personagem sobre a sessão persistida.
//!
//! O handler CPSock valida a entrada com `dominio::personagem`; aqui apenas se
//! encadeia a escrita na porta, que devolve a lista viva atualizada na mesma
//! transação para responder ao cliente com o `STRUCT_SELCHAR`.

use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::personagem::PersonagemResumo;

use crate::dominio::personagem::NovoPersonagem;

use super::{ErroSessaoPersistida, SessoesDoCanal};

impl SessoesDoCanal {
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
