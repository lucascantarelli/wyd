//! Tempo e hash sem dependência de data: `agora_utc`, o calendário civil e o SHA-256 de arquivo.

use std::path::Path;

use crate::capture::hash::sha256_hex;

/// Instante atual em UTC no formato `AAAA-MM-DDTHH:MM:SSZ`, sem dependência de data.
pub fn agora_utc() -> String {
    let s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    timestamp_utc(s)
}

/// Instante UTC em ISO-8601 (`AAAA-MM-DDTHH:MM:SSZ`), sem dependência de data.
fn timestamp_utc(segundos: u64) -> String {
    let dias = (segundos / 86_400) as i64;
    let dentro = segundos % 86_400;
    let (ano, mes, dia) = data_civil(dias);
    format!(
        "{ano:04}-{mes:02}-{dia:02}T{:02}:{:02}:{:02}Z",
        dentro / 3_600,
        (dentro % 3_600) / 60,
        dentro % 60
    )
}

/// Ano, mês e dia de um dia contado desde 1970-01-01 (`civil_from_days` de Hinnant).
fn data_civil(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let ano = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    (if mes <= 2 { ano + 1 } else { ano }, mes as u32, dia as u32)
}

/// SHA-256 de um arquivo, em hexadecimal.
pub fn sha256_arquivo(caminho: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(caminho)?;
    Ok(sha256_hex(&bytes))
}

#[cfg(test)]
mod testes {
    use super::timestamp_utc;

    #[test]
    fn timestamp_utc_e_iso8601() {
        assert_eq!(timestamp_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(timestamp_utc(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(timestamp_utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(timestamp_utc(1_767_225_600), "2026-01-01T00:00:00Z");
        assert_eq!(timestamp_utc(1_800_000_000), "2027-01-15T08:00:00Z");
        // 2100 não é bissexto: 2099-12-31 e 2100-03-01 têm de bater.
        assert_eq!(timestamp_utc(4_102_444_800), "2100-01-01T00:00:00Z");
        assert_eq!(timestamp_utc(4_107_542_400), "2100-03-01T00:00:00Z");
    }

    #[test]
    fn timestamp_utc_preenche_com_zeros() {
        // 2001-01-01T01:01:01Z
        assert_eq!(timestamp_utc(978_310_861), "2001-01-01T01:01:01Z");
    }
}
