//! Relatórios de execução (`RF-BOT-004`) sem payload e sem PII.
//!
//! O relatório carrega contagem, latências e aprovação; o formato texto/JSON e
//! o hash ficam nos adaptadores em [`crate::adaptador::relatorio`] (`B4`).
//! Nenhum corpo de resposta, cabeçalho de autenticação ou identificador de
//! jogador entra no artefato. A avaliação de aprovação é pura e vive em
//! [`crate::dominio::veredito`].

pub use crate::modelo::passo::PassoQa;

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
}

/// Resultado de um cenário de QA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatorioQa {
    /// Passos executados.
    pub passos: Vec<PassoQa>,
    /// Falha encontrada, se houver.
    pub falha: Option<String>,
}

impl RelatorioQa {
    /// Cenário passou?
    #[must_use]
    pub fn passou(&self) -> bool {
        crate::dominio::veredito::qa_passou(&self.passos, self.falha.as_deref())
    }
}

/// Resultado do cenário de login CPSock (`B5`), sem conta nem senha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatorioLogin {
    /// `true` quando o roteiro espera aceite; `false` quando espera recusa.
    pub esperado_aceito: bool,
    /// Desfecho observado; `None` quando houve erro de transporte ou protocolo.
    pub obtido_aceito: Option<bool>,
    /// Latência em milissegundos.
    pub latencia_ms: u64,
    /// Falha encontrada, se houver.
    pub falha: Option<String>,
}

impl RelatorioLogin {
    /// Cenário passou?
    #[must_use]
    pub fn passou(&self) -> bool {
        crate::dominio::veredito::login_aprovado(
            self.esperado_aceito,
            self.obtido_aceito,
            self.falha.as_deref(),
        )
    }
}

/// Resultado do cenário de movimento CPSock (`B5`), sem conta nem senha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatorioMovimento {
    /// `true` quando o roteiro espera o passo concluído; `false` quando espera recusa.
    pub esperado_concluido: bool,
    /// Desfecho observado; `None` quando houve erro de transporte ou protocolo.
    pub obtido_concluido: Option<bool>,
    /// `ClientTick` ecoado, quando o passo foi concluído.
    pub tick: Option<u32>,
    /// Posição resultante em X, quando o passo foi concluído.
    pub pos_x: Option<i16>,
    /// Posição resultante em Y, quando o passo foi concluído.
    pub pos_y: Option<i16>,
    /// Latência em milissegundos.
    pub latencia_ms: u64,
    /// Falha encontrada, se houver.
    pub falha: Option<String>,
}

impl RelatorioMovimento {
    /// Cenário passou?
    #[must_use]
    pub fn passou(&self) -> bool {
        crate::dominio::veredito::movimento_aprovado(
            self.esperado_concluido,
            self.obtido_concluido,
            self.falha.as_deref(),
        )
    }
}

fn percentil(ordenadas: &[u64], p: usize) -> u64 {
    if ordenadas.is_empty() {
        return 0;
    }
    let indice = (ordenadas.len() * p).div_ceil(100).saturating_sub(1);
    ordenadas[indice.min(ordenadas.len() - 1)]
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
    }

    #[test]
    fn login_e_movimento_aprovam_so_com_desfecho_esperado() {
        let login = RelatorioLogin {
            esperado_aceito: false,
            obtido_aceito: Some(false),
            latencia_ms: 2,
            falha: None,
        };
        assert!(login.passou());
        let movimento = RelatorioMovimento {
            esperado_concluido: true,
            obtido_concluido: Some(true),
            tick: Some(7),
            pos_x: Some(1),
            pos_y: Some(2),
            latencia_ms: 3,
            falha: None,
        };
        assert!(movimento.passou());
        assert!(!RelatorioMovimento {
            obtido_concluido: Some(false),
            ..movimento
        }
        .passou());
    }
}
