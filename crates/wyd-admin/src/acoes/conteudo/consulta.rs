//! Parâmetros das rotas públicas de leitura: faixa de `limit`, termo de `q` e formato de `category`.
//!
//! A faixa mora aqui, e não no SQL: `limit` fora de 1–100 é recusado (`400`), em vez de truncado em
//! silêncio. A busca também é preparada aqui — o termo do usuário vira padrão `LIKE` com os curingas
//! escapados, para `%` e `_` procurarem o caractere e não qualquer coisa.

use crate::parametros::Parametros;

use super::erro::ErroConteudo;

/// Menor `limit` aceito.
pub const LIMITE_MIN: i64 = 1;
/// Maior `limit` aceito; acima disso a rota recusa em vez de truncar.
pub const LIMITE_MAX: i64 = 100;
/// `limit` usado quando o parâmetro não vem.
pub const LIMITE_PADRAO: i64 = 20;
/// Menor termo aceito pela busca; abaixo disso a lista volta vazia, sem erro.
pub const BUSCA_MIN: usize = 2;
/// Teto de linhas de cada bloco da busca.
pub const BUSCA_LIMITE: i64 = 20;
/// Maior `category` aceito, igual ao `CHECK` de `portal.guide`.
pub const CATEGORIA_MAX: usize = 32;

/// Lê `limit`, com o padrão e a faixa do contrato.
pub fn limite(consulta: &str) -> Result<i64, ErroConteudo> {
    match Parametros::de(consulta).valor("limit") {
        None => Ok(LIMITE_PADRAO),
        Some(valor) => valor
            .parse::<i64>()
            .ok()
            .filter(|limite| (LIMITE_MIN..=LIMITE_MAX).contains(limite))
            .ok_or(ErroConteudo::Parametro),
    }
}

/// Lê `q` da busca, já decodificado.
pub fn termo(consulta: &str) -> String {
    Parametros::de(consulta).valor("q").unwrap_or_default()
}

/// Lê `category` dos guias; ausente ou vazio significa todas as categorias.
pub fn categoria(consulta: &str) -> Result<Option<String>, ErroConteudo> {
    match Parametros::de(consulta).valor("category") {
        None => Ok(None),
        Some(valor) if valor.is_empty() => Ok(None),
        Some(valor) if categoria_valida(&valor) => Ok(Some(valor)),
        Some(_) => Err(ErroConteudo::Parametro),
    }
}

/// Padrão `LIKE` do termo, com `\`, `%` e `_` escapados.
pub fn padrao_like(termo: &str) -> String {
    let mut padrao = String::with_capacity(termo.len() + 2);
    padrao.push('%');
    for caractere in termo.trim().chars() {
        if matches!(caractere, '\\' | '%' | '_') {
            padrao.push('\\');
        }
        padrao.push(caractere);
    }
    padrao.push('%');
    padrao
}

/// Mesmo formato do `CHECK` de `portal.guide`: minúscula inicial, até 32 caracteres.
fn categoria_valida(valor: &str) -> bool {
    valor.len() <= CATEGORIA_MAX
        && valor
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_lowercase())
        && valor.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-'
        })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn limite_respeita_padrao_e_faixa() {
        assert_eq!(limite(""), Ok(LIMITE_PADRAO));
        assert_eq!(limite("limit=50"), Ok(50));
        assert_eq!(limite("limit=0"), Err(ErroConteudo::Parametro));
        assert_eq!(limite("limit=101"), Err(ErroConteudo::Parametro));
        assert_eq!(limite("limit=dez"), Err(ErroConteudo::Parametro));
        assert_eq!(limite("limit=-1"), Err(ErroConteudo::Parametro));
    }

    #[test]
    fn termo_decodifica_a_consulta() {
        assert_eq!(termo("q=espada+teste"), "espada teste");
        assert_eq!(termo("q=espada%20teste"), "espada teste");
        assert_eq!(termo("outro=1"), "");
    }

    #[test]
    fn categoria_valida_o_formato_do_schema() {
        assert_eq!(categoria(""), Ok(None));
        assert_eq!(categoria("category="), Ok(None));
        assert_eq!(categoria("category=geral"), Ok(Some("geral".into())));
        assert_eq!(categoria("category=Geral"), Err(ErroConteudo::Parametro));
        assert_eq!(
            categoria("category=com espaço"),
            Err(ErroConteudo::Parametro)
        );
        assert_eq!(
            categoria(&format!("category={}", "a".repeat(CATEGORIA_MAX + 1))),
            Err(ErroConteudo::Parametro)
        );
    }

    #[test]
    fn padrao_like_escapa_curinga_do_usuario() {
        assert_eq!(padrao_like(" espada "), "%espada%");
        assert_eq!(padrao_like("100%"), "%100\\%%");
        assert_eq!(padrao_like("a_b"), "%a\\_b%");
        assert_eq!(padrao_like("a\\b"), "%a\\\\b%");
    }
}
