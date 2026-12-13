//! Mercado do portal (`G4`): anúncio, lance, compra, fechamento, avaliação, disputa e carteira.

use super::{dados, falha, parametro};

mod escrita;
use crate::adaptadores::entrada::http::requisicao::dividir;
use crate::adaptadores::entrada::http::resposta::Resposta;
use crate::bootstrap::banco::Banco;
use crate::dominio::portal::corpo::tipo_anuncio_valido;
use crate::dominio::portal::erro::ErroPortal;
use crate::dominio::portal::rota::RecursoPortal;
use escrita::{abrir_disputa, anunciar, avaliar, comprar, decidir, lance, ocultar};
use serde_json::json;

/// Trata a família mercado.
pub(super) async fn tratar(
    recurso: &RecursoPortal,
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Option<Resposta> {
    let (_, consulta) = dividir(caminho);
    Some(match recurso {
        RecursoPortal::Anuncios => anuncios(consulta, trace, banco).await,
        RecursoPortal::Anuncio(id) => match banco.portal_anuncio(*id).await {
            Ok(Some(valor)) => dados(valor),
            Ok(None) => falha(ErroPortal::Ausente, trace),
            Err(erro) => falha(erro, trace),
        },
        RecursoPortal::Anunciar => anunciar(requisicao, trace, banco).await,
        RecursoPortal::Lance(id) => lance(*id, requisicao, trace, banco).await,
        RecursoPortal::Comprar(id) => comprar(*id, requisicao, trace, banco).await,
        RecursoPortal::Fechar(id) => match banco.portal_fechar(*id, trace).await {
            Ok(valor) => dados(valor),
            Err(erro) => falha(erro, trace),
        },
        RecursoPortal::FecharVencidos => {
            let limite = parametro(consulta, "limit")
                .and_then(|texto| texto.parse::<i64>().ok())
                .filter(|valor| *valor > 0)
                .map_or(50, |valor| valor.min(200));
            match banco.portal_fechar_vencidos(limite).await {
                Ok(valor) => dados(valor),
                Err(erro) => falha(erro, trace),
            }
        }
        RecursoPortal::MeusAnuncios(id) => leitura(banco.portal_meus_anuncios(*id).await, trace),
        RecursoPortal::Carteira(id) => leitura(banco.portal_carteira(*id).await, trace),
        RecursoPortal::Extrato(id) => {
            let limite = parametro(consulta, "limit")
                .and_then(|texto| texto.parse::<i64>().ok())
                .filter(|valor| *valor > 0)
                .map_or(50, |valor| valor.min(200));
            leitura(banco.portal_extrato(*id, limite).await, trace)
        }
        RecursoPortal::Reputacao(id) => leitura(banco.portal_reputacao(*id).await, trace),
        RecursoPortal::Notificacoes(id) => match banco.portal_notificacoes(*id).await {
            Ok((itens, nao_lidas)) => Resposta::nova(
                200,
                json!({ "items": itens, "unread": nao_lidas }).to_string(),
            ),
            Err(erro) => falha(erro, trace),
        },
        RecursoPortal::Lidas(id) => match banco.portal_marcar_lidas(*id).await {
            Ok(lidas) => Resposta::nova(200, json!({ "read": lidas }).to_string()),
            Err(erro) => falha(erro, trace),
        },
        RecursoPortal::DisputasDaConta(id) => {
            leitura(banco.portal_disputas(Some(*id)).await, trace)
        }
        RecursoPortal::Disputas => leitura(banco.portal_disputas(None).await, trace),
        RecursoPortal::AbrirDisputa(id) => abrir_disputa(*id, requisicao, trace, banco).await,
        RecursoPortal::DecidirDisputa(id) => decidir(*id, requisicao, trace, banco).await,
        RecursoPortal::Avaliar(id) => avaliar(*id, requisicao, trace, banco).await,
        RecursoPortal::OcultarAvaliacao(id) => ocultar(*id, requisicao, trace, banco).await,
        _ => return None,
    })
}

fn leitura(resultado: Result<serde_json::Value, ErroPortal>, trace: &str) -> Resposta {
    match resultado {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}

/// Chave de idempotência do corpo, no formato de `ops.idempotency_record`.
pub(super) fn chave(texto: &str) -> Option<&str> {
    ((16..=64).contains(&texto.len())
        && texto
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'))
    .then_some(texto)
}

async fn anuncios(consulta: &str, trace: &str, banco: &Banco) -> Resposta {
    let kind = parametro(consulta, "kind");
    let q = parametro(consulta, "q");
    let sort = parametro(consulta, "sort");
    if kind
        .as_deref()
        .is_some_and(|valor| !tipo_anuncio_valido(valor))
    {
        return falha(ErroPortal::Regra, trace);
    }
    match banco
        .portal_anuncios(kind.as_deref(), q.as_deref(), sort.as_deref())
        .await
    {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}
