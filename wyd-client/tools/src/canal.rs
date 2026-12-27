//! Comandos de controle (`status`, `mark`, `stop`, `abort`) sobre o canal TCP do ECAP.

use std::path::PathBuf;

use crate::controle;
use crate::sessao::{campo, dir_sessao, estado, estado_de_linha};

pub(crate) fn responder(args: &[String], comando: &str) -> Result<String, String> {
    responder_com_config(args, comando, controle::ConfiguracaoControle::padrao())
}

pub(crate) fn responder_com_config(
    args: &[String],
    comando: &str,
    config: controle::ConfiguracaoControle,
) -> Result<String, String> {
    let dir = dir_sessao(args)?;
    let pares = estado(&dir.join("cli-state.json"));
    let endereco = campo(&pares, "control").ok_or("sessão sem canal de controle; rode `start`")?;
    controle::responder(&endereco, comando, config)
        .map_err(|erro| format!("canal de controle {endereco}: {erro}"))
}

pub(crate) fn enviar(args: &[String], comando: &str) -> Result<(), String> {
    let resposta = responder(args, comando)?;
    if !resposta.is_empty() {
        println!("{resposta}");
    }
    Ok(())
}

pub(crate) fn marcas_de_linha(linha: &str) -> Vec<String> {
    let Some(inicio) = linha.find("\"marks\":[") else {
        return Vec::new();
    };
    let resto = &linha[inicio + "\"marks\":[".len()..];
    let Some(fim) = resto.find(']') else {
        return Vec::new();
    };
    resto[..fim]
        .split(',')
        .map(|m| m.trim().trim_matches('"').to_string())
        .filter(|m| !m.is_empty())
        .collect()
}

pub(crate) fn resumo_status(linha: &str) -> String {
    let pares = estado_de_linha(linha);
    let Some(estado) = campo(&pares, "state") else {
        return linha.to_string();
    };
    if campo(&pares, "client_connected").is_none() {
        return format!("state={estado}");
    }
    let v = |chave: &str| campo(&pares, chave).unwrap_or_else(|| "?".into());
    format!(
        "state={} client={} c2s={} s2c={} records={} elapsed_ms={} marks={}",
        estado,
        v("client_connected"),
        v("bytes_c2s"),
        v("bytes_s2c"),
        v("records"),
        v("elapsed_ms"),
        marcas_de_linha(linha).join(",")
    )
}

/// Caminho do `events.jsonl` da sessão, quando já existe.
pub(crate) fn caminho_eventos(args: &[String]) -> Option<PathBuf> {
    let caminho = dir_sessao(args).ok()?.join("events.jsonl");
    caminho.exists().then_some(caminho)
}

pub(crate) fn status(args: &[String]) -> Result<(), String> {
    let linha = responder(args, "status")?;
    if linha.is_empty() {
        return Err("o canal de controle encerrou sem responder ao status".into());
    }
    println!("{}", resumo_status(&linha));
    if let Some(eventos) = caminho_eventos(args) {
        println!("events={}", eventos.display());
    }
    Ok(())
}
