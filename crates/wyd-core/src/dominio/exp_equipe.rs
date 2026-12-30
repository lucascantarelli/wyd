//! Rateio puro de EXP em equipe (`G-04` RF-PTY-003).
//!
//! O total do abate é dividido entre os membros elegíveis, proporcional ao
//! nível de cada um, sem duplicar o total. Membro morto ou fora do alcance não
//! recebe; a diferença de nível em relação ao matador é limitada por
//! `partydif` (`drops.md`, valor de jogo 200).

use crate::modelo::id::SessionId;
use crate::modelo::posicao::Ponto;

/// Diferença máxima de nível entre o matador e um membro para receber EXP
/// (`Etc Settings / partydif` em `drops.md`).
pub const PARTYDIF_PADRAO: i32 = 200;
/// Alcance em tiles (Chebyshev) para o membro receber EXP do abate; alinhado
/// ao raio de visão da cena (`G-04` "membro fora de alcance não recebe").
pub const ALCANCE_EXP_EQUIPE: u32 = 16;

/// Dados de um membro do grupo considerados no rateio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MembroDaEquipe {
    /// Sessão do membro.
    pub sessao: SessionId,
    /// Nível do membro (`1`–`400`, 1-based do banco).
    pub nivel: i32,
    /// Posição em cena do membro.
    pub posicao: Ponto,
    /// `false` quando o membro está morto.
    pub vivo: bool,
}

/// Parâmetros do rateio de EXP em equipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParametrosDeRateio {
    /// Diferença máxima de nível em relação ao matador (`partydif`).
    pub partydif: i32,
    /// Alcance Chebyshev em tiles.
    pub alcance: u32,
}

impl Default for ParametrosDeRateio {
    fn default() -> Self {
        Self {
            partydif: PARTYDIF_PADRAO,
            alcance: ALCANCE_EXP_EQUIPE,
        }
    }
}

/// Membro elegível ao rateio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MembroElegivel {
    /// Sessão do membro.
    pub sessao: SessionId,
    /// Nível do membro.
    pub nivel: i32,
}

fn na_alcance(origem: Ponto, membro: Ponto, alcance: u32) -> bool {
    origem.x.abs_diff(membro.x) <= alcance && origem.y.abs_diff(membro.y) <= alcance
}

/// Seleciona os membros elegíveis ao rateio.
///
/// Um membro é elegível quando está vivo, dentro do alcance da origem do abate
/// e a diferença absoluta de nível em relação ao matador não passa de
/// `partydif`. O matador é incluído se cumprir os mesmos critérios.
#[must_use]
pub fn membros_elegiveis(
    membros: &[MembroDaEquipe],
    origem: Ponto,
    nivel_matador: i32,
    parametros: ParametrosDeRateio,
) -> Vec<MembroElegivel> {
    membros
        .iter()
        .filter(|membro| {
            membro.vivo
                && na_alcance(origem, membro.posicao, parametros.alcance)
                && membro.nivel.saturating_sub(nivel_matador).abs() <= parametros.partydif
        })
        .map(|membro| MembroElegivel {
            sessao: membro.sessao,
            nivel: membro.nivel.max(1),
        })
        .collect()
}

/// Rateia `exp_total` entre os membros elegíveis proporcionalmente ao nível,
/// usando o método do maior resto para conservar o total exato.
///
/// Devolve pares `(sessão, exp)` na ordem dos membros elegíveis, omitindo
/// cotas zeradas. Lista vazia ou EXP não positiva devolve vazio.
#[must_use]
pub fn ratear_exp(exp_total: i64, membros: &[MembroElegivel]) -> Vec<(SessionId, i64)> {
    if exp_total <= 0 || membros.is_empty() {
        return Vec::new();
    }
    let total = i128::from(exp_total);
    let soma_niveis: i128 = membros
        .iter()
        .map(|membro| i128::from(membro.nivel.max(1)))
        .sum();
    let mut cotas: Vec<(SessionId, i64, i128)> = Vec::with_capacity(membros.len());
    let mut distribuido = 0i128;
    for membro in membros {
        let peso = i128::from(membro.nivel.max(1));
        let produto = total.saturating_mul(peso);
        let base = produto / soma_niveis;
        let resto = produto % soma_niveis;
        distribuido += base;
        cotas.push((
            membro.sessao,
            i64::try_from(base).unwrap_or(i64::MAX),
            resto,
        ));
    }
    let mut sobra = total.saturating_sub(distribuido).max(0);
    let mut ordem: Vec<usize> = (0..cotas.len()).collect();
    ordem.sort_by(|a, b| cotas[*b].2.cmp(&cotas[*a].2).then_with(|| a.cmp(b)));
    for indice in ordem {
        if sobra <= 0 {
            break;
        }
        if let Some((_, cota, _)) = cotas.get_mut(indice) {
            *cota = cota.saturating_add(1);
            sobra -= 1;
        }
    }
    cotas
        .into_iter()
        .filter(|(_, cota, _)| *cota > 0)
        .map(|(sessao, cota, _)| (sessao, cota))
        .collect()
}

/// Seleciona elegíveis e rateia a EXP em uma única chamada.
#[must_use]
pub fn distribuir_exp(
    exp_total: i64,
    membros: &[MembroDaEquipe],
    origem: Ponto,
    nivel_matador: i32,
    parametros: ParametrosDeRateio,
) -> Vec<(SessionId, i64)> {
    let elegiveis = membros_elegiveis(membros, origem, nivel_matador, parametros);
    ratear_exp(exp_total, &elegiveis)
}
