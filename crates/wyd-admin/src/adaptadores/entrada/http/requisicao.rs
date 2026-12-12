//! Leitura da requisição: linha de pedido, cabeçalhos e corpo.

//! requisicao — regra pura do agregado, sem I/O.

pub(super) fn primeira_linha(requisicao: &str) -> (&str, &str) {
    let linha = requisicao.lines().next().unwrap_or("").trim();
    let mut partes = linha.split_whitespace();
    (partes.next().unwrap_or(""), partes.next().unwrap_or(""))
}

pub(super) fn content_length(headers: &str) -> Option<usize> {
    headers.lines().find_map(|linha| {
        let (nome, valor) = linha.split_once(':')?;
        if nome.trim().eq_ignore_ascii_case("content-length") {
            valor.trim().parse().ok()
        } else {
            None
        }
    })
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
