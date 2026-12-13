//! Conta, login e credencial do portal (`G2`/`G5`).
//!
//! O portal confere a senha e o TOTP; o gateway guarda o estado. Nenhuma rota aqui devolve hash de
//! senha para fora do login.

use super::{corpo, dados, falha, parametro};
use crate::adaptadores::entrada::http::requisicao::dividir;
use crate::adaptadores::entrada::http::resposta::Resposta;
use crate::bootstrap::banco::Banco;
use crate::dominio::pessoa::sessao::{hash_valido, instante_valido};
use crate::dominio::portal::corpo::{
    consentimento_valido, email_valido, hash_senha_valido, nome_valido, versao_valida,
};
use crate::dominio::portal::erro::ErroPortal;
use crate::dominio::portal::rota::RecursoPortal;
use serde_json::json;

/// Falhas que a auditoria de login conhece.
const RESULTADOS: [&str; 5] = [
    "ok",
    "bad_secret",
    "blocked",
    "locked",
    "unknown_identifier",
];

/// Trata a família conta/credencial.
pub(super) async fn tratar(
    recurso: &RecursoPortal,
    requisicao: &str,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Option<Resposta> {
    let (_, consulta) = dividir(caminho);
    Some(match recurso {
        RecursoPortal::PessoaCriar => criar(requisicao, trace, banco).await,
        RecursoPortal::PessoaPorEmail => por_email(consulta, trace, banco).await,
        RecursoPortal::LoginFalhou(id) => falhou(*id, requisicao, trace, banco).await,
        RecursoPortal::LoginAceito(id) => aceito(*id, trace, banco).await,
        RecursoPortal::ContaDaPessoa(id) => conta(*id, consulta, trace, banco).await,
        RecursoPortal::Contas(id) => contas(*id, trace, banco).await,
        RecursoPortal::Consentimentos(id) => consentimentos(*id, trace, banco).await,
        RecursoPortal::Consentir(id) => consentir(*id, requisicao, trace, banco).await,
        RecursoPortal::Autenticador(id) => autenticador(*id, trace, banco).await,
        RecursoPortal::PassoAutenticador(id) => passo(*id, requisicao, trace, banco).await,
        RecursoPortal::Tentativa => tentativa(requisicao, trace, banco).await,
        RecursoPortal::VerificarEmail => verificar(requisicao, trace, banco).await,
        RecursoPortal::PedirReset => pedir_reset(requisicao, trace, banco).await,
        RecursoPortal::ConsumirReset => consumir_reset(requisicao, trace, banco).await,
        _ => return None,
    })
}

async fn criar(requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (email, hash, nome, termos, token, expira) = match (
        corpo.texto("email"),
        corpo.texto("password_hash"),
        corpo.texto("display_name"),
        corpo.texto("terms_version"),
        corpo.texto("token_hash"),
        corpo.texto("expires_at"),
    ) {
        (Ok(email), Ok(hash), Ok(nome), Ok(termos), Ok(token), Ok(expira)) => {
            (email, hash, nome, termos, token, expira)
        }
        _ => return falha(ErroPortal::Corpo, trace),
    };
    if !email_valido(email)
        || !hash_senha_valido(hash)
        || !nome_valido(nome)
        || !versao_valida(termos)
        || !hash_valido(token)
        || !instante_valido(expira)
    {
        return falha(ErroPortal::Corpo, trace);
    }
    match banco
        .portal_registrar(email, hash, nome, termos, token, expira)
        .await
    {
        Ok(id) => Resposta::nova(201, json!({ "person_id": id }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

async fn por_email(consulta: &str, trace: &str, banco: &Banco) -> Resposta {
    let Some(email) = parametro(consulta, "email") else {
        return falha(ErroPortal::Corpo, trace);
    };
    if !email_valido(&email) {
        return falha(ErroPortal::Corpo, trace);
    }
    match banco.portal_pessoa_por_email(&email).await {
        Ok(Some(pessoa)) => dados(pessoa),
        Ok(None) => falha(ErroPortal::Ausente, trace),
        Err(erro) => falha(erro, trace),
    }
}

async fn falhou(id: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let (limite, minutos) = match corpo(requisicao, trace) {
        Ok(corpo) => (
            corpo.inteiro_op("limite").ok().flatten().unwrap_or(5),
            corpo.inteiro_op("minutos").ok().flatten().unwrap_or(15),
        ),
        Err(_) => (5, 15),
    };
    let limite = i32::try_from(limite).unwrap_or(5).clamp(1, 50);
    let minutos = i32::try_from(minutos).unwrap_or(15).clamp(1, 1440);
    match banco.portal_login_falhou(id, limite, minutos).await {
        Ok(()) => Resposta::nova(200, "{\"recorded\":true}"),
        Err(erro) => falha(erro, trace),
    }
}

async fn aceito(id: i64, trace: &str, banco: &Banco) -> Resposta {
    match banco.portal_login_aceito(id).await {
        Ok(()) => Resposta::nova(200, "{\"recorded\":true}"),
        Err(erro) => falha(erro, trace),
    }
}

async fn conta(id: i64, consulta: &str, trace: &str, banco: &Banco) -> Resposta {
    let pedida = parametro(consulta, "requested").and_then(|texto| texto.parse::<i64>().ok());
    match banco.portal_conta_da_pessoa(id, pedida).await {
        Ok(Some(conta)) => Resposta::nova(200, json!({ "id": conta }).to_string()),
        Ok(None) => falha(ErroPortal::Conflito, trace),
        Err(erro) => falha(erro, trace),
    }
}

async fn contas(id: i64, trace: &str, banco: &Banco) -> Resposta {
    match banco.portal_contas_da_pessoa(id).await {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}

async fn consentimentos(id: i64, trace: &str, banco: &Banco) -> Resposta {
    match banco.portal_consentimentos(id).await {
        Ok(valor) => dados(valor),
        Err(erro) => falha(erro, trace),
    }
}

async fn consentir(id: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (kind, versao) = match (corpo.texto("kind"), corpo.texto("version")) {
        (Ok(kind), Ok(versao)) => (kind, versao),
        _ => return falha(ErroPortal::Corpo, trace),
    };
    if !consentimento_valido(kind) || !versao_valida(versao) {
        return falha(ErroPortal::Regra, trace);
    }
    match banco.portal_aceitar_consentimento(id, kind, versao).await {
        Ok(criado) => Resposta::nova(200, json!({ "created": criado }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

async fn autenticador(id: i64, trace: &str, banco: &Banco) -> Resposta {
    match banco.portal_autenticador(id).await {
        Ok(Some(valor)) => dados(valor),
        Ok(None) => falha(ErroPortal::Ausente, trace),
        Err(erro) => falha(erro, trace),
    }
}

async fn passo(id: i64, requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (autenticador, step) = match (corpo.inteiro("authenticator_id"), corpo.inteiro("step")) {
        (Ok(autenticador), Ok(step)) if autenticador > 0 && step > 0 => (autenticador, step),
        _ => return falha(ErroPortal::Corpo, trace),
    };
    match banco.portal_marcar_passo(autenticador, step).await {
        Ok(()) => Resposta::nova(200, format!("{{\"marked\":true,\"person_id\":{id}}}")),
        Err(erro) => falha(erro, trace),
    }
}

async fn tentativa(requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (hash, resultado) = match (corpo.texto("identifier_hash"), corpo.texto("result")) {
        (Ok(hash), Ok(resultado)) => (hash, resultado),
        _ => return falha(ErroPortal::Corpo, trace),
    };
    if !hash_valido(hash) || !RESULTADOS.contains(&resultado) {
        return falha(ErroPortal::Corpo, trace);
    }
    let ip = corpo.texto_op("ip").ok().flatten();
    // Auditoria nunca derruba o login: a resposta é a mesma com ou sem gravação.
    let _ = banco.portal_tentativa(hash, ip, resultado).await;
    Resposta::nova(202, "{\"recorded\":true}")
}

async fn verificar(requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let Ok(token) = corpo.texto("token_hash") else {
        return falha(ErroPortal::Corpo, trace);
    };
    if !hash_valido(token) {
        return falha(ErroPortal::Corpo, trace);
    }
    match banco.portal_verificar_email(token).await {
        Ok(verificado) => Resposta::nova(200, json!({ "verified": verificado }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

async fn pedir_reset(requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (email, token, expira) = match (
        corpo.texto("email"),
        corpo.texto("token_hash"),
        corpo.texto("expires_at"),
    ) {
        (Ok(email), Ok(token), Ok(expira)) => (email, token, expira),
        _ => return falha(ErroPortal::Corpo, trace),
    };
    if !email_valido(email) || !hash_valido(token) || !instante_valido(expira) {
        return falha(ErroPortal::Corpo, trace);
    }
    match banco.portal_pedir_reset(email, token, expira).await {
        Ok(emitido) => Resposta::nova(200, json!({ "emitted": emitido }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}

async fn consumir_reset(requisicao: &str, trace: &str, banco: &Banco) -> Resposta {
    let corpo = match corpo(requisicao, trace) {
        Ok(corpo) => corpo,
        Err(resposta) => return resposta,
    };
    let (token, hash) = match (corpo.texto("token_hash"), corpo.texto("password_hash")) {
        (Ok(token), Ok(hash)) => (token, hash),
        _ => return falha(ErroPortal::Corpo, trace),
    };
    if !hash_valido(token) || !hash_senha_valido(hash) {
        return falha(ErroPortal::Corpo, trace);
    }
    match banco.portal_consumir_reset(token, hash).await {
        Ok(trocado) => Resposta::nova(200, json!({ "reset": trocado }).to_string()),
        Err(erro) => falha(erro, trace),
    }
}
