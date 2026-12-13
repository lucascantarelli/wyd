use sqlx::postgres::PgDatabaseError;
use sqlx::PgPool;
use std::future::Future;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use thiserror::Error;
use super::*;

pub async fn save_batch(pool: &PgPool, save: &CharacterSave) -> Result<SaveReceipt, SaveError> {
    let mut tx = pool.begin().await.map_err(unavailable)?;
    let version = escrita::aplicar_principal(&mut tx, save).await?;
    escrita::gravar_filhas(&mut tx, save).await?;
    tx.commit().await.map_err(unavailable)?;
    Ok(SaveReceipt {
        character_id: save.character_id,
        version,
    })
}

/// Falha de enfileiramento do lote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EnqueueError {
    /// O shutdown já parou de aceitar trabalho.
    #[error("fila de save fechada para novo trabalho")]
    Closed,
}

struct QueueState {
    pending: Vec<CharacterSave>,
    accepting: bool,
    closed: bool,
}

/// Fila de lotes em memória; o shutdown para a entrada, drena e só então fecha.
pub struct SaveQueue {
    state: Mutex<QueueState>,
}

impl Default for SaveQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl SaveQueue {
    /// Cria a fila aberta e vazia.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Mutex::new(QueueState {
                pending: Vec::new(),
                accepting: true,
                closed: false,
            }),
        }
    }

    /// Enfileira um lote enquanto a fila aceita trabalho.
    ///
    /// # Errors
    ///
    /// [`EnqueueError::Closed`] depois do início do shutdown.
    pub fn enqueue(&self, save: CharacterSave) -> Result<(), EnqueueError> {
        let mut state = self.state.lock().expect("fila de save sem poison");
        if !state.accepting || state.closed {
            return Err(EnqueueError::Closed);
        }
        state.pending.push(save);
        Ok(())
    }

    /// `true` enquanto a fila aceita lote novo.
    #[must_use]
    pub fn is_accepting(&self) -> bool {
        self.state
            .lock()
            .expect("fila de save sem poison")
            .accepting
    }

    /// `true` depois do flush, quando a fila não aceita mais nada.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.state.lock().expect("fila de save sem poison").closed
    }

    fn take_batch(&self) -> Vec<CharacterSave> {
        let mut state = self.state.lock().expect("fila de save sem poison");
        state.accepting = false;
        std::mem::take(&mut state.pending)
    }

    fn close(&self) {
        let mut state = self.state.lock().expect("fila de save sem poison");
        state.closed = true;
        state.accepting = false;
    }
}

/// Relatório do shutdown: o que foi gravado, o que foi descartado e o que ficou pendente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownRelatorio {
    /// Lotes gravados com sucesso.
    pub flushed: usize,
    /// Lotes descartados explicitamente (erro ou prazo).
    pub discarded: usize,
    /// Entregas ainda `pending` na fila de entrega.
    pub deliveries_pending: i64,
    /// `true` quando o prazo configurado foi esgotado.
    pub timed_out: bool,
}

impl ShutdownRelatorio {
    /// Texto do log final, com as três contagens.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "shutdown: {} lote(s) gravado(s), {} descartado(s), {} entrega(s) pendente(s)",
            self.flushed, self.discarded, self.deliveries_pending
        )
    }
}

/// Para de aceitar, grava o lote em voo e fecha a fila, respeitando o prazo do chamador.
///
/// O prazo é o que a operação já tem configurado; o crate não fixa número. Cada lote que falha ou
/// estoura entra em `discarded` — descarte explícito, nunca silencioso.
pub async fn shutdown<F, Fut, E>(
    queue: &SaveQueue,
    prazo: Duration,
    mut write: F,
    deliveries_pending: i64,
) -> ShutdownRelatorio
where
    F: FnMut(CharacterSave) -> Fut,
    Fut: Future<Output = Result<SaveReceipt, E>>,
{
    let lote = queue.take_batch();
    let inicio = Instant::now();
    let mut flushed = 0;
    let mut discarded = 0;
    let mut timed_out = false;

    for save in lote {
        let Some(restante) = prazo.checked_sub(inicio.elapsed()) else {
            discarded += 1;
            timed_out = true;
            continue;
        };
        if restante.is_zero() {
            discarded += 1;
            timed_out = true;
            continue;
        }
        match tokio::time::timeout(restante, write(save)).await {
            Ok(Ok(_)) => flushed += 1,
            Ok(Err(_)) => discarded += 1,
            Err(_) => {
                discarded += 1;
                timed_out = true;
            }
        }
    }

    queue.close();
    ShutdownRelatorio {
        flushed,
        discarded,
        deliveries_pending,
        timed_out,
    }
}
