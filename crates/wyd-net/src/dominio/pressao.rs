//! Fila de saída limitada (`RF-NET-006`, `N2`): overflow explícito, sem espera infinita.
//!
//! A pressão é um contador de ocupação puro e síncrono; quem enfileira é o chamador. O
//! limite é explícito para que cliente lento não faça o processo crescer sem teto.
//! `drenar` devolve quantos itens saíram, e `fechar` recusa novos itens.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::error::Erro;

/// Fila de saída com capacidade fixa.
#[derive(Debug)]
pub struct FilaSaida {
    capacidade: usize,
    ocupacao: AtomicUsize,
    fechada: AtomicBool,
}

impl FilaSaida {
    /// Cria a fila; capacidade zero é inválida.
    pub fn nova(capacidade: usize) -> Result<Self, Erro> {
        if capacidade == 0 {
            return Err(Erro::FilaCheia { maximo: 0 });
        }
        Ok(Self {
            capacidade,
            ocupacao: AtomicUsize::new(0),
            fechada: AtomicBool::new(false),
        })
    }

    /// Enfileira um item; recusa quando a fila está cheia ou fechada.
    pub fn enviar(&self) -> Result<(), Erro> {
        if self.fechada.load(Ordering::Acquire) {
            return Err(Erro::SessaoRevogada);
        }
        loop {
            let atual = self.ocupacao.load(Ordering::Acquire);
            if atual >= self.capacidade {
                return Err(Erro::FilaCheia {
                    maximo: self.capacidade,
                });
            }
            if self
                .ocupacao
                .compare_exchange(atual, atual + 1, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                return Ok(());
            }
        }
    }

    /// Drena até `quantidade` itens e devolve quantos saíram.
    pub fn drenar(&self, quantidade: usize) -> usize {
        loop {
            let atual = self.ocupacao.load(Ordering::Acquire);
            let sair = quantidade.min(atual);
            if sair == 0 {
                return 0;
            }
            if self
                .ocupacao
                .compare_exchange(atual, atual - sair, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                return sair;
            }
        }
    }

    /// Fecha a fila; itens pendentes continuam drenáveis.
    pub fn fechar(&self) {
        self.fechada.store(true, Ordering::Release);
    }

    /// Itens pendentes.
    pub fn pendentes(&self) -> usize {
        self.ocupacao.load(Ordering::Acquire)
    }

    /// Capacidade.
    pub fn capacidade(&self) -> usize {
        self.capacidade
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn overflow_e_explicito_e_drenagem_libera_espaco() {
        let fila = FilaSaida::nova(2).unwrap();
        fila.enviar().unwrap();
        fila.enviar().unwrap();
        assert!(matches!(fila.enviar(), Err(Erro::FilaCheia { maximo: 2 })));
        assert_eq!(fila.drenar(1), 1);
        assert_eq!(fila.pendentes(), 1);
        fila.enviar().unwrap();
        assert_eq!(fila.drenar(10), 2);
    }

    #[test]
    fn fila_fechada_recusa_novo_item() {
        let fila = FilaSaida::nova(1).unwrap();
        fila.fechar();
        assert!(matches!(fila.enviar(), Err(Erro::SessaoRevogada)));
        assert_eq!(fila.capacidade(), 1);
    }

    #[test]
    fn capacidade_zero_e_recusada() {
        assert!(matches!(
            FilaSaida::nova(0),
            Err(Erro::FilaCheia { maximo: 0 })
        ));
    }
}
