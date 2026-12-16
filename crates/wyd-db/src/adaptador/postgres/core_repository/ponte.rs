//! Ponte síncrona do trait `CoreRepository` para as operações `sqlx`.

use std::future::Future;

use tokio::runtime::{Handle, RuntimeFlavor};
use wyd_core::porta::core_repository::StoreError;

/// Executa a operação assíncrona e bloqueia o chamador até o resultado.
///
/// Em runtime multi-thread, cede o worker com `block_in_place` antes de fazer o
/// `block_on` no mesmo runtime. Em runtime current-thread não há como ceder o
/// worker sem travar o reator; devolve indisponibilidade não retentável.
pub(super) fn bloquear<T>(
    futuro: impl Future<Output = Result<T, StoreError>>,
) -> Result<T, StoreError> {
    match Handle::try_current() {
        Ok(handle) if matches!(handle.runtime_flavor(), RuntimeFlavor::MultiThread) => {
            tokio::task::block_in_place(|| handle.block_on(futuro))
        }
        Ok(_) => Err(StoreError::Unavailable { retryable: false }),
        Err(_) => {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|_| StoreError::Unavailable { retryable: false })?;
            runtime.block_on(futuro)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn runtime_current_thread_devolve_indisponivel_sem_panico() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime");
        let erro = runtime.block_on(async { bloquear(async { Ok::<(), StoreError>(()) }) });
        assert_eq!(erro, Err(StoreError::Unavailable { retryable: false }));
    }

    #[test]
    fn fora_de_runtime_executa_com_runtime_local() {
        assert_eq!(bloquear(async { Ok::<u8, StoreError>(7) }), Ok(7));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn runtime_multi_thread_executa_sem_panico() {
        assert_eq!(bloquear(async { Ok::<u8, StoreError>(9) }), Ok(9));
    }
}
