//! Veredito puro de QA, carga e convivência (`B2`).

use crate::modelo::expectativa::Expectativa;
use crate::modelo::passo::PassoQa;

/// A expectativa foi cumprida pelo status obtido?
#[must_use]
pub fn expectativa_cumprida(expectativa: Expectativa, obtido: Option<u16>) -> bool {
    obtido == Some(expectativa.status)
}

/// O relatório de QA passou?
#[must_use]
pub fn qa_passou(passos: &[PassoQa], falha: Option<&str>) -> bool {
    falha.is_none()
        && passos
            .iter()
            .all(|passo| expectativa_cumprida(Expectativa::status(passo.esperado), passo.obtido))
}

/// A carga passou? Exige zero erros e p95 dentro do limite, quando houver limite.
#[must_use]
pub fn carga_aprovada(erros: usize, p95_ms: u64, limite_p95_ms: Option<u64>) -> bool {
    erros == 0 && limite_p95_ms.is_none_or(|limite| p95_ms <= limite)
}

/// A convivência passou? Exige zero clientes falhos.
#[must_use]
pub fn convivencia_aprovada(falhos: usize) -> bool {
    falhos == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passo(esperado: u16, obtido: Option<u16>) -> PassoQa {
        PassoQa {
            rota: "/health".to_string(),
            esperado,
            obtido,
            latencia_ms: 1,
        }
    }

    #[test]
    fn expectativa_aceita_somente_status_igual() {
        assert!(expectativa_cumprida(Expectativa::status(200), Some(200)));
        assert!(!expectativa_cumprida(Expectativa::status(200), Some(503)));
        assert!(!expectativa_cumprida(Expectativa::status(200), None));
    }

    #[test]
    fn qa_reprova_com_falha_ou_divergencia() {
        assert!(qa_passou(&[passo(200, Some(200))], None));
        assert!(!qa_passou(&[passo(200, Some(503))], None));
        assert!(!qa_passou(&[passo(200, Some(200))], Some("erro")));
    }

    #[test]
    fn carga_reprova_por_erro_ou_p95_acima() {
        assert!(carga_aprovada(0, 100, None));
        assert!(carga_aprovada(0, 100, Some(100)));
        assert!(!carga_aprovada(0, 101, Some(100)));
        assert!(!carga_aprovada(1, 100, None));
    }

    #[test]
    fn convivencia_reprova_com_falho() {
        assert!(convivencia_aprovada(0));
        assert!(!convivencia_aprovada(1));
    }
}
