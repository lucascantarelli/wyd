//! Interpretação da linha de `_MSG_MessageChat` em canais e comandos.

use super::{CanalDeChat, ComandoDeChat, MensagemDeChat, RecusaDeChat};

fn token(texto: &[u8]) -> &[u8] {
    let fim = texto
        .iter()
        .position(|byte| byte.is_ascii_whitespace())
        .unwrap_or(texto.len());
    &texto[..fim]
}

fn eh(texto: &[u8], nomes: &[&str]) -> bool {
    nomes
        .iter()
        .any(|nome| texto.eq_ignore_ascii_case(nome.as_bytes()))
}

fn canal(canal: CanalDeChat, resto: &[u8]) -> MensagemDeChat<'_> {
    let resto = resto.trim_ascii();
    if resto.is_empty() {
        return MensagemDeChat::Recusada(RecusaDeChat::TextoVazio);
    }
    MensagemDeChat::Canal {
        canal,
        alvo: None,
        texto: resto,
    }
}

/// Classifica a linha recebida em CP1252 (até o primeiro `NUL`).
#[must_use]
pub fn classificar(linha: &[u8]) -> MensagemDeChat<'_> {
    if linha.iter().all(|byte| byte.is_ascii_whitespace()) {
        return MensagemDeChat::Vazia;
    }
    if linha.first() != Some(&b'/') {
        return MensagemDeChat::Canal {
            canal: CanalDeChat::Local,
            alvo: None,
            texto: linha,
        };
    }
    let comando = token(linha);
    let resto = linha
        .get(comando.len()..)
        .map_or(&[][..], |texto| texto.trim_ascii());
    if eh(comando, &["/l", "/local"]) {
        return canal(CanalDeChat::Local, resto);
    }
    if eh(comando, &["/g", "/global"]) {
        return canal(CanalDeChat::Global, resto);
    }
    if eh(comando, &["/p", "/party"]) {
        return canal(CanalDeChat::Party, resto);
    }
    if eh(comando, &["/gu", "/guild", "/guilda"]) {
        return canal(CanalDeChat::Guilda, resto);
    }
    if eh(comando, &["/s", "/shout", "/grito"]) {
        return canal(CanalDeChat::Grito, resto);
    }
    if eh(comando, &["/gm"]) {
        return canal(CanalDeChat::Gm, resto);
    }
    if eh(comando, &["/w", "/whisper", "/sussurro"]) {
        let alvo = token(resto);
        let corpo = resto
            .get(alvo.len()..)
            .map_or(&[][..], |texto| texto.trim_ascii());
        if alvo.is_empty() || corpo.is_empty() {
            return MensagemDeChat::Recusada(RecusaDeChat::UsoInvalido);
        }
        return MensagemDeChat::Canal {
            canal: CanalDeChat::Sussurro,
            alvo: Some(alvo),
            texto: corpo,
        };
    }
    if eh(comando, &["/mute"]) {
        return if resto.is_empty() {
            MensagemDeChat::Recusada(RecusaDeChat::UsoInvalido)
        } else {
            MensagemDeChat::Comando(ComandoDeChat::Mute(resto))
        };
    }
    if eh(comando, &["/unmute"]) {
        return if resto.is_empty() {
            MensagemDeChat::Recusada(RecusaDeChat::UsoInvalido)
        } else {
            MensagemDeChat::Comando(ComandoDeChat::Unmute(resto))
        };
    }
    if eh(comando, &["/filtro"]) {
        if eh(resto, &["on", "ligar"]) {
            return MensagemDeChat::Comando(ComandoDeChat::Filtro(true));
        }
        if eh(resto, &["off", "desligar"]) {
            return MensagemDeChat::Comando(ComandoDeChat::Filtro(false));
        }
        return MensagemDeChat::Recusada(RecusaDeChat::UsoInvalido);
    }
    MensagemDeChat::Ignorada
}
