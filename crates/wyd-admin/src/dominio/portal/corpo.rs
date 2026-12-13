//! Leitura de corpo e regras de formato do portal.
//!
//! O portal já valida no cliente; aqui a mesma regra roda de novo, porque o gateway não confia em
//! quem chama. Tudo é puro: recebe texto e devolve valor ou [`ErroPortal::Corpo`].

use super::erro::ErroPortal;
use serde_json::Value;

/// Corpo JSON já decodificado.
pub struct Corpo(Value);

impl Corpo {
    /// Decodifica o corpo; objeto é obrigatório.
    ///
    /// # Errors
    ///
    /// [`ErroPortal::Corpo`] quando o texto não é um objeto JSON.
    pub fn ler(texto: &str) -> Result<Self, ErroPortal> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroPortal::Corpo)?;
        if !valor.is_object() {
            return Err(ErroPortal::Corpo);
        }
        Ok(Self(valor))
    }

    /// Texto obrigatório e não vazio.
    ///
    /// # Errors
    ///
    /// [`ErroPortal::Corpo`] quando o campo falta ou não é texto vazio.
    pub fn texto(&self, campo: &str) -> Result<&str, ErroPortal> {
        match self.texto_op(campo)? {
            Some(texto) if !texto.trim().is_empty() => Ok(texto),
            _ => Err(ErroPortal::Corpo),
        }
    }

    /// Texto opcional; campo ausente ou nulo vira `None`.
    ///
    /// # Errors
    ///
    /// [`ErroPortal::Corpo`] quando o campo existe e não é texto.
    pub fn texto_op(&self, campo: &str) -> Result<Option<&str>, ErroPortal> {
        match self.0.get(campo) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(texto)) => Ok(Some(texto)),
            Some(_) => Err(ErroPortal::Corpo),
        }
    }

    /// Inteiro obrigatório.
    ///
    /// # Errors
    ///
    /// [`ErroPortal::Corpo`] quando o campo falta ou não é inteiro.
    pub fn inteiro(&self, campo: &str) -> Result<i64, ErroPortal> {
        self.0
            .get(campo)
            .and_then(Value::as_i64)
            .ok_or(ErroPortal::Corpo)
    }

    /// Inteiro opcional.
    ///
    /// # Errors
    ///
    /// [`ErroPortal::Corpo`] quando o campo existe e não é inteiro.
    pub fn inteiro_op(&self, campo: &str) -> Result<Option<i64>, ErroPortal> {
        match self.0.get(campo) {
            None | Some(Value::Null) => Ok(None),
            Some(valor) => valor.as_i64().map(Some).ok_or(ErroPortal::Corpo),
        }
    }

    /// Booleano opcional; ausente vira `false`.
    ///
    /// # Errors
    ///
    /// [`ErroPortal::Corpo`] quando o campo existe e não é booleano.
    pub fn booleano_op(&self, campo: &str) -> Result<bool, ErroPortal> {
        match self.0.get(campo) {
            None | Some(Value::Null) => Ok(false),
            Some(valor) => valor.as_bool().ok_or(ErroPortal::Corpo),
        }
    }
}

/// E-mail com `@` e dentro do teto de 254 caracteres.
#[must_use]
pub fn email_valido(email: &str) -> bool {
    let texto = email.trim();
    texto.len() <= 254
        && texto.split_once('@').is_some_and(|(local, dominio)| {
            !local.is_empty() && dominio.contains('.') && !dominio.starts_with('.')
        })
}

/// Hash de senha no formato Argon2, o único que o banco aceita.
#[must_use]
pub fn hash_senha_valido(hash: &str) -> bool {
    hash.starts_with("$argon2") && hash.len() <= 255
}

/// Nome de exibição de 1 a 80 caracteres.
#[must_use]
pub fn nome_valido(nome: &str) -> bool {
    let tamanho = nome.trim().chars().count();
    (1..=80).contains(&tamanho)
}

/// Versão de termo ou privacidade de 1 a 40 caracteres.
#[must_use]
pub fn versao_valida(versao: &str) -> bool {
    (1..=40).contains(&versao.trim().chars().count())
}

/// Consentimento conhecido.
#[must_use]
pub fn consentimento_valido(kind: &str) -> bool {
    matches!(kind, "terms" | "privacy")
}

/// Canal do launcher.
#[must_use]
pub fn canal_valido(canal: &str) -> bool {
    matches!(canal, "stable" | "beta")
}

/// Semver `X.Y.Z` com sufixo opcional.
#[must_use]
pub fn semver_valida(versao: &str) -> bool {
    let (base, sufixo) = match versao.split_once('-') {
        Some((base, sufixo)) => (base, Some(sufixo)),
        None => (versao, None),
    };
    let partes: Vec<&str> = base.split('.').collect();
    let base_ok = partes.len() == 3
        && partes
            .iter()
            .all(|parte| !parte.is_empty() && parte.bytes().all(|b| b.is_ascii_digit()));
    let sufixo_ok = sufixo.is_none_or(|texto| {
        !texto.is_empty()
            && texto
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.')
    });
    base_ok && sufixo_ok
}

/// Manifesto em HTTPS.
#[must_use]
pub fn manifesto_valido(url: &str) -> bool {
    url.starts_with("https://") && url.len() > "https://".len()
}

/// SHA-256 em 64 dígitos hexadecimais minúsculos.
#[must_use]
pub fn sha256_valido(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Tipo de anúncio.
#[must_use]
pub fn tipo_anuncio_valido(kind: &str) -> bool {
    matches!(kind, "venda" | "leilao")
}

/// Nota de avaliação de 1 a 5.
#[must_use]
pub fn nota_valida(nota: i64) -> bool {
    (1..=5).contains(&nota)
}

/// Motivo de disputa conhecido.
#[must_use]
pub fn motivo_valido(motivo: &str) -> bool {
    matches!(
        motivo,
        "nao_recebido" | "divergente" | "cobranca_indevida" | "outro"
    )
}

/// Desfecho da disputa.
#[must_use]
pub fn desfecho_valido(desfecho: &str) -> bool {
    matches!(desfecho, "resolvida_comprador" | "resolvida_vendedor")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corpo_le_campos_tipados() {
        let corpo = Corpo::ler(r#"{"id":7,"nome":"ana","flag":true,"nulo":null}"#).expect("corpo");
        assert_eq!(corpo.inteiro("id"), Ok(7));
        assert_eq!(corpo.texto("nome"), Ok("ana"));
        assert_eq!(corpo.texto_op("nulo"), Ok(None));
        assert_eq!(corpo.inteiro_op("nulo"), Ok(None));
        assert!(corpo.booleano_op("flag").expect("flag"));
        assert_eq!(corpo.inteiro("nome"), Err(ErroPortal::Corpo));
        assert_eq!(corpo.texto("id"), Err(ErroPortal::Corpo));
    }

    #[test]
    fn corpo_recusa_o_que_nao_e_objeto() {
        assert_eq!(Corpo::ler("[]").err(), Some(ErroPortal::Corpo));
        assert_eq!(Corpo::ler("nao json").err(), Some(ErroPortal::Corpo));
    }

    #[test]
    fn email_e_hash_seguem_o_contrato() {
        assert!(email_valido("ana@wyd.dev"));
        assert!(!email_valido("ana"));
        assert!(!email_valido("ana@local"));
        assert!(hash_senha_valido(
            "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ"
        ));
        assert!(!hash_senha_valido("senha"));
    }

    #[test]
    fn semver_exige_tres_numeros() {
        assert!(semver_valida("1.2.3"));
        assert!(semver_valida("1.2.3-beta.1"));
        assert!(!semver_valida("1.2"));
        assert!(!semver_valida("1.2.3-BETA"));
    }

    #[test]
    fn release_exige_https_e_sha256() {
        assert!(manifesto_valido("https://cdn.wyd.dev/launcher.json"));
        assert!(!manifesto_valido("http://cdn.wyd.dev/launcher.json"));
        assert!(sha256_valido(&"a".repeat(64)));
        assert!(!sha256_valido(&"A".repeat(64)));
    }

    #[test]
    fn vocabulario_do_mercado() {
        assert!(tipo_anuncio_valido("leilao"));
        assert!(!tipo_anuncio_valido("troca"));
        assert!(nota_valida(5));
        assert!(!nota_valida(0));
        assert!(motivo_valido("divergente"));
        assert!(desfecho_valido("resolvida_vendedor"));
        assert!(consentimento_valido("privacy"));
    }
}
