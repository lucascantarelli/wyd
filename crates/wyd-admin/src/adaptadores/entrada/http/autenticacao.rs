//! Autenticação de serviço: token, papel mínimo e cabeçalho de rastro.

use super::requisicao::obter_header;
use super::resposta::{erro_json, Resposta};
use crate::dominio::papel::{tem_papel_minimo, Papel};

pub(super) fn autenticar(
    config: &ConfigAuth,
    requisicao: &str,
    minimo: Papel,
) -> Result<String, Resposta> {
    let authorization = obter_header(requisicao, "authorization");
    match config.verificar_papel(authorization.as_deref(), minimo) {
        // Envelope `error.code` do contrato C4, com o `trace_id` que veio (vazio se faltou).
        Err(ErroAuth::SemToken | ErroAuth::TokenInvalido) => {
            Err(erro_json(401, "ADM_UNAUTHORIZED", &rastro(requisicao)))
        }
        Err(ErroAuth::PapelInsuficiente) => {
            Err(erro_json(403, "ADM_FORBIDDEN", &rastro(requisicao)))
        }
        Ok(_) => match obter_header(requisicao, "x-trace-id")
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
        {
            Some(trace) => Ok(trace),
            None => Err(erro_json(400, "ADM_INVALID_HEADER", &rastro(requisicao))),
        },
    }
}

fn rastro(requisicao: &str) -> String {
    obter_header(requisicao, "x-trace-id").unwrap_or_default()
}

/// Tokens de desenvolvimento e de ambiente (até dois durante a rotação).
pub fn config_padrao() -> ConfigAuth {
    let mut tokens: Vec<(String, Papel)> = vec![
        ("admin-token".into(), Papel::Admin),
        ("admin-token-next".into(), Papel::Admin),
        ("moderator-token".into(), Papel::Moderator),
        ("member-token".into(), Papel::Member),
    ];
    if let Ok(t) = std::env::var("WYD_ADMIN_SERVICE_TOKEN") {
        if !t.trim().is_empty() {
            tokens.push((t.trim().to_string(), Papel::Admin));
        }
    }
    if let Ok(t) = std::env::var("WYD_ADMIN_SERVICE_TOKEN_NEXT") {
        if !t.trim().is_empty() {
            tokens.push((t.trim().to_string(), Papel::Admin));
        }
    }
    if let Ok(t) = std::env::var("WYD_ADMIN_SERVICE_TOKEN_MODERATOR") {
        if !t.trim().is_empty() {
            tokens.push((t.trim().to_string(), Papel::Moderator));
        }
    }
    if let Ok(t) = std::env::var("WYD_ADMIN_SERVICE_TOKEN_MEMBER") {
        if !t.trim().is_empty() {
            tokens.push((t.trim().to_string(), Papel::Member));
        }
    }
    ConfigAuth { tokens }
}

use std::fmt;

/// Erro de autenticação de serviço.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroAuth {
    /// Cabeçalho `Authorization` ausente ou malformado.
    SemToken,
    /// Token não reconhecido.
    TokenInvalido,
    /// Token reconhecido mas papel insuficiente.
    PapelInsuficiente,
}

/// Alias em inglês para [`ErroAuth`].
pub type AuthError = ErroAuth;

impl fmt::Display for ErroAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroAuth::SemToken => write!(f, "sem token"),
            ErroAuth::TokenInvalido => write!(f, "token invalido"),
            ErroAuth::PapelInsuficiente => write!(f, "papel insuficiente"),
        }
    }
}

impl std::error::Error for ErroAuth {}

/// Configuração de tokens aceitos (até dois durante a rotação).
#[derive(Debug, Clone, Default)]
pub struct ConfigAuth {
    /// Pares `(token, papel)` aceitos.
    pub tokens: Vec<(String, Papel)>,
}

/// Alias em inglês para [`ConfigAuth`].
pub type AuthConfig = ConfigAuth;

impl ConfigAuth {
    /// Cria uma configuração a partir de uma lista de pares.
    pub fn new(tokens: Vec<(String, Papel)>) -> Self {
        Self { tokens }
    }

    /// Cria uma configuração com um único token.
    pub fn com_token(token: impl Into<String>, papel: Papel) -> Self {
        Self {
            tokens: vec![(token.into(), papel)],
        }
    }

    /// Alias em inglês para [`ConfigAuth::com_token`].
    pub fn with_token(token: impl Into<String>, role: Papel) -> Self {
        Self::com_token(token, role)
    }

    /// Verifica o cabeçalho `Authorization: Bearer <token>` em tempo constante.
    ///
    /// Retorna o papel do token quando aceito. Rotas administrativas exigem
    /// [`Papel::Admin`]; `Moderator` e `Member` resultam em
    /// [`ErroAuth::PapelInsuficiente`]. Para exigir outro mínimo, use
    /// [`ConfigAuth::verificar_papel`].
    pub fn verificar(&self, authorization: Option<&str>) -> Result<Papel, ErroAuth> {
        self.verificar_papel(authorization, Papel::Admin)
    }

    /// Verifica o token exigindo o papel mínimo `minimo`.
    ///
    /// O papel vem do token, nunca do corpo; `Admin` atende qualquer mínimo,
    /// `Moderator` atende moderação e `Member` só atende `Member`.
    pub fn verificar_papel(
        &self,
        authorization: Option<&str>,
        minimo: Papel,
    ) -> Result<Papel, ErroAuth> {
        let token = authorization
            .and_then(|h| {
                h.trim()
                    .strip_prefix("Bearer ")
                    .or_else(|| h.trim().strip_prefix("bearer "))
            })
            .map(str::trim)
            .ok_or(ErroAuth::SemToken)?;
        if token.is_empty() {
            return Err(ErroAuth::SemToken);
        }
        let mut encontrado: Option<Papel> = None;
        for (aceito, papel) in &self.tokens {
            if const_eq(aceito.as_bytes(), token.as_bytes()) {
                encontrado = Some(*papel);
            }
        }
        let papel = encontrado.ok_or(ErroAuth::TokenInvalido)?;
        if !tem_papel_minimo(papel, minimo) {
            return Err(ErroAuth::PapelInsuficiente);
        }
        Ok(papel)
    }

    /// Alias em inglês para [`ConfigAuth::verificar`].
    pub fn verify(&self, authorization: Option<&str>) -> Result<Papel, ErroAuth> {
        self.verificar(authorization)
    }
}

/// Alias em inglês para [`ConfigAuth::verificar`].
pub fn verify(config: &ConfigAuth, authorization: Option<&str>) -> Result<Papel, ErroAuth> {
    config.verificar(authorization)
}

/// Verifica um token diretamente contra uma lista de tokens aceitos.
pub fn verificar_token(
    tokens: &[(String, Papel)],
    authorization: Option<&str>,
) -> Result<Papel, ErroAuth> {
    ConfigAuth {
        tokens: tokens.to_vec(),
    }
    .verificar(authorization)
}

/// Extrai o valor do cabeçalho `X-Trace-Id` (case-insensitive) de uma requisição.
pub fn extrair_trace_id(requisicao: &str) -> Option<String> {
    for linha in requisicao.lines() {
        if let Some((nome, valor)) = linha.split_once(':') {
            if nome.trim().eq_ignore_ascii_case("x-trace-id") {
                let v = valor.trim();
                if !v.is_empty() {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

/// Alias em inglês para [`extrair_trace_id`].
pub fn trace_id(requisicao: &str) -> Option<String> {
    extrair_trace_id(requisicao)
}

/// Comparação em tempo constante de dois slices de bytes.
fn const_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod testes {
    use crate::dominio::papel::Papel;

    use super::*;

    #[test]
    fn token_admin_aceito() {
        let cfg = ConfigAuth::com_token("segredo", Papel::Admin);
        assert_eq!(cfg.verificar(Some("Bearer segredo")).unwrap(), Papel::Admin);
    }

    #[test]
    fn sem_token_401() {
        let cfg = ConfigAuth::com_token("segredo", Papel::Admin);
        assert_eq!(cfg.verificar(None), Err(ErroAuth::SemToken));
        assert_eq!(cfg.verificar(Some("")), Err(ErroAuth::SemToken));
    }

    #[test]
    fn token_invalido() {
        let cfg = ConfigAuth::com_token("segredo", Papel::Admin);
        assert_eq!(
            cfg.verificar(Some("Bearer outro")),
            Err(ErroAuth::TokenInvalido)
        );
    }

    #[test]
    fn member_insuficiente() {
        let cfg = ConfigAuth::com_token("membro", Papel::Member);
        assert_eq!(
            cfg.verificar(Some("Bearer membro")),
            Err(ErroAuth::PapelInsuficiente)
        );
    }

    #[test]
    fn rotacao_dois_tokens() {
        let cfg = ConfigAuth::new(vec![
            ("antigo".into(), Papel::Admin),
            ("novo".into(), Papel::Admin),
        ]);
        assert!(cfg.verificar(Some("Bearer antigo")).is_ok());
        assert!(cfg.verificar(Some("Bearer novo")).is_ok());
    }

    #[test]
    fn moderador_atende_moderacao_mas_nao_admin() {
        let cfg = ConfigAuth::com_token("mod", Papel::Moderator);
        assert_eq!(
            cfg.verificar_papel(Some("Bearer mod"), Papel::Moderator),
            Ok(Papel::Moderator)
        );
        assert_eq!(
            cfg.verificar_papel(Some("Bearer mod"), Papel::Admin),
            Err(ErroAuth::PapelInsuficiente)
        );
    }

    #[test]
    fn trace_id_extraido() {
        let req = "GET /x HTTP/1.1\r\nX-Trace-Id: abc-123\r\n";
        assert_eq!(extrair_trace_id(req), Some("abc-123".to_string()));
    }
}
