//! Prazo e tradução de erro das consultas de leitura.
//!
//! Leitura não abre transação: cada consulta roda no pool com prazo próprio e devolve o erro do
//! contrato. A tradução separa o banco fora do ar (`503`) de consulta defeituosa (`500`), que é a
//! diferença entre "tente de novo" e "corrija o SQL".

use std::future::Future;
use std::time::Duration;

use crate::acoes::conteudo::ErroConteudo;
use tokio::time::timeout;

/// Prazo de uma consulta de leitura no processo.
pub(crate) const PRAZO: Duration = Duration::from_secs(2);

/// Executa a consulta com prazo, traduzindo estouro e falha para o envelope do contrato.
pub(crate) async fn no_prazo<T, F>(consulta: F) -> Result<T, ErroConteudo>
where
    F: Future<Output = Result<T, sqlx::Error>>,
{
    match timeout(PRAZO, consulta).await {
        Err(_) => Err(ErroConteudo::Prazo),
        Ok(Err(erro)) => Err(de_sqlx(erro)),
        Ok(Ok(valor)) => Ok(valor),
    }
}

/// Falha de conexão/pool é indisponibilidade; o resto é defeito de consulta.
fn de_sqlx(erro: sqlx::Error) -> ErroConteudo {
    match erro {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            ErroConteudo::Indisponivel
        }
        _ => ErroConteudo::Interno,
    }
}

/// Converte o JSON agregado pelo banco em tipo do contrato.
pub(crate) fn de_json<T>(texto: String) -> Result<T, ErroConteudo>
where
    T: serde::de::DeserializeOwned,
{
    serde_json::from_str(&texto).map_err(|_| ErroConteudo::Interno)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn banco_fora_do_ar_e_indisponivel() {
        assert_eq!(de_sqlx(sqlx::Error::PoolClosed), ErroConteudo::Indisponivel);
        assert_eq!(
            de_sqlx(sqlx::Error::PoolTimedOut),
            ErroConteudo::Indisponivel
        );
    }

    #[test]
    fn consulta_defeituosa_nao_e_indisponibilidade() {
        assert_eq!(de_sqlx(sqlx::Error::RowNotFound), ErroConteudo::Interno);
        assert_eq!(
            de_sqlx(sqlx::Error::Protocol("x".into())),
            ErroConteudo::Interno
        );
    }

    #[test]
    fn json_do_banco_invalido_e_erro_interno() {
        let certo: Result<Vec<crate::acoes::conteudo::Teleporte>, _> = de_json("[]".to_string());
        assert_eq!(certo.expect("lista vazia é válida"), Vec::new());
        let errado: Result<Vec<crate::acoes::conteudo::Teleporte>, _> =
            de_json("não é json".to_string());
        assert_eq!(errado.err(), Some(ErroConteudo::Interno));
    }
}
