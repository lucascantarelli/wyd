//! Porta de transporte: leitura, escrita, timeout e fechamento sem expor o driver (`N3`).
//!
//! O adaptador Tokio implementa esta porta em `adaptador::tokio::servidor::ConexaoTokio`
//! (reexportado por `transport::Conexao`); os casos de uso de `aplicacao` e os testes com
//! dublê dependem só deste contrato.

use std::future::Future;
use std::time::Duration;

use crate::error::Erro;

/// Conexão de transporte substituível.
pub trait Transporte: Send {
    /// Lê até o tamanho do destino; `0` significa EOF.
    fn ler<'a>(
        &'a mut self,
        destino: &'a mut [u8],
    ) -> impl Future<Output = Result<usize, Erro>> + Send + 'a;

    /// Escreve todos os bytes com prazo explícito; o adaptador traduz o estouro para
    /// [`Erro::Timeout`]. A sessão deriva o prazo do perfil (`timeout_handshake_ms` ou
    /// `timeout_ocioso_ms` conforme a fase).
    fn escrever_com_timeout<'a>(
        &'a mut self,
        dados: &'a [u8],
        prazo: Duration,
    ) -> impl Future<Output = Result<(), Erro>> + Send + 'a;

    /// Fecha o sentido de escrita depois de esvaziar o buffer.
    fn encerrar(&mut self) -> impl Future<Output = Result<(), Erro>> + Send + '_;

    /// Lê com prazo explícito; o adaptador traduz o estouro para [`Erro::Timeout`].
    fn ler_com_timeout<'a>(
        &'a mut self,
        destino: &'a mut [u8],
        prazo: Duration,
    ) -> impl Future<Output = Result<usize, Erro>> + Send + 'a;
}
