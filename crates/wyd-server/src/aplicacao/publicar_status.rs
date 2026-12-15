//! Caso de uso de publicação do status do canal (`serv00.htm`).
//!
//! Monta o corpo com um contador por canal e registra a leitura na porta de métricas; o contrato
//! do corpo continua sem vírgula e com um número por linha.

use crate::porta::metricas::Metricas;

/// Publica o status e contabiliza a leitura.
pub struct PublicarStatus<'a> {
    metricas: &'a dyn Metricas,
}

impl<'a> PublicarStatus<'a> {
    /// Cria o caso de uso com as métricas injetadas.
    #[must_use]
    pub fn nova(metricas: &'a dyn Metricas) -> Self {
        Self { metricas }
    }

    /// Registra uma leitura e devolve o corpo do `serv00.htm`.
    pub fn executar(&self, contagens: &[usize]) -> String {
        self.metricas.registrar_status_servido();
        corpo_status(contagens)
    }
}

/// Monta o corpo completo do status a partir das contagens por canal.
#[must_use]
pub fn corpo_status(contagens: &[usize]) -> String {
    render_status_body(&online_por_canal(contagens))
}

/// Corpo do `serv00.htm`: um contador por canal, um por linha, sem vírgula.
///
/// `contagens[i]` é a quantidade de sessões online no canal `i`. O resultado tem
/// no máximo `1023` caracteres úteis (uma leitura de `0x400` B do cliente) e
/// termina com `\n` após o último número.
#[must_use]
pub fn render_status_body(contagens: &[usize]) -> String {
    let mut corpo = String::new();
    for (i, n) in contagens.iter().enumerate() {
        if i > 0 {
            corpo.push('\n');
        }
        corpo.push_str(&n.to_string());
    }
    if !contagens.is_empty() {
        corpo.push('\n');
    }
    corpo
}

/// Contagem de sessões online por canal. Identidade nesta fatia: o servidor não
/// agrega presença entre canais (cada linha conta `character_session` filtrada
/// por grupo e canal).
#[must_use]
pub fn online_por_canal(contagens: &[usize]) -> Vec<usize> {
    contagens.to_vec()
}

#[cfg(test)]
mod testes {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[derive(Default)]
    struct MetricasFalsa {
        status_servido: AtomicUsize,
    }

    impl Metricas for MetricasFalsa {
        fn registrar_status_servido(&self) {
            self.status_servido.fetch_add(1, Ordering::Relaxed);
        }

        fn registrar_health_verificado(&self, _saudavel: bool) {}
    }

    #[test]
    fn publica_corpo_e_registra_leitura() {
        let metricas = MetricasFalsa::default();
        let corpo = PublicarStatus::nova(&metricas).executar(&[3, 7, 12]);
        assert_eq!(corpo, "3\n7\n12\n");
        assert_eq!(metricas.status_servido.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn corpo_sem_virgula_e_vazio() {
        assert_eq!(corpo_status(&[1, 2, 3]), "1\n2\n3\n");
        assert_eq!(corpo_status(&[]), "");
    }
}
