//! Leitura de configuração do processo (`B3`).
//!
//! O bootstrap é o único lugar que lê `WYD_BOTS_*`; o alvo e o perfil seguem
//! tipos puros nas camadas internas. Nenhum segredo de jogador entra aqui.

use crate::porta::ambiente::Alvo;

/// Alvo local padrão do `wyd-server`.
pub const ALVO_PADRAO: &str = "127.0.0.1:7100";

/// Alvo de `WYD_BOTS_ALVO`, ou o padrão do processo quando a variável falta.
pub fn alvo_do_ambiente() -> Result<Alvo, String> {
    let valor = std::env::var("WYD_BOTS_ALVO").unwrap_or_else(|_| String::from(ALVO_PADRAO));
    Alvo::parse(&valor)
}

/// Conexões de `WYD_BOTS_CONEXOES`; o padrão é de quem chama.
#[must_use]
pub fn conexoes_do_ambiente(padrao: usize) -> usize {
    std::env::var("WYD_BOTS_CONEXOES")
        .ok()
        .and_then(|valor| valor.parse().ok())
        .unwrap_or(padrao)
}

/// Limite opcional de p95 em milissegundos de `WYD_BOTS_P95_MS`.
#[must_use]
pub fn limite_p95_do_ambiente() -> Option<u64> {
    std::env::var("WYD_BOTS_P95_MS")
        .ok()
        .and_then(|valor| valor.parse().ok())
}

#[cfg(test)]
mod tests {

    use crate::modelo::cenario::PerfilCarga;

    #[test]
    fn perfil_padrao_e_valido() {
        assert!(PerfilCarga::referencia().validar().is_ok());
        assert_eq!(PerfilCarga::referencia().validar().unwrap().conexoes, 32);
    }

    #[test]
    fn valores_invalidos_sao_recusados() {
        assert!(PerfilCarga {
            conexoes: 0,
            ..PerfilCarga::referencia()
        }
        .validar()
        .is_err());
        assert!(PerfilCarga {
            timeout_ms: 0,
            ..PerfilCarga::referencia()
        }
        .validar()
        .is_err());
    }
}
