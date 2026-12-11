//! Parâmetros da *query string* (`?limit=20&q=…`).
//!
//! O transporte é HTTP/1.1 mínimo e a consulta chega na mesma linha do caminho, então o crate não
//! carrega um cliente de URL: este módulo é o único dono da decodificação
//! (`application/x-www-form-urlencoded`: `%XX` e `+`). O caminho e a consulta se separam em
//! [`dividir`], e [`Parametros`] lê o primeiro valor de cada nome.
//!
//! Nome repetido devolve o primeiro valor, como o resto do contrato: nenhuma rota de leitura aceita
//! lista em parâmetro.

/// Separa o caminho da consulta: `"/news?limit=5"` → `("/news", "limit=5")`.
pub(crate) fn dividir(caminho: &str) -> (&str, &str) {
    match caminho.split_once('?') {
        Some((sem_consulta, consulta)) => (sem_consulta, consulta),
        None => (caminho, ""),
    }
}

/// Consulta já separada do caminho.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Parametros<'a> {
    bruto: &'a str,
}

impl<'a> Parametros<'a> {
    /// Lê a consulta de uma rota; `""` significa nenhum parâmetro.
    pub(crate) fn de(consulta: &'a str) -> Self {
        Self { bruto: consulta }
    }

    /// Primeiro valor de `nome`, já decodificado; `None` quando o nome não veio.
    pub(crate) fn valor(&self, nome: &str) -> Option<String> {
        for par in self.bruto.split('&') {
            if par.is_empty() {
                continue;
            }
            let (chave, valor) = par.split_once('=').unwrap_or((par, ""));
            if chave == nome {
                return Some(decodificar(valor));
            }
        }
        None
    }
}

/// `application/x-www-form-urlencoded`: `%XX` e `+`; `%` inválido fica literal.
fn decodificar(valor: &str) -> String {
    let bytes = valor.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut indice = 0;
    while indice < bytes.len() {
        match bytes[indice] {
            b'+' => {
                saida.push(b' ');
                indice += 1;
            }
            b'%' if indice + 2 < bytes.len() => {
                match u8::from_str_radix(&valor[indice + 1..indice + 3], 16) {
                    Ok(byte) => {
                        saida.push(byte);
                        indice += 3;
                    }
                    Err(_) => {
                        saida.push(b'%');
                        indice += 1;
                    }
                }
            }
            byte => {
                saida.push(byte);
                indice += 1;
            }
        }
    }
    String::from_utf8_lossy(&saida).into_owned()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn divide_caminho_e_consulta() {
        assert_eq!(dividir("/news"), ("/news", ""));
        assert_eq!(dividir("/news?limit=5"), ("/news", "limit=5"));
        assert_eq!(dividir("/search?q=a%20b"), ("/search", "q=a%20b"));
    }

    #[test]
    fn le_o_primeiro_valor_do_nome() {
        let parametros = Parametros::de("limit=5&q=espada&limit=9");
        assert_eq!(parametros.valor("limit").as_deref(), Some("5"));
        assert_eq!(parametros.valor("q").as_deref(), Some("espada"));
        assert_eq!(parametros.valor("ausente"), None);
    }

    #[test]
    fn decodifica_percentual_mais_e_percentual_invalido() {
        let parametros = Parametros::de("q=espada+teste&r=espada%20teste&s=100%&t=%zz");
        assert_eq!(parametros.valor("q").as_deref(), Some("espada teste"));
        assert_eq!(parametros.valor("r").as_deref(), Some("espada teste"));
        assert_eq!(parametros.valor("s").as_deref(), Some("100%"));
        assert_eq!(parametros.valor("t").as_deref(), Some("%zz"));
    }

    #[test]
    fn chave_sem_valor_vale_vazio() {
        assert_eq!(Parametros::de("vazio").valor("vazio").as_deref(), Some(""));
    }
}
