//! Execução de carga concorrente (`B3`).
//!
//! Recebe o cliente e o relógio pelas portas; valida o perfil antes de qualquer
//! chamada e usa barreira para partir todas as conexões juntas.

use std::sync::{Arc, Barrier};
use std::time::Duration;

use super::millis_desde;
use crate::modelo::cenario::PerfilCarga;
use crate::porta::cliente_jogo::PortaDeCliente;
use crate::porta::relogio::PortaDeRelogio;
use crate::reporting::RelatorioCarga;

/// Executa a carga e devolve o agregado.
pub fn executar(
    cliente: Arc<dyn PortaDeCliente>,
    relogio: Arc<dyn PortaDeRelogio>,
    perfil: PerfilCarga,
) -> Result<RelatorioCarga, String> {
    let perfil = perfil.validar()?;
    let barreira = Arc::new(Barrier::new(perfil.conexoes));
    let timeout = Duration::from_millis(perfil.timeout_ms);
    let mut handles = Vec::with_capacity(perfil.conexoes);
    for _ in 0..perfil.conexoes {
        let barreira = Arc::clone(&barreira);
        let cliente = Arc::clone(&cliente);
        let relogio = Arc::clone(&relogio);
        handles.push(std::thread::spawn(move || {
            barreira.wait();
            let inicio = relogio.agora();
            let status = cliente.status("/health", timeout);
            let latencia = millis_desde(inicio, relogio.as_ref());
            (status, latencia)
        }));
    }
    let mut latencias = Vec::with_capacity(perfil.conexoes);
    let mut sucesso = 0;
    let mut erros = 0;
    for handle in handles {
        match handle.join() {
            Ok((Ok(200), latencia)) => {
                sucesso += 1;
                latencias.push(latencia);
            }
            Ok((_, latencia)) => {
                erros += 1;
                latencias.push(latencia);
            }
            Err(_) => erros += 1,
        }
    }
    Ok(RelatorioCarga::novo(
        perfil.conexoes,
        sucesso,
        erros,
        latencias,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::porta::cliente_jogo::ErroHttp;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Instant;

    struct RelogioFixo(Instant);

    impl PortaDeRelogio for RelogioFixo {
        fn agora(&self) -> Instant {
            self.0
        }
    }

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

    fn perfil(conexoes: usize) -> PerfilCarga {
        PerfilCarga {
            conexoes,
            ..PerfilCarga::referencia()
        }
    }

    #[test]
    fn carga_conta_sucesso_e_falha_isolada_com_duble() {
        let duble = Arc::new(ClienteDuble {
            chamadas: AtomicUsize::new(0),
            falhas: 1,
        });
        let cliente: Arc<dyn PortaDeCliente> = duble.clone();
        let relogio: Arc<dyn PortaDeRelogio> = Arc::new(RelogioFixo(Instant::now()));

        let relatorio = executar(cliente, relogio, perfil(3)).expect("perfil válido");

        assert_eq!(relatorio.sucesso, 2);
        assert_eq!(relatorio.erros, 1);
        assert_eq!(duble.chamadas.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn perfil_invalido_nao_chama_cliente() {
        let duble = Arc::new(ClienteDuble {
            chamadas: AtomicUsize::new(0),
            falhas: 0,
        });
        let cliente: Arc<dyn PortaDeCliente> = duble.clone();
        let relogio: Arc<dyn PortaDeRelogio> = Arc::new(RelogioFixo(Instant::now()));

        assert!(executar(cliente, relogio, perfil(0)).is_err());
        assert_eq!(duble.chamadas.load(Ordering::SeqCst), 0);
    }
}
