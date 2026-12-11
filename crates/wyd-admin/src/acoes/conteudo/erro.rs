//! Erro das rotas públicas de leitura (`G1`), no envelope do contrato C4.
//!
//! Leitura não grava, não audita e não reserva chave de idempotência: por isso não há `409` nem
//! `428`. Ausente é `404`, parâmetro fora do contrato é `400`, prazo estourado é `504`, banco
//! indisponível é `503` e falha inesperada de consulta é `500` — bug de SQL não é o mesmo que banco
//! fora do ar.

use crate::contrato::erro::ErroContrato;

/// Falha de uma rota pública de leitura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroConteudo {
    /// Parâmetro ausente, fora da faixa ou fora do tipo (`400`).
    Parametro,
    /// Registro inexistente ou não publicado (`404`).
    Ausente,
    /// Conexão, pool ou rede com o banco falharam (`503`).
    Indisponivel,
    /// A consulta passou do prazo de leitura (`504`).
    Prazo,
    /// Falha inesperada de consulta ou de serialização (`500`).
    Interno,
}

impl ErroContrato for ErroConteudo {
    fn status(&self) -> u16 {
        match self {
            Self::Parametro => 400,
            Self::Ausente => 404,
            Self::Indisponivel => 503,
            Self::Prazo => 504,
            Self::Interno => 500,
        }
    }

    fn codigo(&self) -> &'static str {
        match self {
            Self::Parametro => "ADM_INVALID_BODY",
            Self::Ausente => "ADM_NOT_FOUND",
            Self::Indisponivel => "ADM_DB_UNAVAILABLE",
            Self::Prazo => "ADM_UPSTREAM_TIMEOUT",
            Self::Interno => "ADM_INTERNAL",
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_falha_tem_status_e_codigo_do_contrato() {
        let casos = [
            (ErroConteudo::Parametro, 400, "ADM_INVALID_BODY"),
            (ErroConteudo::Ausente, 404, "ADM_NOT_FOUND"),
            (ErroConteudo::Indisponivel, 503, "ADM_DB_UNAVAILABLE"),
            (ErroConteudo::Prazo, 504, "ADM_UPSTREAM_TIMEOUT"),
            (ErroConteudo::Interno, 500, "ADM_INTERNAL"),
        ];
        for (erro, status, codigo) in casos {
            assert_eq!(erro.status(), status, "{erro:?}");
            assert_eq!(erro.codigo(), codigo, "{erro:?}");
        }
    }
}
