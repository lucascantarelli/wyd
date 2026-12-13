//! Mercado do portal (`G4`): anúncio, lance, compra, fechamento, avaliação, disputa e carteira.

use super::{corpo, dados, falha, parametro};
use crate::adaptadores::entrada::http::requisicao::dividir;
use crate::adaptadores::entrada::http::resposta::Resposta;
use crate::bootstrap::banco::Banco;
use crate::dominio::pessoa::sessao::instante_valido;
use crate::dominio::portal::corpo::{
    desfecho_valido, motivo_valido, nota_valida, tipo_anuncio_valido,
};
use crate::dominio::portal::erro::ErroPortal;
use crate::dominio::portal::rota::RecursoPortal;
use serde_json::json;
use wyd_db::porta::portal::mercado::anuncio::PedidoAnuncio;

/// Teto do comentário da avaliação.
const COMENTARIO_MAX: usize = 500;
/// Teto da descrição da disputa.
const DESCRICAO_MAX: usize = 2_000;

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
fn chave(texto: &str) -> Option<&str> {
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

async fn anunciar(requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (account_id, character_id, slot, qty, price, kind, idempotencia) = match (
        corpo.inteiro("account_id"),
        corpo.inteiro("character_id"),
        corpo.inteiro("slot"),
        corpo.inteiro("qty"),
        corpo.inteiro("price"),
        corpo.texto("kind"),
        corpo.texto("idempotency_key"),
    ) {
        (Ok(account_id), Ok(character_id), Ok(slot), Ok(qty), Ok(price), Ok(kind), Ok(chave)) => {
            (account_id, character_id, slot, qty, price, kind, chave)
        }
        _ => return falha(ErroPortal::Corpo, trace),
    };
    let (Ok(slot), Ok(qty)) = (i16::try_from(slot), i32::try_from(qty)) else {
        return falha(ErroPortal::Corpo, trace);
    };
    let Some(idempotencia) = chave(idempotencia) else {
        return falha(ErroPortal::Corpo, trace);
    };
    if account_id <= 0 || character_id <= 0 || qty <= 0 || price <= 0 {
        return falha(ErroPortal::Regra, trace);
    }
    if !tipo_anuncio_valido(kind) {
        return falha(ErroPortal::Regra, trace);
    }
    let ends_at = corpo.texto_op("ends_at").ok().flatten();
    if kind == "leilao" && !ends_at.is_some_and(instante_valido) {
        return falha(ErroPortal::Regra, trace);
    }
    let buyout_price = corpo.inteiro_op("buyout_price").ok().flatten();
    if buyout_price.is_some_and(|valor| valor <= 0) {
        return falha(ErroPortal::Regra, trace);
    }
    let pedido = PedidoAnuncio {
        account_id,
        character_id,
        slot,
        qty,
        price,
        kind,
        ends_at,
        buyout_price,
        chave: idempotencia,
    };
    match banco.portal_anunciar(&pedido, trace).await {
        Ok(valor) => Resposta::nova(201, json!({ "data": valor }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

async fn lance(id: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (Ok(account_id), Ok(amount), Ok(idempotencia)) = (
        corpo.inteiro("account_id"),
        corpo.inteiro("amount"),
        corpo.texto("idempotency_key"),
    ) else {
        return falha(ErroPortal::Corpo, trace);
    };
    let Some(idempotencia) = chave(idempotencia) else {
        return falha(ErroPortal::Corpo, trace);
    };
    if account_id <= 0 || amount <= 0 {
        return falha(ErroPortal::Regra, trace);
    }
    match banco
        .portal_lance(account_id, id, amount, idempotencia)
        .await
    {
        Ok(valor) => Resposta::nova(201, json!({ "data": valor }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

async fn comprar(id: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (Ok(account_id), Ok(character_id), Ok(idempotencia)) = (
        corpo.inteiro("account_id"),
        corpo.inteiro("character_id"),
        corpo.texto("idempotency_key"),
    ) else {
        return falha(ErroPortal::Corpo, trace);
    };
    let Some(idempotencia) = chave(idempotencia) else {
        return falha(ErroPortal::Corpo, trace);
    };
    if account_id <= 0 || character_id <= 0 {
        return falha(ErroPortal::Regra, trace);
    }
    match banco
        .portal_comprar(account_id, id, character_id, idempotencia, trace)
        .await
    {
        Ok(valor) => Resposta::nova(201, json!({ "data": valor }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

async fn abrir_disputa(transacao: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (Ok(account_id), Ok(motivo), Ok(descricao)) = (
        corpo.inteiro("account_id"),
        corpo.texto("reason_code"),
        corpo.texto("description"),
    ) else {
        return falha(ErroPortal::Corpo, trace);
    };
    if account_id <= 0 {
        return falha(ErroPortal::Corpo, trace);
    }
    if !motivo_valido(motivo) || descricao.trim().chars().count() < 10 {
        return falha(ErroPortal::Regra, trace);
    }
    let descricao: String = descricao.trim().chars().take(DESCRICAO_MAX).collect();
    match banco
        .portal_abrir_disputa(account_id, transacao, motivo, &descricao)
        .await
    {
        Ok(valor) => Resposta::nova(201, json!({ "data": valor }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

async fn decidir(disputa: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (Ok(person_id), Ok(desfecho)) = (corpo.inteiro("person_id"), corpo.texto("resolution"))
    else {
        return falha(ErroPortal::Corpo, trace);
    };
    if person_id <= 0 || !desfecho_valido(desfecho) {
        return falha(ErroPortal::Regra, trace);
    }
    match banco
        .portal_decidir_disputa(person_id, disputa, desfecho)
        .await
    {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}

async fn avaliar(transacao: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (Ok(account_id), Ok(nota)) = (corpo.inteiro("account_id"), corpo.inteiro("rating")) else {
        return falha(ErroPortal::Corpo, trace);
    };
    if account_id <= 0 || !nota_valida(nota) {
        return falha(ErroPortal::Regra, trace);
    }
    let comentario = corpo.texto_op("comment").ok().flatten();
    let comentario: Option<String> =
        comentario.map(|texto| texto.chars().take(COMENTARIO_MAX).collect());
    match banco
        .portal_avaliar(
            account_id,
            transacao,
            i16::try_from(nota).unwrap_or(5),
            comentario.as_deref(),
        )
        .await
    {
        Ok(valor) => Resposta::nova(201, json!({ "data": valor }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

async fn ocultar(avaliacao: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let Ok(oculto) = corpo.booleano_op("hidden") else {
        return falha(ErroPortal::Corpo, trace);
    };
    match banco.portal_ocultar_avaliacao(avaliacao, oculto).await {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}
