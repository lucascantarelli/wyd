//! expulsao — regra pura do agregado, sem I/O.

use super::*;
use serde_json::{json, Value};

/// Tamanho máximo da nota opcional do kick, em caracteres.
pub const NOTA_MAX: usize = 200;
/// Sessão viva do `wyd-server`, lida do caminho do kick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdSessao(i64);

impl IdSessao {
    /// Aceita só sessão maior que zero.
    #[must_use]
    pub fn novo(id: i64) -> Option<Self> {
        (id > 0).then_some(Self(id))
    }

    /// Valor cru, para o pedido do banco e o ack do controle.
    #[must_use]
    pub fn valor(self) -> i64 {
        self.0
    }
}

/// Corpo de `POST /sessions/{id}/kick`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CorpoKick {
    /// Nota operacional opcional; vai para o log do admin, não para o banco.
    pub note: Option<String>,
}

impl CorpoKick {
    /// Lê o corpo JSON, recusando campo `note` de tipo errado.
    pub fn de_json(texto: &str) -> Result<Self, ErroControle> {
        let valor: Value = serde_json::from_str(texto).map_err(|_| ErroControle::CorpoInvalido)?;
        let objeto = valor.as_object().ok_or(ErroControle::CorpoInvalido)?;
        let note = match objeto.get("note") {
            None | Some(Value::Null) => None,
            Some(Value::String(texto)) => Some(texto.clone()),
            Some(_) => return Err(ErroControle::CorpoInvalido),
        };
        Ok(Self { note })
    }

    /// Valida o limite de 200 caracteres da nota.
    pub fn validar(&self) -> Result<(), ErroControle> {
        if self
            .note
            .as_deref()
            .is_some_and(|nota| nota.chars().count() > NOTA_MAX)
        {
            return Err(ErroControle::RegraViolacao);
        }
        Ok(())
    }
}

/// Estado devolvido no `200` do kick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaKick {
    /// Sessão encerrada.
    pub session_id: i64,
    /// Instante da liberação, em UTC.
    pub released_at: String,
    /// Identificador da linha em `ops.audit_log`.
    pub audit_id: i64,
}

impl RespostaKick {
    /// Serializa o corpo de sucesso do contrato.
    pub fn para_json(&self) -> String {
        json!({
            "session_id": self.session_id,
            "released_at": self.released_at,
            "audit_id": self.audit_id,
        })
        .to_string()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sessao_tipada_recusa_zero_e_negativo() {
        assert_eq!(IdSessao::novo(88).map(IdSessao::valor), Some(88));
        assert_eq!(IdSessao::novo(0), None);
        assert_eq!(IdSessao::novo(-1), None);
    }
}
