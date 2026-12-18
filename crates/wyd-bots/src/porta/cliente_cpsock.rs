//! Porta do cliente CPSock dos bots (`B4`/`B5`).
//!
//! A porta expõe só os resultados tipados de login e de um passo de jogo; a
//! montagem dos quadros, a ofuscação e o socket ficam no adaptador. O cliente
//! HTTP de processo continua em [`super::cliente_jogo`], sem mudar os casos de
//! uso existentes.

use std::time::Duration;

use crate::modelo::cenario::CenarioMovimento;

/// Resultado de uma tentativa de login CPSock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoLogin {
    /// O servidor aceitou as credenciais e respondeu `CNFAccountLogin`.
    Aceito,
    /// O servidor recusou as credenciais com `AlreadyPlaying`.
    Recusado,
}

/// Resultado de entrar em cena e aplicar um passo `Action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoMovimento {
    /// O personagem entrou em cena e o servidor respondeu `Action`.
    Concluido {
        /// `ClientTick` ecoado pelo servidor.
        tick: u32,
        /// Posição resultante em X.
        pos_x: i16,
        /// Posição resultante em Y.
        pos_y: i16,
    },
    /// O servidor recusou a seleção com `CharacterLoginFail`.
    SelecaoRecusada,
}

/// Cliente CPSock usado pelos cenários de jogo.
pub trait PortaDeClienteCpsock: Send + Sync {
    /// Autentica `conta` com `senha` dentro do prazo informado.
    fn login(&self, conta: &str, senha: &str, timeout: Duration) -> Result<ResultadoLogin, String>;

    /// Autentica, seleciona o personagem e envia um passo `Action` descrito no
    /// cenário dentro do prazo informado.
    fn mover(
        &self,
        conta: &str,
        senha: &str,
        cenario: CenarioMovimento,
        timeout: Duration,
    ) -> Result<ResultadoMovimento, String>;
}
