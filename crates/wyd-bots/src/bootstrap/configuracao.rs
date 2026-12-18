//! Leitura de configuração do processo (`B3`/`B5`).
//!
//! O bootstrap é o único lugar que lê `WYD_BOTS_*`; o alvo, o perfil e os
//! cenários seguem tipos puros nas camadas internas. As credenciais de teste
//! ficam nesta camada e nunca entram em relatório.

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

/// Credencial de teste de `WYD_BOTS_CONTA` e `WYD_BOTS_SENHA`.
///
/// A mensagem de erro nomeia só a variável assumida, nunca o valor.
pub fn credencial_do_ambiente() -> Result<(String, String), String> {
    let conta =
        std::env::var("WYD_BOTS_CONTA").map_err(|_| String::from("WYD_BOTS_CONTA ausente"))?;
    let senha =
        std::env::var("WYD_BOTS_SENHA").map_err(|_| String::from("WYD_BOTS_SENHA ausente"))?;
    if conta.is_empty() || senha.is_empty() {
        return Err(String::from(
            "WYD_BOTS_CONTA e WYD_BOTS_SENHA precisam ser não vazios",
        ));
    }
    Ok((conta, senha))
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
