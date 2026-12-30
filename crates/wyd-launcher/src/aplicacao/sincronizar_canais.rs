//! Sincroniza a lista de canais do portal com os arquivos do cliente 7662.
//!
//! Entrada: JSON `{ list_version, channels: [{ group_id, channel, host, status_url, enabled,
//! maintenance }] }`. O portal é a fonte; o launcher não fala SQL nem lê `game.server_channel`.
//!
//! Regras (`docs/specs/lista-de-canais.md`):
//! - grupo 0 é ignorado (slot reservado do `sn.bin`); grupo fora de 0..9 e canal fora de 0..10
//!   recusam a lista inteira;
//! - `(group_id, channel)` duplicado recusa a lista;
//! - somente canais `enabled && !maintenance` entram na grade; o canal 0 é `status_url` e os
//!   canais 1..10 guardam o host puro (porta 8281 é fixa no cliente);
//! - a escrita é atômica por arquivo e só acontece quando o conteúdo muda; falha de rede ou
//!   lista inválida deixa os arquivos anteriores como estavam;
//! - `sn.bin` preserva o nome do grupo já gravado (`WYD` no primeiro sync);
//! - lista vazia gera `serverlist.bin` zerado;
//! - se o portal respondeu por IPv4 remoto (WSL), hosts `127.0.0.N` viram `base + (N - 1)`.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::enderecos_locais::{mapear_host, mapear_url, origem_remota};
use crate::porta::arquivo::Arquivo;
use crate::porta::canais::{FonteCanais, RespostaCanais};
use crate::serverlist::{build, build_sn, parse_sn, Entrada, BIN_SIZE, CHANNEL_COUNT, GROUP_COUNT};

/// Erro da sincronização de canais.
#[derive(Debug, thiserror::Error)]
pub enum CanaisError {
    /// Falha ao consultar o portal (rede, HTTP, tempo limite).
    #[error("fonte de canais indisponível: {0}")]
    Fonte(String),
    /// Corpo que não é o JSON esperado.
    #[error("lista de canais inválida: {0}")]
    Formato(String),
    /// Lista que viola as regras do formato do cliente.
    #[error("lista de canais recusada: {0}")]
    Lista(String),
    /// Falha ao escrever na pasta do cliente.
    #[error("arquivo de canais: {0}")]
    Arquivo(#[from] io::Error),
}

/// Resultado de uma sincronização bem-sucedida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatorioCanais {
    /// Canais conectáveis gravados (soma dos canais dos grupos).
    pub canais: usize,
    /// Grupos com pelo menos um canal conectável.
    pub grupos: usize,
    /// Versão da lista informada pelo portal.
    pub list_version: String,
    /// `true` quando algum arquivo do cliente mudou.
    pub alterado: bool,
}

#[derive(Debug, Deserialize)]
struct ListaPortal {
    #[serde(default)]
    list_version: String,
    #[serde(default)]
    channels: Vec<CanalPortal>,
}

#[derive(Debug, Deserialize)]
struct CanalPortal {
    group_id: i16,
    channel: i16,
    #[serde(default)]
    host: Option<String>,
    #[serde(default)]
    status_url: Option<String>,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    maintenance: Option<bool>,
}

#[derive(Default)]
struct Grupo {
    status: Option<String>,
    canais: BTreeMap<usize, String>,
}

fn texto_valido(valor: &str) -> bool {
    !valor.is_empty() && valor.len() < 64 && valor.bytes().all(|byte| (0x21..=0x7e).contains(&byte))
}

fn host_valido(host: &str) -> bool {
    texto_valido(host) && !host.contains(':') && !host.contains('/')
}

fn url_status_valida(url: &str) -> bool {
    texto_valido(url) && (url.starts_with("http://") || url.starts_with("https://"))
}

type Montagem = (Vec<Entrada>, BTreeMap<usize, Grupo>);

fn montar(rows: &[CanalPortal], origem: Option<[u8; 4]>) -> Result<Montagem, CanaisError> {
    let mut vistos = BTreeSet::new();
    let mut grupos: BTreeMap<usize, Grupo> = BTreeMap::new();
    for row in rows {
        if !(0..GROUP_COUNT as i16).contains(&row.group_id)
            || !(0..CHANNEL_COUNT as i16).contains(&row.channel)
        {
            return Err(CanaisError::Lista(format!(
                "grupo {} canal {} fora da grade",
                row.group_id, row.channel
            )));
        }
        if !vistos.insert((row.group_id, row.channel)) {
            return Err(CanaisError::Lista(format!(
                "canal duplicado: grupo {} canal {}",
                row.group_id, row.channel
            )));
        }
        if row.group_id == 0 {
            continue;
        }
        let grupo = row.group_id as usize;
        let canal = row.channel as usize;
        let manutencao = row.maintenance.unwrap_or(false);
        if canal == 0 {
            let status = row.status_url.as_deref().unwrap_or("");
            if row.enabled && !manutencao {
                if !url_status_valida(status) {
                    return Err(CanaisError::Lista(format!(
                        "status_url inválida no grupo {grupo}"
                    )));
                }
                grupos.entry(grupo).or_default().status = Some(mapear_url(status, origem));
            }
            continue;
        }
        let host = row.host.as_deref().unwrap_or("");
        if !host_valido(host) {
            return Err(CanaisError::Lista(format!(
                "host inválido no grupo {grupo} canal {canal}"
            )));
        }
        if row.enabled && !manutencao {
            grupos
                .entry(grupo)
                .or_default()
                .canais
                .insert(canal, mapear_host(host, origem));
        }
    }

    let mut entradas = Vec::new();
    grupos.retain(|grupo, dados| {
        if dados.canais.is_empty() {
            return false;
        }
        if let Some(status) = &dados.status {
            entradas.push(Entrada {
                grupo: *grupo,
                canal: 0,
                endereco: status.clone(),
            });
        }
        for (canal, host) in &dados.canais {
            entradas.push(Entrada {
                grupo: *grupo,
                canal: *canal,
                endereco: host.clone(),
            });
        }
        true
    });
    Ok((entradas, grupos))
}

fn caminho_tmp(caminho: &Path) -> PathBuf {
    let mut os = caminho.as_os_str().to_os_string();
    os.push(".tmp");
    PathBuf::from(os)
}

fn gravar(arquivo: &dyn Arquivo, caminho: &Path, bytes: &[u8]) -> Result<bool, CanaisError> {
    if arquivo.ler(caminho)?.as_deref() == Some(bytes) {
        return Ok(false);
    }
    let tmp = caminho_tmp(caminho);
    arquivo.escrever(&tmp, bytes)?;
    if let Err(erro) = arquivo.substituir(&tmp, caminho) {
        let _ = arquivo.remover(&tmp);
        return Err(CanaisError::Arquivo(erro));
    }
    Ok(true)
}

/// Consulta `url`, valida a lista e grava `serverlist.bin` e `sn.bin` em `dir`. Devolve o
/// que foi aplicado sem tocar em arquivo alheio.
pub fn sincronizar(
    dir: &Path,
    arquivo: &dyn Arquivo,
    fonte: &dyn FonteCanais,
    url: &str,
) -> Result<RelatorioCanais, CanaisError> {
    let RespostaCanais { corpo, url_final } = fonte
        .obter(url)
        .map_err(|erro| CanaisError::Fonte(erro.to_string()))?;
    let lista: ListaPortal =
        serde_json::from_str(&corpo).map_err(|erro| CanaisError::Formato(erro.to_string()))?;
    let origem = origem_remota(&url_final);
    let (entradas, grupos) = montar(&lista.channels, origem)?;
    let canais: usize = grupos.values().map(|grupo| grupo.canais.len()).sum();

    let serverlist = if entradas.is_empty() {
        vec![0_u8; BIN_SIZE]
    } else {
        build(&entradas).map_err(|erro| CanaisError::Lista(erro.to_string()))?
    };

    let sn_caminho = dir.join("sn.bin");
    let anterior = arquivo
        .ler(&sn_caminho)?
        .and_then(|bytes| parse_sn(&bytes).ok());
    let grupos_ativos: Vec<usize> = grupos.keys().copied().collect();
    let mut nomes = BTreeMap::new();
    for &grupo in &grupos_ativos {
        let nome = anterior
            .as_ref()
            .and_then(|sn| sn.names.get(grupo))
            .filter(|nome| !nome.is_empty())
            .cloned()
            .unwrap_or_else(|| "WYD".to_string());
        nomes.insert(grupo, nome);
    }
    let sn = build_sn(&grupos_ativos, anterior.as_ref(), &nomes)
        .map_err(|erro| CanaisError::Lista(erro.to_string()))?;

    let mut alterado = false;
    alterado |= gravar(arquivo, &dir.join("serverlist.bin"), &serverlist)?;
    alterado |= gravar(arquivo, &sn_caminho, &sn)?;
    Ok(RelatorioCanais {
        canais,
        grupos: grupos.len(),
        list_version: lista.list_version,
        alterado,
    })
}
