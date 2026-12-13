//! CMS do portal (`G2`): notícia, guia e release do launcher.

use super::{corpo, dados, falha};
use crate::adaptadores::entrada::http::resposta::Resposta;
use crate::bootstrap::banco::Banco;
use crate::dominio::portal::corpo::{canal_valido, manifesto_valido, semver_valida, sha256_valido};
use crate::dominio::portal::erro::ErroPortal;
use crate::dominio::portal::rota::RecursoPortal;
use serde_json::json;

/// Teto do texto de notas da release.
const NOTAS_MAX: usize = 20_000;

/// Trata a família CMS.
pub(super) async fn tratar(
    recurso: &RecursoPortal,
    requisicao: &str,
    trace: &str,
    banco: &Banco,
) -> Option<Resposta> {
    Some(match recurso {
        RecursoPortal::Noticias => listar_noticias(trace, banco).await,
        RecursoPortal::Noticia(id) => status_noticia(*id, requisicao, trace, banco).await,
        RecursoPortal::Guias => listar_guias(trace, banco).await,
        RecursoPortal::Guia(id) => status_guia(*id, requisicao, trace, banco).await,
        RecursoPortal::Lancamentos => listar_lancamentos(trace, banco).await,
        RecursoPortal::PublicarLancamento => publicar_lancamento(requisicao, trace, banco).await,
        _ => return None,
    })
}

async fn listar_noticias(trace: &str, banco: &Banco) -> Resposta {
    match banco.portal_noticias().await {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}

async fn status_noticia(id: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let publicar = match publicar(requisicao, trace) {
        Ok(publicar) => publicar,
        Err(resposta) => return resposta,
    };
    match banco.portal_publicar_noticia(id, publicar).await {
        Ok(Some(valor)) => dados(valor),
        Ok(None) => falha(ErroPortal::Ausente, trace),
        Err(erro) => falha(erro, trace),
    }
}

async fn listar_guias(trace: &str, banco: &Banco) -> Resposta {
    match banco.portal_guias().await {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}

async fn status_guia(id: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let publicar = match publicar(requisicao, trace) {
        Ok(publicar) => publicar,
        Err(resposta) => return resposta,
    };
    match banco.portal_publicar_guia(id, publicar).await {
        Ok(Some(valor)) => dados(valor),
        Ok(None) => falha(ErroPortal::Ausente, trace),
        Err(erro) => falha(erro, trace),
    }
}

async fn listar_lancamentos(trace: &str, banco: &Banco) -> Resposta {
    match banco.portal_lancamentos().await {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}

async fn publicar_lancamento(requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (canal, versao, url, hash, person_id) = match (
        corpo.texto("channel"),
        corpo.texto("version"),
        corpo.texto("manifest_url"),
        corpo.texto("manifest_sha256"),
        corpo.inteiro("person_id"),
    ) {
        (Ok(canal), Ok(versao), Ok(url), Ok(hash), Ok(person_id)) => {
            (canal, versao, url, hash, person_id)
        }
        _ => return falha(ErroPortal::Corpo, trace),
    };
    if !canal_valido(canal)
        || !semver_valida(versao)
        || !manifesto_valido(url)
        || !sha256_valido(hash)
        || person_id <= 0
    {
        return falha(ErroPortal::Corpo, trace);
    }
    let notas = corpo.texto_op("notes_md").ok().flatten().unwrap_or("");
    let notas: String = notas.chars().take(NOTAS_MAX).collect();
    match banco
        .portal_publicar_lancamento(canal, versao, url, hash, &notas, person_id)
        .await
    {
        Ok(valor) => Resposta::nova(201, json!({ "data": valor }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

/// Campo `publish` do corpo; ausente é rascunho.
fn publicar(requisicao: &str, trace: &str) -> Result<bool, Resposta> {
    let corpo = corpo(requisicao, trace)?;
    corpo
        .booleano_op("publish")
        .map_err(|erro| falha(erro, trace))
}
