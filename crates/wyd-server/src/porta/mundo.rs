//! Porta de presença do personagem da sessão no mundo compartilhado do canal.
//!
//! O caso de uso de sessão não conhece `Simulacao`, `MotorDoCanal` nem `CheckpointPostgres`: ele só
//! precisa entrar com o personagem na cena, pedir um passo validado pelo core e sair no release.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;

use crate::dominio::teleporte::Teleporte;

/// Presença de uma sessão selecionada no mundo do canal.
pub trait PresencaNoMundo: Send + Sync {
    /// Cria a entidade da sessão/personagem no mundo e a vincula ao checkpoint.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de falha quando o vínculo não pode ser registrado.
    fn entrar(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        posicao: Ponto,
    ) -> Result<(), String>;

    /// Remove a entidade da sessão do mundo.
    fn sair(&self, sessao: SessionId);

    /// Aplica um passo ao personagem da sessão e avança a cena, devolvendo a posição resultante.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de falha quando a sessão não está no mundo ou o passo não pode ser
    /// aplicado.
    fn mover(&self, sessao: SessionId, destino: Ponto) -> Result<Ponto, String>;

    /// Aplica um passo com a velocidade declarada pelo cliente e avança a cena.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de falha quando a sessão não está no mundo ou o passo não pode ser
    /// aplicado.
    fn mover_com_velocidade(
        &self,
        sessao: SessionId,
        destino: Ponto,
        velocidade: u32,
    ) -> Result<Ponto, String>;

    /// Posição atual da entidade da sessão no mundo do canal.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de falha quando a sessão não está no mundo.
    fn posicao(&self, sessao: SessionId) -> Result<Ponto, String>;

    /// Move a entidade da sessão para `destino` sem limite de passo nem avanço de tick.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de falha quando a sessão não está no mundo ou o destino está
    /// fora dos limites da cena.
    fn teleportar(&self, sessao: SessionId, destino: Ponto) -> Result<Teleporte, String>;
}
