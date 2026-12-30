//! Prêmios de nível (`content.level_item`): seleção pura por classe, build e faixa de nível.
//!
//! A tabela de conteúdo copia o `LevelItem.txt`: `type_id = -1` vale para qualquer classe,
//! `type_id = 0` independente dos pontos e `1`/`2`/`3` pedem mais pontos em STR/INT/DEX.
//! Quando o personagem não tem uma build estrita (empate ou pontos zerados), a seleção
//! continua determinística: usa a linha de classe de menor `ordinal`. Os `extras` posicionais
//! trazem pares `(efeito, valor)`; o refino vem de `EF_SANC` (`43`, valor 0–15).

use std::collections::BTreeMap;

/// `type_id` que entrega o item independente da classe.
pub const TIPO_INDEPENDENTE_DE_CLASSE: i16 = -1;
/// `type_id` que entrega o item independente dos pontos.
pub const TIPO_INDEPENDENTE_DE_PONTOS: i16 = 0;
/// `type_id` para build com mais pontos em STR.
pub const TIPO_BUILD_STR: i16 = 1;
/// `type_id` para build com mais pontos em INT.
pub const TIPO_BUILD_INT: i16 = 2;
/// `type_id` para build com mais pontos em DEX.
pub const TIPO_BUILD_DEX: i16 = 3;
/// `EF_SANC` (`ItemEffect.h`): refino do item no par de efeito.
pub const EF_SANC: u8 = 43;

/// Linha de `content.level_item` candidata a prêmio de nível.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PremioDeNivel {
    /// Identidade da linha (`content.level_item.ordinal`).
    pub ordinal: i16,
    /// Nível em que o prêmio é entregue.
    pub level: i16,
    /// Classe do cliente (`0`–`3`).
    pub class_id: i16,
    /// Tipo do arquivo (`-1`, `0`, `1`, `2` ou `3`).
    pub type_id: i16,
    /// Item entregue (`content.item_catalog.item_index`).
    pub item_index: i32,
    /// Refino extraído de `extras` (`EF_SANC`, 0 quando ausente).
    pub refino: u8,
}

/// Refino do prêmio a partir dos pares `(efeito, valor)` de `content.level_item.extras`.
///
/// Usa o primeiro par `EF_SANC` (`43`) com valor `0..=15`; sem par válido, devolve 0.
#[must_use]
pub fn refino_dos_extras(extras: &[i16]) -> u8 {
    extras
        .as_chunks::<2>()
        .0
        .iter()
        .find(|par| par[0] == i16::from(EF_SANC) && (0..=15).contains(&par[1]))
        .and_then(|par| u8::try_from(par[1]).ok())
        .unwrap_or(0)
}

/// Tipo de build a partir dos pontos base: `1` STR, `2` INT, `3` DEX; `0` em empate.
#[must_use]
pub fn tipo_de_build(forca: i16, inteligencia: i16, destreza: i16) -> i16 {
    if forca > inteligencia && forca > destreza {
        TIPO_BUILD_STR
    } else if inteligencia > forca && inteligencia > destreza {
        TIPO_BUILD_INT
    } else if destreza > forca && destreza > inteligencia {
        TIPO_BUILD_DEX
    } else {
        TIPO_INDEPENDENTE_DE_PONTOS
    }
}

/// Seleciona um prêmio por nível atravessado entre `level_expected + 1` e `level_after`.
///
/// A prioridade por nível é: tipo da build, tipo independente de pontos, tipo independente
/// de classe e, por fim, a linha da própria classe com menor `ordinal`.
#[must_use]
pub fn selecionar_premios_de_nivel(
    level_expected: i32,
    level_after: i32,
    class_id: i16,
    forca: i16,
    inteligencia: i16,
    destreza: i16,
    candidatos: &[PremioDeNivel],
) -> Vec<PremioDeNivel> {
    if level_after <= level_expected {
        return Vec::new();
    }
    let build = tipo_de_build(forca, inteligencia, destreza);
    let mut escolhidos: BTreeMap<i16, (u8, PremioDeNivel)> = BTreeMap::new();
    for premio in candidatos.iter().copied() {
        let level = i32::from(premio.level);
        if level <= level_expected || level > level_after {
            continue;
        }
        let prioridade = if premio.type_id == TIPO_INDEPENDENTE_DE_CLASSE {
            2
        } else if premio.class_id == class_id {
            if build != TIPO_INDEPENDENTE_DE_PONTOS && premio.type_id == build {
                0
            } else if premio.type_id == TIPO_INDEPENDENTE_DE_PONTOS {
                1
            } else {
                3
            }
        } else {
            continue;
        };
        let melhor = escolhidos
            .get(&premio.level)
            .is_none_or(|(prioridade_atual, atual)| {
                (prioridade, premio.ordinal) < (*prioridade_atual, atual.ordinal)
            });
        if melhor {
            escolhidos.insert(premio.level, (prioridade, premio));
        }
    }
    escolhidos.into_values().map(|(_, premio)| premio).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn premio(ordinal: i16, level: i16, class_id: i16, type_id: i16, item: i32) -> PremioDeNivel {
        PremioDeNivel {
            ordinal,
            level,
            class_id,
            type_id,
            item_index: item,
            refino: 0,
        }
    }

    #[test]
    fn refino_dos_extras_usa_ef_sanc_no_intervalo_de_refino() {
        assert_eq!(refino_dos_extras(&[43, 3, 2, 20, 42, 40]), 3);
        assert_eq!(refino_dos_extras(&[43, 5, 60, 16, 0, 0]), 5);
        assert_eq!(refino_dos_extras(&[15, 15, 15, 15, 15, 15]), 0);
        assert_eq!(refino_dos_extras(&[43, 20, 0, 0]), 0);
        assert_eq!(refino_dos_extras(&[]), 0);
    }

    #[test]
    fn tipo_de_build_exige_maioria_estrita() {
        assert_eq!(tipo_de_build(10, 5, 1), TIPO_BUILD_STR);
        assert_eq!(tipo_de_build(5, 10, 1), TIPO_BUILD_INT);
        assert_eq!(tipo_de_build(5, 1, 10), TIPO_BUILD_DEX);
        assert_eq!(tipo_de_build(10, 10, 1), TIPO_INDEPENDENTE_DE_PONTOS);
        assert_eq!(tipo_de_build(0, 0, 0), TIPO_INDEPENDENTE_DE_PONTOS);
    }

    #[test]
    fn escolhe_um_premio_por_nivel_e_prefere_a_build() {
        let candidatos = [
            premio(1, 29, 0, 1, 1147),
            premio(6, 29, 0, 2, 1147),
            premio(32, 154, 0, 1, 869),
            premio(34, 154, 0, 2, 854),
            premio(153, 154, 3, 1, 824),
            premio(154, 154, 3, 3, 839),
        ];
        let forca = selecionar_premios_de_nivel(28, 160, 0, 10, 5, 1, &candidatos);
        assert_eq!(forca, vec![candidatos[0], candidatos[2]]);
        let inteligencia = selecionar_premios_de_nivel(28, 154, 0, 5, 10, 1, &candidatos);
        assert_eq!(inteligencia, vec![candidatos[1], candidatos[3]]);
        let destreza = selecionar_premios_de_nivel(153, 154, 3, 1, 5, 10, &candidatos);
        assert_eq!(destreza, vec![candidatos[5]]);
    }

    #[test]
    fn empate_usa_tipo_zero_ou_fallback_da_classe_e_ignora_fora_da_faixa() {
        let candidatos = [
            premio(10, 29, 3, 0, 1606),
            premio(1, 29, 0, 1, 1147),
            premio(2, 34, 0, 1, 1159),
            premio(31, 149, 0, -1, 2368),
        ];
        let classe3 = selecionar_premios_de_nivel(28, 29, 3, 0, 0, 0, &candidatos);
        assert_eq!(classe3, vec![candidatos[0]]);
        let classe0 = selecionar_premios_de_nivel(28, 35, 0, 0, 0, 0, &candidatos);
        assert_eq!(classe0, vec![candidatos[1], candidatos[2]]);
        let independente = selecionar_premios_de_nivel(148, 150, 1, 10, 5, 1, &candidatos);
        assert_eq!(independente, vec![candidatos[3]]);
    }
}
