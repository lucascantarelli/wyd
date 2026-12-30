//! Tradução dos hosts de loopback do banco para o endereço local que respondeu.
//!
//! O banco de desenvolvimento guarda `127.0.0.1` (canal 1/status) e `127.0.0.2` (canal 2).
//! Quando o launcher alcança o portal por um IPv4 remoto — no Windows sem encaminhamento de
//! loopback do WSL, o `eth0` do WSL — esses endereços não servem no cliente. A regra é
//! determinística: `127.0.0.N` vira `base + (N - 1)`, o mesmo alias que o bridge local publica
//! para o segundo canal. Endereços que não são loopback ficam como estão.

fn ler_ipv4(texto: &str) -> Option<[u8; 4]> {
    let partes: Vec<u8> = texto
        .split('.')
        .map(|parte| parte.parse::<u8>().ok())
        .collect::<Option<Vec<_>>>()?;
    if partes.len() != 4 {
        return None;
    }
    Some([partes[0], partes[1], partes[2], partes[3]])
}

fn escrever_ipv4(ip: [u8; 4]) -> String {
    format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
}

/// Host da URL que respondeu, quando é IPv4 e não é loopback.
pub(crate) fn origem_remota(url: &str) -> Option<[u8; 4]> {
    let resto = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))?;
    let autoridade = resto.split('/').next().unwrap_or("");
    let host = autoridade.split(':').next().unwrap_or("");
    let ip = ler_ipv4(host)?;
    if ip[0] == 127 {
        return None;
    }
    Some(ip)
}

fn mapear_loopback(host: &str, base: Option<[u8; 4]>) -> Option<String> {
    let base = base?;
    let ip = ler_ipv4(host)?;
    if ip[0] != 127 || ip[1] != 0 || ip[2] != 0 || ip[3] == 0 {
        return None;
    }
    let valor = u32::from_be_bytes(base).checked_add(u32::from(ip[3] - 1))?;
    Some(escrever_ipv4(valor.to_be_bytes()))
}

/// Host puro do canal; só `127.0.0.N` é reescrito.
pub(crate) fn mapear_host(host: &str, base: Option<[u8; 4]>) -> String {
    mapear_loopback(host, base).unwrap_or_else(|| host.to_string())
}

/// URL de status; preserva esquema, porta e caminho, trocando só o host de loopback.
pub(crate) fn mapear_url(url: &str, base: Option<[u8; 4]>) -> String {
    let Some((esquema, resto)) = url.split_once("://") else {
        return url.to_string();
    };
    let (autoridade, caminho) = match resto.find('/') {
        Some(indice) => (&resto[..indice], &resto[indice..]),
        None => (resto, ""),
    };
    let (host, porta) = match autoridade.rsplit_once(':') {
        Some((host, porta)) if !host.contains(']') => (host, Some(porta)),
        _ => (autoridade, None),
    };
    let Some(novo) = mapear_loopback(host, base) else {
        return url.to_string();
    };
    match porta {
        Some(porta) => format!("{esquema}://{novo}:{porta}{caminho}"),
        None => format!("{esquema}://{novo}{caminho}"),
    }
}
