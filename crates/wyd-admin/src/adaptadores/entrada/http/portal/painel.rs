//! Leitura do painel administrativo do portal (`G2`).
//!
//! Canal, auditoria, revisão, conta, personagem, carteira e contadores. Todas as rotas são `GET`.

use super::{dados, falha, parametro};
use crate::adaptadores::entrada::http::requisicao::dividir;
use crate::adaptadores::entrada::http::resposta::Resposta;
use crate::bootstrap::banco::Banco;
use crate::dominio::portal::erro::ErroPortal;
use crate::dominio::portal::rota::RecursoPortal;

/// Trata a família painel.
pub(super) async fn tratar(
    recurso: &RecursoPortal,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Option<Resposta> {
    let (_, consulta) = dividir(caminho);
    Some(match recurso {
        RecursoPortal::Canais => leitura(banco.portal_canais().await, trace),
        RecursoPortal::Canal { grupo, canal } => match banco.portal_canal(*grupo, *canal).await {
            Ok(Some(valor)) => dados(valor),
            Ok(None) => falha(ErroPortal::Ausente, trace),
            Err(erro) => falha(erro, trace),
        },
        RecursoPortal::Auditoria => leitura(
            banco.portal_auditoria(limite(consulta, 100, 500)).await,
            trace,
        ),
        RecursoPortal::Revisoes => leitura(
            banco.portal_revisoes(limite(consulta, 50, 200)).await,
            trace,
        ),
        RecursoPortal::ContasJogo => leitura(banco.portal_contas_jogo().await, trace),
        RecursoPortal::ContaJogo(id) => match banco.portal_conta_jogo(*id).await {
            Ok(Some(valor)) => dados(valor),
            Ok(None) => falha(ErroPortal::Ausente, trace),
            Err(erro) => falha(erro, trace),
        },
        RecursoPortal::Personagens => leitura(banco.portal_personagens().await, trace),
        RecursoPortal::Economia => leitura(banco.portal_economia().await, trace),
        RecursoPortal::Painel => leitura(banco.portal_painel().await, trace),
        _ => return None,
    })
}

fn leitura(resultado: Result<serde_json::Value, ErroPortal>, trace: &str) -> Resposta {
    match resultado {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}

/// `limit` da consulta, com padrão e teto.
fn limite(consulta: &str, padrao: i64, teto: i64) -> i64 {
    parametro(consulta, "limit")
        .and_then(|texto| texto.parse::<i64>().ok())
        .filter(|valor| *valor > 0)
        .map_or(padrao, |valor| valor.min(teto))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn limite_respeita_padrao_e_teto() {
        assert_eq!(limite("", 100, 500), 100);
        assert_eq!(limite("limit=7", 100, 500), 7);
        assert_eq!(limite("limit=9999", 100, 500), 500);
        assert_eq!(limite("limit=0", 100, 500), 100);
    }
}
