//! Parsing estrito do texto de `/gm <comando>` recebido por `MessageWhisper`.

use super::{CampoGm, ComandoGm, RecusaGm};

/// `true` quando o sussurro é endereçado ao alvo reservado `gm`.
#[must_use]
pub fn eh_sussurro_gm(alvo: &[u8], _texto: &[u8]) -> bool {
    alvo.trim_ascii().eq_ignore_ascii_case(b"gm")
}

/// Interpreta o texto do sussurro (`<comando> <argumentos>`), sem prefixo `+`.
pub fn interpretar(texto: &[u8]) -> Result<ComandoGm, RecusaGm> {
    let texto = std::str::from_utf8(texto).map_err(|_| RecusaGm::UsoInvalido)?;
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(RecusaGm::Vazio);
    }
    let primeiro = texto.split_whitespace().next().unwrap_or("");
    let resto = texto[primeiro.len()..].trim();
    match primeiro.to_ascii_lowercase().as_str() {
        "move" => {
            let (x, y) = coordenadas(resto)?;
            Ok(ComandoGm::Teleport { x, y })
        }
        "goto" => {
            let alvo = resto.split_whitespace().collect::<Vec<_>>().join(" ");
            if alvo.is_empty() || alvo.len() > 16 {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Goto { alvo })
        }
        "set" => {
            let partes = resto.split_whitespace().collect::<Vec<_>>();
            let (alvo, campo, valor) = match partes.as_slice() {
                [campo, valor] => (
                    None,
                    CampoGm::de_nome(campo).ok_or(RecusaGm::UsoInvalido)?,
                    inteiro(Some(valor))?,
                ),
                [alvo, campo, valor] => (
                    Some(nome_alvo(alvo)?),
                    CampoGm::de_nome(campo).ok_or(RecusaGm::UsoInvalido)?,
                    inteiro(Some(valor))?,
                ),
                _ => return Err(RecusaGm::UsoInvalido),
            };
            if valor < 0 {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Set { alvo, campo, valor })
        }
        "item" => {
            let mut partes = resto.split_whitespace();
            let index = inteiro(partes.next())?;
            if !(1..=32_767).contains(&index) {
                return Err(RecusaGm::UsoInvalido);
            }
            let qty = match partes.next() {
                Some(valor) => inteiro(Some(valor))?,
                None => 1,
            };
            if partes.next().is_some() || !(1..=9999).contains(&qty) {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Item {
                index: i16::try_from(index).map_err(|_| RecusaGm::UsoInvalido)?,
                qty: i32::try_from(qty).map_err(|_| RecusaGm::UsoInvalido)?,
            })
        }
        "heal" => {
            if !resto.is_empty() {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Heal)
        }
        "notice" => {
            if resto.is_empty() {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Notice {
                texto: resto.to_owned(),
            })
        }
        "save" => {
            if !resto.is_empty() {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Save)
        }
        "kick" => Ok(ComandoGm::Kick {
            alvo: nome_alvo_unico(resto)?,
        }),
        "mute" => {
            let mut partes = resto.split_whitespace();
            let alvo = nome_alvo(partes.next().unwrap_or(""))?;
            let ativo = match partes.next() {
                None => true,
                Some("on") => true,
                Some("off") => false,
                Some(_) => return Err(RecusaGm::UsoInvalido),
            };
            if partes.next().is_some() {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Mute { alvo, ativo })
        }
        "snoop" => Ok(ComandoGm::Snoop {
            alvo: nome_alvo_unico(resto)?,
        }),
        "allsummon" => {
            if !resto.is_empty() {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::AllSummon)
        }
        "create" => {
            let mut partes = resto.split_whitespace();
            let mob_id = inteiro(partes.next())?;
            if partes.next().is_some() || !(1..=65_535).contains(&mob_id) {
                return Err(RecusaGm::UsoInvalido);
            }
            Ok(ComandoGm::Create {
                mob_id: u16::try_from(mob_id).map_err(|_| RecusaGm::UsoInvalido)?,
            })
        }
        outro => Err(RecusaGm::Desconhecido(outro.to_owned())),
    }
}

fn nome_alvo(valor: &str) -> Result<String, RecusaGm> {
    if valor.is_empty() || valor.len() > 16 || valor.contains(char::is_whitespace) {
        return Err(RecusaGm::UsoInvalido);
    }
    Ok(valor.to_owned())
}

fn nome_alvo_unico(resto: &str) -> Result<String, RecusaGm> {
    if resto.split_whitespace().count() != 1 {
        return Err(RecusaGm::UsoInvalido);
    }
    nome_alvo(resto)
}

fn coordenadas(resto: &str) -> Result<(i32, i32), RecusaGm> {
    let campos = resto.split(',').collect::<Vec<_>>();
    if campos.len() != 2 {
        return Err(RecusaGm::UsoInvalido);
    }
    let x = inteiro(Some(campos[0].trim()))?;
    let y = inteiro(Some(campos[1].trim()))?;
    if !(0..=32_767).contains(&x) || !(0..=32_767).contains(&y) {
        return Err(RecusaGm::UsoInvalido);
    }
    Ok((
        i32::try_from(x).map_err(|_| RecusaGm::UsoInvalido)?,
        i32::try_from(y).map_err(|_| RecusaGm::UsoInvalido)?,
    ))
}

fn inteiro(valor: Option<&str>) -> Result<i64, RecusaGm> {
    valor
        .and_then(|texto| texto.parse::<i64>().ok())
        .ok_or(RecusaGm::UsoInvalido)
}
