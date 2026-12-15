//! Caso de uso de uma passagem do dreno de entrega.
//!
//! O repositório concreto é injetado pela porta; o caso de uso garante o lote positivo e devolve
//! o relatório ou o erro tipado, sem abrir conexão.

use crate::porta::repositorio_entrega::{ErroEntrega, RelatorioDreno, RepositorioEntrega};

/// Executa uma passagem do dreno com o lote efetivo (zero vira um).
///
/// # Errors
///
/// Propaga [`ErroEntrega`] devolvido pelo repositório injetado.
pub async fn executar(
    repositorio: &dyn RepositorioEntrega,
    lote: usize,
) -> Result<RelatorioDreno, ErroEntrega> {
    repositorio.drenar(lote.max(1)).await
}

#[cfg(test)]
mod testes {
    use std::sync::Mutex;

    use super::*;
    use crate::porta::repositorio_entrega::FuturoDreno;

    struct RepositorioFalso {
        lotes: Mutex<Vec<usize>>,
        resultado: Result<RelatorioDreno, ErroEntrega>,
    }

    impl RepositorioFalso {
        fn novo(resultado: Result<RelatorioDreno, ErroEntrega>) -> Self {
            Self {
                lotes: Mutex::new(Vec::new()),
                resultado,
            }
        }

        fn lotes(&self) -> Vec<usize> {
            self.lotes
                .lock()
                .map(|guardados| guardados.clone())
                .unwrap_or_default()
        }
    }

    impl RepositorioEntrega for RepositorioFalso {
        fn drenar<'a>(&'a self, lote: usize) -> FuturoDreno<'a> {
            if let Ok(mut lotes) = self.lotes.lock() {
                lotes.push(lote);
            }
            let resultado = self.resultado.clone();
            Box::pin(async move { resultado })
        }
    }

    #[tokio::test]
    async fn drena_com_lote_efetivo_e_devolve_relatorio() {
        let repo = RepositorioFalso::novo(Ok(RelatorioDreno {
            applied: 2,
            failed: 1,
        }));
        let relatorio = executar(&repo, 8).await.expect("drena");
        assert_eq!(
            relatorio,
            RelatorioDreno {
                applied: 2,
                failed: 1,
            }
        );
        assert_eq!(repo.lotes(), vec![8]);

        let zero = executar(&repo, 0).await.expect("drena com padrao");
        assert_eq!(zero, relatorio);
        assert_eq!(repo.lotes(), vec![8, 1]);
    }

    #[tokio::test]
    async fn propaga_erro_do_repositorio() {
        let erro = ErroEntrega::Indisponivel {
            detail: String::from("conexao recusada"),
        };
        let repo = RepositorioFalso::novo(Err(erro.clone()));
        assert_eq!(executar(&repo, 4).await, Err(erro));
        assert_eq!(repo.lotes(), vec![4]);
    }
}
