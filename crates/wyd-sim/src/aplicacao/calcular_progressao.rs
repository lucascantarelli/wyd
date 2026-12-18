//! Caso de uso de progressão (`S3`).
//!
//! Compõe as duas operações de [`crate::dominio::progressao`] na ordem documentada: aplica a EXP
//! recebida com a curva do conteúdo (`grant_exp`) e calcula quanto falta para o próximo nível
//! (`exp_to_next`). Nenhuma curva é inventada no crate.

use crate::dominio::progressao::{exp_to_next, grant_exp, ExpTable};
use crate::modelo::nivel::LevelState;

/// Resultado de aplicar experiência: estado novo e EXP que falta para subir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultadoProgressao {
    /// Nível e EXP dentro dele depois da aplicação.
    pub estado: LevelState,
    /// EXP que falta para o próximo nível; `None` no teto.
    pub exp_para_proximo: Option<u64>,
}

/// Aplica a EXP recebida e devolve o estado e a distância até o próximo nível.
#[must_use]
pub fn calcular_progressao(
    estado: LevelState,
    exp_recebida: u64,
    tabela: &impl ExpTable,
) -> ResultadoProgressao {
    let estado = grant_exp(estado, exp_recebida, tabela);
    let exp_para_proximo = exp_to_next(estado, tabela);
    ResultadoProgressao {
        estado,
        exp_para_proximo,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::progressao::ExpCurve;

    #[test]
    fn sobe_de_nivel_e_devolve_o_que_falta() {
        let tabela = ExpCurve::new(vec![0, 100, 300]).expect("curva válida");
        let resultado = calcular_progressao(LevelState::default(), 150, &tabela);
        assert_eq!(resultado.estado.level, 2);
        assert_eq!(resultado.estado.exp_into_level, 50);
        assert_eq!(resultado.exp_para_proximo, Some(150));
    }

    #[test]
    fn no_teto_nao_ha_proximo_nivel() {
        let tabela = ExpCurve::new(vec![0, 100]).expect("curva válida");
        let resultado = calcular_progressao(LevelState::default(), 500, &tabela);
        assert_eq!(resultado.estado.level, 2);
        assert_eq!(resultado.estado.exp_into_level, 400);
        assert_eq!(resultado.exp_para_proximo, None);
    }
}
