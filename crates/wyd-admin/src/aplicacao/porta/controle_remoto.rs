//! Porta única do admin para o `wyd-server`: kick e broadcast.
//!
//! A aplicação fala com esta porta; quem a implementa é o adaptador HTTP de saída
//! ([`crate::adaptadores::saida::wyd_server::cliente_controle`]).

use crate::dominio::controle::transmissao::EscopoBroadcast;
use crate::dominio::controle::ErroTransporteControle;
use async_trait::async_trait;

/// Porta do canal de controle usada pelas ações e pelos dublês de teste.
#[async_trait]
pub trait ControleRemoto: Send + Sync {
    /// Pede o encerramento de uma sessão ao processo do canal.
    async fn kick(
        &self,
        group_id: i16,
        channel: i16,
        session_id: i64,
    ) -> Result<u32, ErroTransporteControle>;

    /// Envia uma mensagem a um canal ou a todos os processos configurados.
    async fn broadcast(
        &self,
        escopo: EscopoBroadcast,
        message: &str,
    ) -> Result<u32, ErroTransporteControle>;
}
