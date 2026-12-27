//! Carregador comum dos assets de diálogo (`assets/npc/*.tsv`).
//!
//! Cada linha não vazia e sem `#` tem `chave<TAB>texto`; toda chave esperada precisa aparecer
//! uma vez e todo texto precisa caber em CP1252 e em 128 bytes.

use std::sync::OnceLock;

use super::encodacao::codificar_cp1252;
use super::npc::ErroNpc;

pub(super) const TEXTO_MAX: usize = 128;

fn validar_texto(chave: &str, texto: &'static str) -> Result<(), String> {
    if texto.is_empty() {
        return Err(format!("texto vazio em {chave}"));
    }
    let bytes = codificar_cp1252(texto).map_err(|erro| format!("{chave}: {erro}"))?;
    if bytes.len() > TEXTO_MAX {
        return Err(format!(
            "{chave}: {} bytes (máximo {TEXTO_MAX})",
            bytes.len()
        ));
    }
    Ok(())
}

/// Lê e valida o TSV na ordem das chaves esperadas.
pub(super) fn carregar<const N: usize>(
    asset: &'static str,
    chaves: &[&str; N],
) -> Result<[&'static str; N], String> {
    let mut textos: [Option<&'static str>; N] = [None; N];
    let mut vistos = 0usize;
    for (numero, linha) in asset.lines().enumerate() {
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let Some((chave, texto)) = linha.split_once('\t') else {
            return Err(format!("linha {} sem tab: {linha:?}", numero + 1));
        };
        let Some(indice) = chaves.iter().position(|nome| *nome == chave) else {
            return Err(format!("chave inválida na linha {}: {chave}", numero + 1));
        };
        if textos[indice].is_some() {
            return Err(format!("chave duplicada na linha {}: {chave}", numero + 1));
        }
        validar_texto(chave, texto)?;
        textos[indice] = Some(texto);
        vistos += 1;
    }
    if vistos != N {
        return Err(format!(
            "esperadas {N} chaves de diálogo, encontradas {vistos}"
        ));
    }
    let mut finais = [""; N];
    for (indice, valor) in textos.into_iter().enumerate() {
        finais[indice] = valor.ok_or_else(|| format!("falta {}", chaves[indice]))?;
    }
    Ok(finais)
}

/// Inicializa o cache do asset uma vez e converte a falha em [`ErroNpc::DialogoInvalido`].
pub(super) fn obter<T: 'static>(
    cache: &'static OnceLock<Result<T, String>>,
    carregar: fn() -> Result<T, String>,
) -> Result<&'static T, ErroNpc> {
    cache
        .get_or_init(carregar)
        .as_ref()
        .map_err(|motivo| ErroNpc::DialogoInvalido(motivo.clone()))
}
