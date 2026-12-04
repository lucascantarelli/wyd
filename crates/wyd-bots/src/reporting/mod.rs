//! Relatórios de execução (`RF-BOT-004`) sem payload e sem PII.
//!
//! O relatório carrega contagem, latências e hash estável do próprio texto. Nenhum corpo
//! de resposta, cabeçalho de autenticação ou identificador de jogador entra no artefato.

use std::fmt::Write as _;

/// Resultado agregado de uma carga.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatorioCarga {
    /// Conexões pedidas.
    pub conexoes: usize,
    /// Respostas 200.
    pub sucesso: usize,
    /// Falhas de conexão, timeout ou status.
    pub erros: usize,
    /// Mediana em milissegundos.
    pub p50_ms: u64,
    /// Percentil 95 em milissegundos.
    pub p95_ms: u64,
    /// Percentil 99 em milissegundos.
    pub p99_ms: u64,
    /// Pior latência em milissegundos.
    pub max_ms: u64,
}

impl RelatorioCarga {
    /// Calcula os percentis de uma amostra, sem `f64`.
    #[must_use]
    pub fn novo(conexoes: usize, sucesso: usize, erros: usize, mut latencias: Vec<u64>) -> Self {
        latencias.sort_unstable();
        let p50 = percentil(&latencias, 50);
        let p95 = percentil(&latencias, 95);
        let p99 = percentil(&latencias, 99);
        let max = latencias.last().copied().unwrap_or(0);
        Self {
            conexoes,
            sucesso,
            erros,
            p50_ms: p50,
            p95_ms: p95,
            p99_ms: p99,
            max_ms: max,
        }
    }

    /// Taxa de erro em basis points.
    #[must_use]
    pub fn erro_bps(&self) -> u32 {
        let total = self.conexoes.max(1);
        u32::try_from(self.erros.saturating_mul(10_000) / total).unwrap_or(10_000)
    }

    /// JSON canônico, uma linha.
    #[must_use]
    pub fn json(&self) -> String {
        format!(
            "{{\"conexoes\":{},\"sucesso\":{},\"erros\":{},\"erro_bps\":{},\"p50_ms\":{},\"p95_ms\":{},\"p99_ms\":{},\"max_ms\":{}}}",
            self.conexoes, self.sucesso, self.erros, self.erro_bps(), self.p50_ms, self.p95_ms, self.p99_ms, self.max_ms
        )
    }

    /// Hash FNV-1a do relatório.
    #[must_use]
    pub fn hash(&self) -> u64 {
        fnv1a(self.json().as_bytes())
    }
}

/// Resultado de um cenário de QA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatorioQa {
    /// Passos executados.
    pub passos: Vec<PassoQa>,
    /// Falha encontrada, se houver.
    pub falha: Option<String>,
}

/// Um passo observado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassoQa {
    /// Rota consultada.
    pub rota: String,
    /// Status esperado.
    pub esperado: u16,
    /// Status recebido, quando houve resposta.
    pub obtido: Option<u16>,
    /// Latência em milissegundos.
    pub latencia_ms: u64,
}

impl RelatorioQa {
    /// Cenário passou?
    #[must_use]
    pub fn passou(&self) -> bool {
        self.falha.is_none() && self.passos.iter().all(|p| p.obtido == Some(p.esperado))
    }

    /// Texto determinístico.
    #[must_use]
    pub fn texto(&self) -> String {
        let mut out = String::new();
        for passo in &self.passos {
            let _ = writeln!(
                out,
                "rota={};esperado={};obtido={};latencia_ms={}",
                passo.rota,
                passo.esperado,
                passo
                    .obtido
                    .map_or_else(|| "erro".to_string(), |s| s.to_string()),
                passo.latencia_ms
            );
        }
        if let Some(falha) = &self.falha {
            let _ = writeln!(out, "falha={falha}");
        }
        out
    }

    /// Hash FNV-1a do texto.
    #[must_use]
    pub fn hash(&self) -> u64 {
        fnv1a(self.texto().as_bytes())
    }
}

fn percentil(ordenadas: &[u64], p: usize) -> u64 {
    if ordenadas.is_empty() {
        return 0;
    }
    let indice = (ordenadas.len() * p).div_ceil(100).saturating_sub(1);
    ordenadas[indice.min(ordenadas.len() - 1)]
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentis_sao_estaveis() {
        let relatorio = RelatorioCarga::novo(10, 9, 1, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        assert_eq!(relatorio.p50_ms, 5);
        assert_eq!(relatorio.p95_ms, 10);
        assert_eq!(relatorio.p99_ms, 10);
        assert_eq!(relatorio.erro_bps(), 1_000);
        assert!(relatorio.json().contains("\"p95_ms\":10"));
    }

    #[test]
    fn relatorio_vazio_nao_divide_por_zero() {
        let relatorio = RelatorioCarga::novo(0, 0, 0, Vec::new());
        assert_eq!(relatorio.p95_ms, 0);
        assert_eq!(relatorio.erro_bps(), 0);
    }

    #[test]
    fn qa_falha_quando_status_diverge() {
        let relatorio = RelatorioQa {
            passos: vec![PassoQa {
                rota: "/health".into(),
                esperado: 200,
                obtido: Some(503),
                latencia_ms: 1,
            }],
            falha: None,
        };
        assert!(!relatorio.passou());
        assert!(relatorio.texto().contains("obtido=503"));
    }
}
