//! Configuração e limites da sessão de captura ECAP.

use std::path::PathBuf;
use std::time::Duration;

/// Configuração de uma sessão de captura.
#[derive(Debug, Clone)]
pub struct Config {
    /// Raiz fora do repositório.
    pub capture_root: PathBuf,
    /// Peer loopback (`127.0.0.1:<porta>`).
    pub peer: String,
    /// Cenário (`A1`, `A2`, `B`, `C`).
    pub scenario: String,
    /// Sessão.
    pub session_id: String,
    /// Caminho do cliente (bruto fora do git).
    pub client_path: String,
    /// SHA-256 do cliente.
    pub client_sha256: String,
    /// Tamanho do cliente.
    pub client_size: u64,
    /// Operador.
    pub operator: String,
    /// Endereço do canal de controle (vazio quando não há).
    pub control: String,
    /// Endereço literal de escuta, só loopback (`127.0.0.1:0` ou `127.0.0.1:8281`).
    pub listen: String,
}

impl Config {
    /// Limites da spec §2: 30 s sem cliente, 120 s de sessão, 20 s ociosa.
    ///
    /// A captura manual com o cliente 7662 precisa de mais tempo (UAC, login e clique em
    /// `Conectar`), então os três aceitam override por ambiente; ausente ou inválido, vale o padrão
    /// da spec.
    pub fn limites() -> (Duration, Duration, Duration) {
        (
            limite_de("WYD_CAPTURE_SEM_CLIENTE_SECS", 30),
            limite_de("WYD_CAPTURE_MAX_SESSAO_SECS", 120),
            limite_de("WYD_CAPTURE_OCIOSO_SECS", 20),
        )
    }
}

/// Um limite: ambiente com inteiro de segundos `>= 1` ou o padrão da spec.
fn limite_de(nome: &str, padrao: u64) -> Duration {
    limite(std::env::var(nome).ok().as_deref(), padrao)
}

/// Interpreta o override; valor vazio, não numérico ou zero cai no padrão.
fn limite(valor: Option<&str>, padrao: u64) -> Duration {
    valor
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|v| *v >= 1)
        .map(Duration::from_secs)
        .unwrap_or_else(|| Duration::from_secs(padrao))
}

#[cfg(test)]
mod testes {
    use std::time::Duration;

    use super::limite;

    #[test]
    fn limite_usa_override_valido_ou_padrao() {
        assert_eq!(limite(Some("900"), 30), Duration::from_secs(900));
        assert_eq!(limite(Some(" 7 "), 30), Duration::from_secs(7));
        assert_eq!(limite(None, 30), Duration::from_secs(30));
        assert_eq!(limite(Some("0"), 30), Duration::from_secs(30));
        assert_eq!(limite(Some("abc"), 30), Duration::from_secs(30));
        assert_eq!(limite(Some(""), 30), Duration::from_secs(30));
    }
}
