//! Parâmetros puros do dreno de entrega, com defaults e validação.

use std::time::Duration;

/// Intervalo padrão entre passagens do dreno, em milissegundos.
pub const INTERVALO_PADRAO_MS: u64 = 1_000;

/// Lote padrão por passagem do dreno.
pub const LOTE_PADRAO: usize = 64;

/// Ajuste validado do dreno; valor ausente, inválido ou zero cai no padrão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AjusteDreno {
    /// Intervalo entre passagens.
    pub intervalo: Duration,
    /// Teto de linhas por passagem.
    pub lote: usize,
}

impl AjusteDreno {
    /// Interpreta os textos de intervalo e lote, usando os padrões quando necessário.
    #[must_use]
    pub fn de_texto(intervalo: Option<&str>, lote: Option<&str>) -> Self {
        let intervalo_ms = intervalo
            .and_then(|valor| valor.trim().parse::<u64>().ok())
            .filter(|ms| *ms > 0)
            .unwrap_or(INTERVALO_PADRAO_MS);
        let lote = lote
            .and_then(|valor| valor.trim().parse::<usize>().ok())
            .filter(|valor| *valor > 0)
            .unwrap_or(LOTE_PADRAO);
        Self {
            intervalo: Duration::from_millis(intervalo_ms),
            lote,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ausente_ou_invalido_usa_os_padroes() {
        let ajuste = AjusteDreno::de_texto(None, None);
        assert_eq!(ajuste.intervalo, Duration::from_millis(INTERVALO_PADRAO_MS));
        assert_eq!(ajuste.lote, LOTE_PADRAO);

        let invalido = AjusteDreno::de_texto(Some("0"), Some("abc"));
        assert_eq!(
            invalido.intervalo,
            Duration::from_millis(INTERVALO_PADRAO_MS)
        );
        assert_eq!(invalido.lote, LOTE_PADRAO);
    }

    #[test]
    fn valores_validos_com_espacos_sobrepoem_os_padroes() {
        let ajuste = AjusteDreno::de_texto(Some(" 250 "), Some(" 8 "));
        assert_eq!(ajuste.intervalo, Duration::from_millis(250));
        assert_eq!(ajuste.lote, 8);
    }
}
