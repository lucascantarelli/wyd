//! Operações de presença no mundo compartilhado do `MotorDoCanal`.

use wyd_core::modelo::id::EntityId;
use wyd_core::modelo::posicao::Ponto;

use super::MotorDoCanal;

impl MotorDoCanal {
    /// Remove a entidade do mundo compartilhado; `false` quando o identificador não existe.
    pub fn despawn(&self, id: EntityId) -> bool {
        self.simulacao().mundo_mut().despawn(id)
    }

    /// Posição atual da entidade no mundo, quando ela existe.
    #[must_use]
    pub fn posicao(&self, id: EntityId) -> Option<Ponto> {
        self.simulacao()
            .mundo()
            .get(id)
            .map(|entidade| entidade.posicao)
    }

    /// Aplica um passo até `destino`, avança um tick do core e devolve a posição resultante.
    ///
    /// O deslocamento é zerado depois do tick para que o personagem não continue andando sozinho;
    /// o limite da cena e a validação do deslocamento continuam no sistema `Movimento` do core.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de erro quando a entidade não existe ou o deslocamento estoura `i32`.
    pub fn mover_para(&self, id: EntityId, destino: Ponto) -> Result<Ponto, String> {
        let mut simulacao = self.simulacao();
        let atual = simulacao
            .mundo()
            .get(id)
            .ok_or_else(|| format!("entidade {} ausente no mundo", id.get()))?
            .posicao;
        let dx = destino
            .x
            .checked_sub(atual.x)
            .ok_or_else(|| String::from("deslocamento x inválido"))?;
        let dy = destino
            .y
            .checked_sub(atual.y)
            .ok_or_else(|| String::from("deslocamento y inválido"))?;
        let Some(entidade) = simulacao.mundo_mut().get_mut(id) else {
            return Err(format!("entidade {} ausente no mundo", id.get()));
        };
        entidade.deslocamento = Ponto::novo(dx, dy);
        simulacao.avancar();
        let resultado = simulacao
            .mundo()
            .get(id)
            .map(|entidade| entidade.posicao)
            .ok_or_else(|| format!("entidade {} ausente após o tick", id.get()))?;
        if let Some(entidade) = simulacao.mundo_mut().get_mut(id) {
            entidade.deslocamento = Ponto::novo(0, 0);
        }
        let _ = simulacao.drenar_eventos();
        Ok(resultado)
    }
}
