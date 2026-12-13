//! Erro das rotas do gateway do portal.

use crate::dominio::erro::ErroDominio;
use wyd_db::porta::portal::ErroPortalSql;

/// Falha de uma rota do portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroPortal {
    /// Corpo fora do contrato (`400`).
    Corpo,
    /// Regra de negócio recusou o valor (`422`).
    Regra,
    /// Linha ausente (`404`).
    Ausente,
    /// Conflito de estado ou chave repetida (`409`).
    Conflito,
    /// Conexão, pool ou permissão (`503`).
    Indisponivel,
    /// Falha inesperada (`500`).
    Interno,
}

impl ErroPortal {
    /// Traduz o erro da porta de SQL.
    #[must_use]
    pub fn de_sql(erro: ErroPortalSql) -> Self {
        match erro {
            ErroPortalSql::NaoEncontrado => Self::Ausente,
            ErroPortalSql::Conflito => Self::Conflito,
            ErroPortalSql::Regra => Self::Regra,
            ErroPortalSql::Indisponivel => Self::Indisponivel,
            ErroPortalSql::Interno => Self::Interno,
        }
    }
}

impl ErroDominio for ErroPortal {
    fn status(&self) -> u16 {
        match self {
            Self::Corpo => 400,
            Self::Regra => 422,
            Self::Ausente => 404,
            Self::Conflito => 409,
            Self::Indisponivel => 503,
            Self::Interno => 500,
        }
    }

    fn codigo(&self) -> &'static str {
        match self {
            Self::Corpo => "ADM_INVALID_BODY",
            Self::Regra => "ADM_INVALID_REQUEST",
            Self::Ausente => "ADM_NOT_FOUND",
            Self::Conflito => "ADM_CONFLICT",
            Self::Indisponivel => "ADM_DB_UNAVAILABLE",
            Self::Interno => "ADM_INTERNAL",
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_falha_tem_status_e_codigo_do_contrato() {
        for (erro, status, codigo) in [
            (ErroPortal::Corpo, 400, "ADM_INVALID_BODY"),
            (ErroPortal::Regra, 422, "ADM_INVALID_REQUEST"),
            (ErroPortal::Ausente, 404, "ADM_NOT_FOUND"),
            (ErroPortal::Conflito, 409, "ADM_CONFLICT"),
            (ErroPortal::Indisponivel, 503, "ADM_DB_UNAVAILABLE"),
            (ErroPortal::Interno, 500, "ADM_INTERNAL"),
        ] {
            assert_eq!(erro.status(), status, "{erro:?}");
            assert_eq!(erro.codigo(), codigo, "{erro:?}");
        }
    }

    #[test]
    fn sql_do_portal_vira_o_erro_de_borda() {
        assert_eq!(
            ErroPortal::de_sql(ErroPortalSql::NaoEncontrado),
            ErroPortal::Ausente
        );
        assert_eq!(
            ErroPortal::de_sql(ErroPortalSql::Conflito),
            ErroPortal::Conflito
        );
        assert_eq!(
            ErroPortal::de_sql(ErroPortalSql::Indisponivel),
            ErroPortal::Indisponivel
        );
    }
}
