//! Manifesto embutido de templates de NPC (`assets/npc/templates.tsv` + `templates.bin`).

use std::collections::HashMap;

use sha2::{Digest, Sha256};

use super::template::TAMANHO_TEMPLATE_NPC;
use super::ErroNpc;
#[cfg(test)]
use super::TemplateNpcSha;

const TSV: &[u8] = include_bytes!("../../../assets/npc/templates.tsv");
const BIN: &[u8] = include_bytes!("../../../assets/npc/templates.bin");
const CABECALHO: &str = "template_name\tfile_name\toffset\tlength\tsha256";

struct Entrada {
    offset: usize,
    length: usize,
    sha256: String,
}

/// Índice do manifesto embutido já validado contra o blob.
pub(super) struct Manifesto {
    entradas: HashMap<String, Entrada>,
}

fn sha_valido(texto: &str) -> bool {
    texto.len() == 64
        && texto
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let resumo: [u8; 32] = Sha256::digest(bytes).into();
    let mut saida = String::with_capacity(64);
    for byte in resumo {
        saida.push(char::from(HEX[usize::from(byte >> 4)]));
        saida.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    saida
}

fn analisar(tsv: &str) -> Result<Manifesto, ErroNpc> {
    let mut linhas = tsv.lines();
    match linhas.next() {
        Some(cabecalho) if cabecalho == CABECALHO => {}
        _ => return Err(ErroNpc::Manifesto(String::from("cabeçalho divergente"))),
    }
    let mut entradas = HashMap::new();
    for (indice, linha) in linhas.enumerate() {
        if linha.is_empty() {
            continue;
        }
        let campos: Vec<&str> = linha.split('\t').collect();
        if campos.len() != 5 {
            return Err(ErroNpc::Manifesto(format!(
                "linha {} com {} campos",
                indice + 2,
                campos.len()
            )));
        }
        let (template, arquivo, offset, length, sha256) =
            (campos[0], campos[1], campos[2], campos[3], campos[4]);
        if template.is_empty() || arquivo.is_empty() {
            return Err(ErroNpc::Manifesto(format!(
                "linha {} com nome vazio",
                indice + 2
            )));
        }
        let offset: usize = offset
            .parse()
            .map_err(|_| ErroNpc::Manifesto(format!("linha {} com offset inválido", indice + 2)))?;
        let length: usize = length.parse().map_err(|_| {
            ErroNpc::Manifesto(format!("linha {} com tamanho inválido", indice + 2))
        })?;
        if length != TAMANHO_TEMPLATE_NPC {
            return Err(ErroNpc::Manifesto(format!(
                "{template}: tamanho {length} diferente de {TAMANHO_TEMPLATE_NPC}"
            )));
        }
        let fim = offset
            .checked_add(length)
            .ok_or_else(|| ErroNpc::Manifesto(String::from("offset estourou")))?;
        if fim > BIN.len() {
            return Err(ErroNpc::Manifesto(format!(
                "{template}: faixa {offset}..{fim} fora do blob"
            )));
        }
        if !sha_valido(sha256) {
            return Err(ErroNpc::Manifesto(format!(
                "{template}: sha256 inválido no manifesto"
            )));
        }
        let entrada = Entrada {
            offset,
            length,
            sha256: sha256.to_string(),
        };
        if entradas.insert(template.to_string(), entrada).is_some() {
            return Err(ErroNpc::Manifesto(format!(
                "template duplicado no manifesto: {template}"
            )));
        }
    }
    if entradas.is_empty() {
        return Err(ErroNpc::Manifesto(String::from("manifesto vazio")));
    }
    Ok(Manifesto { entradas })
}

impl Manifesto {
    /// Analisa o manifesto embutido e confere cada blob contra o próprio SHA-256.
    pub(super) fn embutido() -> Result<Self, ErroNpc> {
        let texto = std::str::from_utf8(TSV)
            .map_err(|_| ErroNpc::Manifesto(String::from("TSV não é UTF-8")))?;
        let manifesto = analisar(texto)?;
        for (nome, entrada) in &manifesto.entradas {
            let blob = &BIN[entrada.offset..entrada.offset + entrada.length];
            if sha256_hex(blob) != entrada.sha256 {
                return Err(ErroNpc::HashDivergente {
                    template: nome.clone(),
                    banco: entrada.sha256.clone(),
                    esperado: sha256_hex(blob),
                });
            }
        }
        Ok(manifesto)
    }

    /// Quantidade de templates no manifesto.
    #[cfg(test)]
    pub(super) fn total(&self) -> usize {
        self.entradas.len()
    }

    /// Lista os templates do manifesto como hashes para uso em testes.
    #[cfg(test)]
    pub(super) fn templates_sha(&self) -> Vec<TemplateNpcSha> {
        self.entradas
            .iter()
            .map(|(nome, entrada)| TemplateNpcSha {
                template_name: nome.clone(),
                sha256: entrada.sha256.clone(),
            })
            .collect()
    }

    /// Confere o SHA-256 do banco contra o manifesto (já conferido contra o blob) e devolve o blob.
    pub(super) fn verificar(
        &self,
        template: &str,
        sha_banco: &str,
    ) -> Result<&'static [u8], ErroNpc> {
        let Some(entrada) = self.entradas.get(template) else {
            return Err(ErroNpc::TemplateAusente(template.to_string()));
        };
        if entrada.sha256 != sha_banco {
            return Err(ErroNpc::HashDivergente {
                template: template.to_string(),
                banco: sha_banco.to_string(),
                esperado: entrada.sha256.clone(),
            });
        }
        Ok(&BIN[entrada.offset..entrada.offset + entrada.length])
    }
}
