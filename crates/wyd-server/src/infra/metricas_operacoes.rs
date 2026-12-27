//! Contadores de conflito de versão, falha de ressincronização e retentativa por operação.
//!
//! O CPSock incrementa estes contadores em baú e comércio; `ServiceMetrics` publica
//! o texto Prometheus no `/metrics`. O conjunto é compartilhado por referência entre
//! o listener e o endpoint de métricas, então o processo vê os mesmos valores.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// Operação de baú ou comércio observada pelos contadores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperacaoDeJogo {
    /// Depósito ou saque de moeda no baú.
    BauMoeda,
    /// Movimento de item entre equipamento, mochila e baú.
    BauItem,
    /// Compra em loja de NPC.
    Compra,
    /// Venda para loja de NPC.
    Venda,
}

impl OperacaoDeJogo {
    /// Operações na ordem publicada em `/metrics`.
    pub const TODAS: [Self; 4] = [Self::BauMoeda, Self::BauItem, Self::Compra, Self::Venda];

    /// Nome estável usado nos logs e no label `operacao`.
    #[must_use]
    pub fn nome(self) -> &'static str {
        match self {
            Self::BauMoeda => "moeda",
            Self::BauItem => "item",
            Self::Compra => "compra",
            Self::Venda => "venda",
        }
    }

    fn indice(self) -> usize {
        match self {
            Self::BauMoeda => 0,
            Self::BauItem => 1,
            Self::Compra => 2,
            Self::Venda => 3,
        }
    }
}

/// Contadores compartilhados entre o CPSock e o endpoint `/metrics`.
#[derive(Debug, Default)]
pub struct MetricasDeOperacoes {
    conflitos: [AtomicU64; 4],
    falhas_resync: [AtomicU64; 4],
    retentativas: [AtomicU64; 4],
    pendentes: Mutex<HashSet<u64>>,
}

impl MetricasDeOperacoes {
    /// Conta um `VersionConflict` na operação.
    pub fn registrar_conflito(&self, operacao: OperacaoDeJogo) {
        self.conflitos[operacao.indice()].fetch_add(1, Ordering::Relaxed);
    }

    /// Conta uma falha ao ressincronizar a cena depois de conflito ou indisponibilidade.
    pub fn registrar_falha_de_resync(&self, operacao: OperacaoDeJogo) {
        self.falhas_resync[operacao.indice()].fetch_add(1, Ordering::Relaxed);
    }

    /// Marca a sessão para contar a próxima tentativa como retentativa.
    pub fn marcar_retentativa(&self, sessao: u64) {
        self.pendentes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(sessao);
    }

    /// Conta a tentativa quando a sessão tem retentativa pendente; devolve se contou.
    pub fn registrar_tentativa(&self, operacao: OperacaoDeJogo, sessao: u64) -> bool {
        let mut pendentes = self
            .pendentes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !pendentes.remove(&sessao) {
            return false;
        }
        self.retentativas[operacao.indice()].fetch_add(1, Ordering::Relaxed);
        true
    }

    /// Descarta a retentativa pendente de uma sessão que saiu de cena.
    pub fn esquecer_sessao(&self, sessao: u64) {
        self.pendentes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&sessao);
    }

    /// Acumula os contadores no texto Prometheus.
    pub fn render(&self, saida: &mut String) {
        publicar(
            saida,
            "wyd_server_cas_conflicts_total",
            "Conflitos de versao (CAS) em operacoes de bau e comercio.",
            &self.conflitos,
        );
        publicar(
            saida,
            "wyd_server_cas_resync_failures_total",
            "Falhas de ressincronizacao da cena em operacoes de bau e comercio.",
            &self.falhas_resync,
        );
        publicar(
            saida,
            "wyd_server_cas_retries_total",
            "Retentativas de operacoes de bau e comercio apos conflito ou indisponibilidade.",
            &self.retentativas,
        );
    }
}

fn publicar(saida: &mut String, nome: &str, ajuda: &str, valores: &[AtomicU64; 4]) {
    saida.push_str(&format!("# HELP {nome} {ajuda}\n# TYPE {nome} counter\n"));
    for operacao in OperacaoDeJogo::TODAS {
        saida.push_str(&format!(
            "{nome}{{operacao=\"{}\"}} {}\n",
            operacao.nome(),
            valores[operacao.indice()].load(Ordering::Relaxed)
        ));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn conflito_e_falha_de_resync_aparecem_no_texto() {
        let metricas = MetricasDeOperacoes::default();
        metricas.registrar_conflito(OperacaoDeJogo::Compra);
        metricas.registrar_falha_de_resync(OperacaoDeJogo::Compra);
        let mut texto = String::new();
        metricas.render(&mut texto);
        assert!(texto.contains("wyd_server_cas_conflicts_total{operacao=\"compra\"} 1"));
        assert!(texto.contains("wyd_server_cas_resync_failures_total{operacao=\"compra\"} 1"));
        assert!(texto.contains("wyd_server_cas_conflicts_total{operacao=\"moeda\"} 0"));
        assert!(texto.contains("# TYPE wyd_server_cas_conflicts_total counter"));
    }

    #[test]
    fn retentativa_conta_uma_vez_por_sessao_marcada() {
        let metricas = MetricasDeOperacoes::default();
        assert!(!metricas.registrar_tentativa(OperacaoDeJogo::Venda, 7));
        metricas.marcar_retentativa(7);
        assert!(metricas.registrar_tentativa(OperacaoDeJogo::Venda, 7));
        assert!(!metricas.registrar_tentativa(OperacaoDeJogo::Venda, 7));
        let mut texto = String::new();
        metricas.render(&mut texto);
        assert!(texto.contains("wyd_server_cas_retries_total{operacao=\"venda\"} 1"));
    }

    #[test]
    fn esquecer_sessao_descarta_a_retentativa_pendente() {
        let metricas = MetricasDeOperacoes::default();
        metricas.marcar_retentativa(9);
        metricas.esquecer_sessao(9);
        assert!(!metricas.registrar_tentativa(OperacaoDeJogo::BauItem, 9));
    }
}
