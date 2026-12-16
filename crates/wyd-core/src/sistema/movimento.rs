//! Sistema de movimento do tick (`C3`).
//!
//! Calcula primeiro a posição seguinte de todas as entidades, na ordem determinística do
//! mundo, e só depois aplica as posições válidas limitadas à cena. A soma usa aritmética
//! verificada: uma entidade cujo deslocamento estoura `i32` devolve erro e fica parada,
//! sem impedir o movimento das demais nem os sistemas seguintes do lote.

use super::{ContextoDoSistema, ErroDoSistema, NomeDoSistema, ResultadoDoSistema};
use crate::modelo::id::EntityId;
use crate::modelo::posicao::Ponto;

/// Aplica deslocamento e limite da cena a todas as entidades.
pub fn executar(ctx: &mut ContextoDoSistema<'_>) -> ResultadoDoSistema {
    ctx.marcar_passo(NomeDoSistema::Movimento);

    let mut proximos: Vec<(EntityId, Ponto)> = Vec::new();
    let mut erro: Option<ErroDoSistema> = None;
    for (id, entidade) in ctx.mundo().iter() {
        let (Some(x), Some(y)) = (
            entidade.posicao.x.checked_add(entidade.deslocamento.x),
            entidade.posicao.y.checked_add(entidade.deslocamento.y),
        ) else {
            if erro.is_none() {
                erro = Some(ErroDoSistema::DeslocamentoInvalido { entidade: id });
            }
            continue;
        };
        proximos.push((id, ctx.cena().limitar(Ponto::novo(x, y))));
    }

    for (id, ponto) in proximos {
        if let Some(entidade) = ctx.mundo_mut().get_mut(id) {
            entidade.posicao = ponto;
        }
    }

    match erro {
        Some(erro) => Err(erro),
        None => Ok(()),
    }
}
