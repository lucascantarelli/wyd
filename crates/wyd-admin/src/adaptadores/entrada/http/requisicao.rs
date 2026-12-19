//! Leitura da requisição: linha de pedido, cabeçalhos e corpo.

//! requisicao — regra pura do agregado, sem I/O.

pub(super) fn primeira_linha(requisicao: &str) -> (&str, &str) {
    let linha = requisicao.lines().next().unwrap_or("").trim();
    let mut partes = linha.split_whitespace();
    (partes.next().unwrap_or(""), partes.next().unwrap_or(""))
}

/// Erro de `Content-Length` ausente ou ambíguo no cabeçalho HTTP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ContentLengthInvalido;

pub(super) fn content_length(requisicao: &str) -> Result<Option<usize>, ContentLengthInvalido> {
    let mut tamanho = None;
    for linha in requisicao.lines().skip(1) {
        let Some((nome, valor)) = linha.split_once(':') else {
            continue;
        };
        if !nome.trim().eq_ignore_ascii_case("content-length") {
            continue;
        }
        let valor = valor.trim();
        if valor.is_empty() || !valor.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(ContentLengthInvalido);
        }
        let valor = valor.parse::<usize>().unwrap_or(usize::MAX);
        if tamanho.is_some_and(|anterior| anterior != valor) {
            return Err(ContentLengthInvalido);
        }
        tamanho = Some(valor);
    }
    Ok(tamanho)
}

pub(super) fn encontrar(dados: &[u8], agulha: &[u8]) -> Option<usize> {
    dados
        .windows(agulha.len())
        .position(|janela| janela == agulha)
}

pub(super) fn obter_corpo(requisicao: &str) -> &str {
    if let Some(pos) = requisicao.find("\r\n\r\n") {
        &requisicao[pos + 4..]
    } else if let Some(pos) = requisicao.find("\n\n") {
        &requisicao[pos + 2..]
    } else {
        ""
    }
}

pub(super) fn obter_header(requisicao: &str, nome: &str) -> Option<String> {
    for linha in requisicao.lines().skip(1) {
        if linha.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = linha.split_once(':') {
            if k.trim().eq_ignore_ascii_case(nome) {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

/// Parâmetros da *query string* (`?limit=20&q=…`).
///
/// O transporte é HTTP/1.1 mínimo e a consulta chega na mesma linha do caminho, então o crate não
/// carrega um cliente de URL: este módulo é o único dono da decodificação
/// (`application/x-www-form-urlencoded`: `%XX` e `+`). O caminho e a consulta se separam em
/// [`dividir`], e [`Parametros`] lê o primeiro valor de cada nome.
///
/// Nome repetido devolve o primeiro valor, como o resto do contrato: nenhuma rota de leitura aceita
/// lista em parâmetro.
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
mod testes_parametros {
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
