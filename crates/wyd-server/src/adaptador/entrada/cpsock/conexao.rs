//! Leitura e escrita serializada do socket CPSock (`N4`).
//!
//! Cada conexão tem um leitor próprio e um [`Escritor`] clonável: as respostas
//! do próprio fluxo e o chat empurrado por outra sessão usam o mesmo bloqueio
//! de escrita do adaptador Tokio, então quadros nunca se intercalam no fio.
//! Tempo de leitura, taxa, fase e contadores vivem na sessão do `wyd-net`.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Duration;

use wyd_net::adaptador::tokio::{ConexaoDeRede, EscritorTokio};
use wyd_net::error::Erro as ErroNet;

use super::leitura::Pedido;
use super::Erro;

/// Saída serializada de uma conexão, compartilhável com a central de conversa.
#[derive(Clone)]
pub(super) struct Escritor {
    inner: EscritorTokio,
    key_word: Arc<AtomicU8>,
}

impl Escritor {
    fn novo(inner: EscritorTokio, key_word: u8) -> Self {
        Self {
            inner,
            key_word: Arc::new(AtomicU8::new(key_word)),
        }
    }

    pub(super) fn key_word(&self) -> u8 {
        self.key_word.load(Ordering::Acquire)
    }

    fn atualizar_key_word(&self, key_word: u8) {
        self.key_word.store(key_word, Ordering::Release);
    }

    pub(super) fn escrever(&self, bytes: &[u8]) -> Result<(), Erro> {
        self.inner.escrever(bytes).map_err(Erro::from)
    }

    pub(super) fn escrever_com_limite(&self, bytes: &[u8], limite: Duration) -> Result<(), Erro> {
        self.inner
            .escrever_com_limite(bytes, limite)
            .map_err(Erro::from)
    }

    /// Encerra os dois sentidos do socket; acorda o leitor bloqueado da sessão expulsa.
    pub(super) fn encerrar(&self) -> std::io::Result<()> {
        self.inner.encerrar()
    }
}

/// Conexão CPSock: sessão de rede do `wyd-net` e escrita serializada.
pub(super) struct Conexao {
    rede: ConexaoDeRede,
    escritor: Escritor,
    pendente: Option<Pedido>,
}

impl Conexao {
    pub(super) fn nova(rede: ConexaoDeRede, key_word: u8) -> Self {
        let escritor = Escritor::novo(rede.escritor(), key_word);
        Self {
            rede,
            escritor,
            pendente: None,
        }
    }

    pub(super) fn escritor(&self) -> Escritor {
        self.escritor.clone()
    }

    pub(super) fn ler_frame(&mut self) -> Result<Pedido, Erro> {
        if let Some(pedido) = self.pendente.take() {
            return Ok(pedido);
        }
        let pedido = super::leitura::ler_frame(&mut self.rede)?;
        self.escritor.atualizar_key_word(pedido.key_word);
        Ok(pedido)
    }

    /// Devolve um frame já lido para o próximo `ler_frame` (o gate de PIN usa
    /// isso quando a conta não tem PIN e o cliente manda a seleção direto).
    pub(super) fn devolver_frame(&mut self, pedido: Pedido) {
        self.pendente = Some(pedido);
    }

    pub(super) fn ler_exato(&mut self, destino: &mut [u8]) -> Result<(), Erro> {
        self.rede.ler_exato(destino).map_err(Erro::from)
    }

    pub(super) fn autenticar(&mut self) -> Result<(), Erro> {
        self.rede.autenticar().map_err(Erro::from)
    }

    pub(super) fn consumir_taxa(&mut self) -> Result<(), Erro> {
        self.rede.consumir_taxa().map_err(Erro::from)
    }

    pub(super) fn renovar_ociosidade(&mut self) {
        self.rede.renovar_ociosidade();
    }

    pub(super) fn ler_com_prazo(
        &mut self,
        destino: &mut [u8],
        prazo: Duration,
    ) -> Result<usize, ErroNet> {
        self.rede.ler_com_prazo(destino, prazo)
    }
}
