//! Porta de presença do personagem da sessão no mundo compartilhado do canal.
//!
//! O caso de uso de sessão não conhece `Simulacao`, `MotorDoCanal` nem `CheckpointPostgres`: ele só
//! precisa entrar com o personagem na cena, pedir um passo validado pelo core e sair no release.

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;

use crate::dominio::teleporte::Teleporte;

/// Atualização do estado do personagem na cena de jogo do canal.
pub trait CenaDePersonagens: Send + Sync {
    /// Substitui moeda, equipamento e mochila do personagem em cena pelo estado
    /// já persistido.
    fn sincronizar_personagem(&self, sessao: SessionId, resumo: &PersonagemResumo);
}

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

    /// Aplica um passo com a velocidade autoritativa do personagem e avança a cena.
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

    /// Última cidade de nascimento observada em passo/teleporte aceito da sessão (D5=T1).
    fn ultima_cidade(&self, _sessao: SessionId) -> Option<i16> {
        None
    }

    /// Semeia a última cidade persistida do personagem ao entrar na sessão (D1/D4).
    ///
    /// Só cidades de nascimento (`0..=3`) são aceitas; `None`, Noatum (`4`) ou ID inválido não
    /// altera o estado atual e não conta como passo ou teleporte aceito para D5.
    fn registrar_ultima_cidade(&self, _sessao: SessionId, _cidade: Option<i16>) {}

    /// Move a entidade da sessão para `destino` sem limite de passo nem avanço de tick.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de falha quando a sessão não está no mundo ou o destino está
    /// fora dos limites da cena.
    fn teleportar(&self, sessao: SessionId, destino: Ponto) -> Result<Teleporte, String>;
}
