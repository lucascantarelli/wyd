//! Cabeçalho JSON do arquivo de captura.

/// Cabeçalho JSON mínimo exigido pela spec §4.2.
#[derive(Debug, Clone)]
pub struct Cabecalho {
    /// Identificador da sessão.
    pub session_id: String,
    /// Cenário (`A1`, `A2`, `B`, `C`).
    pub scenario: String,
    /// Início em UTC, ISO-8601 (`AAAA-MM-DDTHH:MM:SSZ`).
    pub started_at_utc: String,
    /// Caminho completo do cliente (bruto fora do repositório).
    pub client_path: String,
    /// SHA-256 do cliente.
    pub client_sha256: String,
    /// Tamanho do cliente.
    pub client_size: u64,
    /// Versão do ECAP.
    pub ecap_version: String,
    /// Tipo do peer.
    pub peer_kind: String,
    /// Endereço do peer.
    pub peer_endpoint: String,
    /// Endereço de escuta.
    pub listen_endpoint: String,
    /// Operador.
    pub operator: String,
    /// Versão da ferramenta de captura.
    pub capture_tool_version: String,
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub(super) fn escape_json_payload(evento: &str, ts: u64) -> String {
    format!("{{\"event\":\"{}\",\"at_ns\":{ts}}}", escape_json(evento))
}

pub(super) struct ResumoFim<'a> {
    pub(super) completo: bool,
    pub(super) motivo: &'a str,
    pub(super) registros: u64,
    pub(super) bytes_c2s: u64,
    pub(super) bytes_s2c: u64,
    pub(super) seq: u64,
    pub(super) sha: &'a str,
    pub(super) client_sha256_after: &'a str,
}

pub(super) fn payload_fim(r: &ResumoFim<'_>) -> String {
    format!(
        concat!(
            "{{\"complete\":{},\"reason\":\"{}\",\"records\":{},",
            "\"bytes_c2s\":{},\"bytes_s2c\":{},\"first_seq\":0,\"last_seq\":{},",
            "\"sha256_prefix\":\"{}\",\"client_sha256_after\":\"{}\"}}"
        ),
        r.completo,
        escape_json(r.motivo),
        r.registros,
        r.bytes_c2s,
        r.bytes_s2c,
        r.seq,
        r.sha,
        escape_json(r.client_sha256_after),
    )
}

impl Cabecalho {
    pub(super) fn json(&self) -> String {
        format!(
            concat!(
                "{{\"session_id\":\"{}\",\"scenario\":\"{}\",\"started_at_utc\":\"{}\",",
                "\"client_path\":\"{}\",\"client_sha256\":\"{}\",\"client_size\":{},",
                "\"ecap_version\":\"{}\",\"peer_kind\":\"{}\",\"peer_endpoint\":\"{}\",",
                "\"listen_endpoint\":\"{}\",\"operator\":\"{}\",",
                "\"capture_tool_version\":\"{}\"}}"
            ),
            escape_json(&self.session_id),
            escape_json(&self.scenario),
            escape_json(&self.started_at_utc),
            escape_json(&self.client_path),
            escape_json(&self.client_sha256),
            self.client_size,
            escape_json(&self.ecap_version),
            escape_json(&self.peer_kind),
            escape_json(&self.peer_endpoint),
            escape_json(&self.listen_endpoint),
            escape_json(&self.operator),
            escape_json(&self.capture_tool_version),
        )
    }
}
