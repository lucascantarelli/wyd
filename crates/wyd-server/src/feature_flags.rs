//! Feature flags do `wyd-server`.
//!
//! Um flag permite ligar/desligar uma funcionalidade do processo sem rebuild.
//! As flags são lidas de `WYD_SERVER_FEATURES` (lista separada por vírgula):
//!
//! - `login`, `game`, `metrics` e `control` vêm **ligadas** por padrão;
//! - `delivery` também nasce ligada: sem `WYD_DB_URL_GAME` o worker apenas não sobe;
//! - um token com prefixo `!` ou `-` desliga a flag nomeada (ex.: `-login`);
//! - um token sem prefixo liga a flag nomeada (útil para funcionalidades novas,
//!   que nascem desligadas);
//! - tokens desconhecidos são ignorados.
//!
//! Exemplo: `WYD_SERVER_FEATURES=-login,-metrics` sobe o processo sem login
//! CPSock e sem `/metrics`, mantendo o restante.

use std::collections::HashSet;
use std::env;

/// Flag da funcionalidade de login CPSock.
pub const FEATURE_LOGIN: &str = "login";
/// Flag da funcionalidade de jogo (listener TCP de jogo).
pub const FEATURE_GAME: &str = "game";
/// Flag da funcionalidade de métricas (`/metrics`).
pub const FEATURE_METRICS: &str = "metrics";
/// Flag da funcionalidade de controle HTTP interno.
pub const FEATURE_CONTROL: &str = "control";
/// Flag do dreno de `ops.delivery_queue`.
pub const FEATURE_DELIVERY: &str = "delivery";

/// Flags ligadas por padrão.
const DEFAULT_ENABLED: &[&str] = &[
    FEATURE_LOGIN,
    FEATURE_GAME,
    FEATURE_METRICS,
    FEATURE_CONTROL,
    FEATURE_DELIVERY,
];

/// Conjunto de feature flags efetivas do processo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureFlags {
    disabled: HashSet<String>,
    enabled: HashSet<String>,
}

impl FeatureFlags {
    /// Lê as flags de `WYD_SERVER_FEATURES`.
    #[must_use]
    pub fn from_env() -> Self {
        let mut disabled = HashSet::new();
        let mut enabled = HashSet::new();
        if let Ok(raw) = env::var("WYD_SERVER_FEATURES") {
            for token in raw.split(',') {
                let token = token.trim();
                if token.is_empty() {
                    continue;
                }
                if let Some(nome) = token.strip_prefix('!').or_else(|| token.strip_prefix('-')) {
                    let nome = nome.trim().to_lowercase();
                    if !nome.is_empty() {
                        disabled.insert(nome);
                    }
                } else {
                    enabled.insert(token.to_lowercase());
                }
            }
        }
        Self { disabled, enabled }
    }

    /// Constrói a partir de uma lista explícita (útil em testes).
    #[must_use]
    pub fn with_tokens(tokens: &[&str]) -> Self {
        let mut disabled = HashSet::new();
        let mut enabled = HashSet::new();
        for token in tokens {
            let token = token.trim();
            if token.is_empty() {
                continue;
            }
            if let Some(nome) = token.strip_prefix('!').or_else(|| token.strip_prefix('-')) {
                disabled.insert(nome.trim().to_lowercase());
            } else {
                enabled.insert(token.to_lowercase());
            }
        }
        Self { disabled, enabled }
    }

    /// Informa se a flag está ligada.
    #[must_use]
    pub fn is_enabled(&self, flag: &str) -> bool {
        let flag = flag.to_lowercase();
        if self.disabled.contains(&flag) {
            return false;
        }
        if self.enabled.contains(&flag) {
            return true;
        }
        DEFAULT_ENABLED.iter().any(|item| *item == flag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padrao_liga_as_funcionalidades_conhecidas() {
        let flags = FeatureFlags::with_tokens(&[]);
        assert!(flags.is_enabled(FEATURE_LOGIN));
        assert!(flags.is_enabled(FEATURE_GAME));
        assert!(flags.is_enabled(FEATURE_METRICS));
        assert!(flags.is_enabled(FEATURE_CONTROL));
        assert!(flags.is_enabled(FEATURE_DELIVERY));
    }

    #[test]
    fn desliga_com_prefixo() {
        let flags = FeatureFlags::with_tokens(&["-login", "!metrics"]);
        assert!(!flags.is_enabled(FEATURE_LOGIN));
        assert!(!flags.is_enabled(FEATURE_METRICS));
        assert!(flags.is_enabled(FEATURE_GAME));
    }

    #[test]
    fn liga_funcionalidade_nova_explicitamente() {
        let flags = FeatureFlags::with_tokens(&["beta"]);
        assert!(flags.is_enabled("beta"));
        assert!(!flags.is_enabled("gamma"));
    }

    #[test]
    fn ignora_tokens_vazios_e_caixa() {
        let flags = FeatureFlags::with_tokens(&["", "  ", "-LOGIN"]);
        assert!(!flags.is_enabled(FEATURE_LOGIN));
        assert!(flags.is_enabled(FEATURE_GAME));
    }
}
