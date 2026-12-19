//! Execução de convivência simultânea (`B3`).
//!
//! Os clientes partem juntos pela barreira e cada um consulta `/health` pelo
//! cliente injetado; falha de um cliente vira contagem, sem derrubar o lote.

use std::sync::{Arc, Barrier};
use std::time::Duration;

use crate::porta::cliente_jogo::PortaDeCliente;

/// Resultado da convivência.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Presenca {
    /// Clientes que responderam 200.
    pub saudaveis: usize,
    /// Clientes que falharam.
    pub falhos: usize,
}

/// Executa `clientes` conexões simultâneas.
#[must_use]
pub fn executar(cliente: Arc<dyn PortaDeCliente>, clientes: usize, timeout: Duration) -> Presenca {
    let clientes = clientes.max(1);
    let barreira = Arc::new(Barrier::new(clientes));
    let mut handles = Vec::with_capacity(clientes);
    for _ in 0..clientes {
        let barreira = Arc::clone(&barreira);
        let cliente = Arc::clone(&cliente);
        handles.push(std::thread::spawn(move || {
            barreira.wait();
            cliente
                .status("/health", timeout)
                .is_ok_and(|status| status == 200)
        }));
    }
    let saudaveis = handles
        .into_iter()
        .map(|handle| handle.join().unwrap_or(false))
        .filter(|ok| *ok)
        .count();
    Presenca {
        saudaveis,
        falhos: clientes - saudaveis,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::porta::cliente_jogo::ErroHttp;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct ClienteDuble {
        chamadas: AtomicUsize,
        falhas: usize,
    }

    impl PortaDeCliente for ClienteDuble {
        fn status(&self, _rota: &str, _timeout: Duration) -> Result<u16, ErroHttp> {
            let indice = self.chamadas.fetch_add(1, Ordering::SeqCst);
            if indice < self.falhas {
                Err(ErroHttp::Leitura("falha simulada".to_string()))
            } else {
                Ok(200)
            }
        }
    }

    #[test]
    fn convivencia_conta_falha_isolada_sem_derrubar_o_lote() {
        let duble = Arc::new(ClienteDuble {
            chamadas: AtomicUsize::new(0),
            falhas: 1,
        });
        let cliente: Arc<dyn PortaDeCliente> = duble.clone();

        let presenca = executar(cliente, 4, Duration::from_millis(500));

        assert_eq!(
            presenca,
            Presenca {
                saudaveis: 3,
                falhos: 1,
            }
        );
        assert_eq!(duble.chamadas.load(Ordering::SeqCst), 4);
    }
}
