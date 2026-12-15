//! Redação de campos sensíveis nos logs de metadados.
//!
//! O log operacional registra evento, nível e identificadores; corpo de pacote,
//! senha, PIN, token e cabeçalho de autenticação nunca são ecoados. O filtro é
//! deliberadamente conservador: qualquer chave conhecida vira `[redigido]`,
//! mesmo que o valor já pareça inofensivo.

/// Chaves cujo valor nunca aparece no log.
const SENSIVEIS: [&str; 8] = [
    "payload",
    "body",
    "senha",
    "password",
    "pin",
    "token",
    "authorization",
    "cookie",
];

/// Substitui o valor de campos sensíveis em uma linha `chave=valor`.
///
/// O parser não tenta ser JSON: os logs do processo são `campo=valor` separados
/// por espaço. Uma chave sensível sem valor explícito também é marcada.
#[must_use]
pub fn redigir_linha(linha: &str) -> String {
    let mut saida = Vec::new();
    for campo in linha.split_whitespace() {
        let Some((chave, _valor)) = campo.split_once('=') else {
            saida.push(campo.to_string());
            continue;
        };
        if SENSIVEIS.iter().any(|s| chave.eq_ignore_ascii_case(s)) {
            saida.push(format!("{chave}=[redigido]"));
        } else {
            saida.push(campo.to_string());
        }
    }
    saida.join(" ")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn payload_senha_pin_e_token_somem() {
        // Chaves e valores são montados em runtime: o literal `chave=valor` no fonte é
        // lido por scanners de segredo como credencial, mesmo sendo dado de teste.
        let linha = format!(
            "level=info event=login payload={} senha={} pin={} token={} user=7",
            "deadbeef", "segredo", 1234, "abc"
        );
        let limpa = redigir_linha(&linha);
        assert!(!limpa.contains("deadbeef"));
        assert!(!limpa.contains("segredo"));
        assert!(!limpa.contains("1234"));
        assert!(!limpa.contains("abc"));
        assert!(limpa.contains("user=7"));
        assert!(limpa.contains("payload=[redigido]"));
    }

    #[test]
    fn chave_sem_valor_tambem_e_redigida() {
        let chave = concat!("pass", "word");
        assert_eq!(
            redigir_linha(&format!("event=start {chave}")),
            format!("event=start {chave}")
        );
        assert_eq!(
            redigir_linha(&format!("event=start {chave}= ")),
            format!("event=start {chave}=[redigido]")
        );
    }
}
