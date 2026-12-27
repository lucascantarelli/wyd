//! Fechamento da sessão (`stop`/`abort`/fim do ECAP): restauração do cliente, hashes e ficha.

use std::path::{Path, PathBuf};

use wyd_server::adaptador::captura::ecap::verificar as verificar_captura;

use crate::adapters;
use crate::canal::{caminho_eventos, enviar};
use crate::ficha::{escrever_ficha, Fechamento};
use crate::peer_process;
use crate::sessao::{campo, dir_sessao, estado, flag, hash_cliente, json_unesc, sha256_arquivo};

/// Envia `stop`/`abort` e fecha a sessão: `capture.sha256`, `ficha.md`, `client_changed` e a
/// restauração do cliente.
///
/// O fechamento roda mesmo quando o canal de controle já morreu (`abort` depois de queda do ECAP),
/// porque é ele quem repõe `serverlist.bin`/`sn.bin`; o erro do envio é devolvido depois.
pub(crate) fn encerrar_sessao(args: &[String], comando: &str) -> Result<(), String> {
    let envio = enviar(args, comando);
    let fechamento = fechar_sessao(args);
    match (envio, fechamento) {
        (_, Err(e)) => Err(e),
        (Err(e), Ok(())) => Err(format!(
            "sessão fechada e cliente restaurado, mas o ECAP não respondeu ao {comando}: {e}"
        )),
        (Ok(()), Ok(())) => Ok(()),
    }
}

/// Repõe `serverlist.bin`/`sn.bin` quando a sessão adaptou o cliente.
///
/// `None` quando não houve adaptador (nada a repor). O `Err` é devolvido para o chamador falhar
/// alto: um cliente que continua apontando para `127.0.0.1` não pode passar em silêncio.
pub(crate) fn restaurar_automatico(
    dir: &Path,
    pares: &[(String, String)],
) -> Option<Result<Vec<(String, String)>, String>> {
    let cliente_dir = campo(pares, "client_dir")
        .map(|s| json_unesc(&s))
        .filter(|s| !s.is_empty())?;
    let backup = dir.join("originais");
    if !backup.join("sha256.txt").exists() {
        return None;
    }
    Some(adapters::restaurar(Path::new(&cliente_dir), &backup))
}

pub(crate) fn fechar_sessao(args: &[String]) -> Result<(), String> {
    let dir = dir_sessao(args)?;
    let pares = estado(&dir.join("cli-state.json"));
    // Restaura antes de olhar o bruto: `abort` com captura truncada ou ECAP morto também repõe o
    // cliente, que é o que não pode ficar pendurado no loopback.
    let restauracao = restaurar_automatico(&dir, &pares);
    let restauracao_resumo = match &restauracao {
        None => "não (sessão sem adaptador)".to_string(),
        Some(Ok(itens)) => {
            for (nome, sha) in itens {
                println!("restored={nome} sha256={sha}");
            }
            format!(
                "sim: {}",
                itens
                    .iter()
                    .map(|(nome, _)| nome.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        Some(Err(e)) => {
            eprintln!("E_RESTORE: restauração automática falhou: {e}");
            format!("falhou: {e}")
        }
    };
    let v = |c: &str| campo(&pares, c).map(|s| json_unesc(&s)).unwrap_or_default();
    // Peer iniciado pelo `start` não fica vivo depois da sessão: o PID está no estado.
    if v("peer_spawned") == "true" {
        if let Ok(pid) = v("peer_pid").parse() {
            peer_process::encerrar(pid);
        }
    }
    let capturado = PathBuf::from(v("capture"));
    if !capturado.exists() {
        return Err(format!("captura ausente: {}", capturado.display()));
    }
    // Só fecha sessão com `END` legível: arquivo truncado não vira artefato.
    let resumo =
        verificar_captura(&capturado).map_err(|e| format!("{}: {e}", capturado.display()))?;
    let sha_captura = sha256_arquivo(&capturado).map_err(|e| e.to_string())?;
    std::fs::write(
        dir.join("capture.sha256"),
        format!("{sha_captura}  capture.wydcap\n"),
    )
    .map_err(|e| e.to_string())?;

    let caminho_cliente = v("client");
    let sha_antes = v("client_sha256");
    let (sha_depois, tamanho_depois) = if caminho_cliente.is_empty() {
        (String::new(), 0)
    } else {
        hash_cliente(Path::new(&caminho_cliente))?
    };
    let mudou = !sha_antes.is_empty() && sha_antes != sha_depois;
    escrever_ficha(
        &dir,
        &pares,
        &Fechamento {
            resumo: &resumo,
            sha_captura: &sha_captura,
            sha_depois: &sha_depois,
            tamanho_depois,
            mudou,
            restauracao: &restauracao_resumo,
        },
    )?;
    println!(
        "capture={} complete={} reason={} records={} c2s={} s2c={} client_changed={} sha256={}",
        capturado.display(),
        resumo.completo,
        resumo.motivo,
        resumo.registros,
        resumo.bytes_c2s,
        resumo.bytes_s2c,
        mudou,
        sha_captura
    );
    if let Some(Err(e)) = &restauracao {
        return Err(format!(
            "captura fechada, mas o cliente continua adaptado: {e}"
        ));
    }
    Ok(())
}

/// Repõe `serverlist.bin`/`sn.bin` do backup da sessão e confere o `SHA-256` de antes.
pub(crate) fn restaurar(args: &[String]) -> Result<(), String> {
    let dir = dir_sessao(args)?;
    let pares = estado(&dir.join("cli-state.json"));
    let cliente_dir = campo(&pares, "client_dir")
        .map(|s| json_unesc(&s))
        .filter(|s| !s.is_empty())
        .ok_or("sessão sem adaptador; nada a restaurar")?;
    let restaurados = adapters::restaurar(Path::new(&cliente_dir), &dir.join("originais"))?;
    for (nome, sha) in restaurados {
        println!("restored={nome} sha256={sha}");
    }
    Ok(())
}

pub(crate) fn verificar(args: &[String]) -> Result<bool, String> {
    let caminho = if let Some(c) = flag(args, "--capture") {
        PathBuf::from(c)
    } else {
        dir_sessao(args)?.join("capture.wydcap")
    };
    match verificar_captura(&caminho) {
        Ok(r) => {
            let mut linha = format!(
                "capture={} complete={} reason={} records={} c2s={} s2c={} marks={}",
                caminho.display(),
                r.completo,
                r.motivo,
                r.registros,
                r.bytes_c2s,
                r.bytes_s2c,
                r.marcas.join(",")
            );
            if let Some(eventos) = caminho_eventos(args) {
                linha.push_str(&format!(" events={}", eventos.display()));
            }
            println!("{linha}");
            Ok(r.completo)
        }
        Err(e) => {
            eprintln!("E_CAPTURE: {}: {e}", caminho.display());
            Ok(false)
        }
    }
}
