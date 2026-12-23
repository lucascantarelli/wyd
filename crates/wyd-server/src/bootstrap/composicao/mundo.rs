//! Operações de presença no mundo compartilhado do `MotorDoCanal`.

use wyd_core::modelo::atributos::Entidade;
use wyd_core::modelo::id::EntityId;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::tick::Simulacao;
use wyd_sim::movement::{deslocamento, TERRENO_NEUTRO_BPS};

use crate::dominio::teleporte::Teleporte;

use super::MotorDoCanal;

/// Delta por eixo entre `atual` e `destino`, recusando estouro de `i32`.
fn delta_verificado(atual: Ponto, destino: Ponto) -> Result<(i32, i32), String> {
    let dx = destino
        .x
        .checked_sub(atual.x)
        .ok_or_else(|| String::from("deslocamento x inválido"))?;
    let dy = destino
        .y
        .checked_sub(atual.y)
        .ok_or_else(|| String::from("deslocamento y inválido"))?;
    Ok((dx, dy))
}

/// Limita a magnitude de um delta ao passo calculado pelo `wyd-sim`, preservando o sinal.
fn limitar_ao_passo(delta: i32, passo: u64) -> i32 {
    let magnitude = u64::from(delta.unsigned_abs()).min(passo);
    if delta < 0 {
        i32::try_from(magnitude)
            .map(|valor| -valor)
            .unwrap_or(i32::MIN)
    } else {
        i32::try_from(magnitude).unwrap_or(i32::MAX)
    }
}

fn passo_de_um_tick(velocidade: u32) -> u64 {
    deslocamento(velocidade, 1, TERRENO_NEUTRO_BPS)
}

/// Aplica o deslocamento limitado ao passo de um tick, zera o deslocamento e drena eventos.
fn aplicar_passo(
    simulacao: &mut Simulacao,
    id: EntityId,
    dx: i32,
    dy: i32,
    passo: u64,
) -> Result<Ponto, String> {
    let dx = limitar_ao_passo(dx, passo);
    let dy = limitar_ao_passo(dy, passo);
    {
        let Some(entidade) = simulacao.mundo_mut().get_mut(id) else {
            return Err(format!("entidade {} ausente no mundo", id.get()));
        };
        entidade.deslocamento = Ponto::novo(dx, dy);
    }
    simulacao.avancar();
    let resultado = simulacao.mundo_mut().get_mut(id).map(|entidade| {
        let posicao = entidade.posicao;
        entidade.deslocamento = Ponto::novo(0, 0);
        posicao
    });
    let _ = simulacao.drenar_eventos();
    resultado.ok_or_else(|| format!("entidade {} ausente após o tick", id.get()))
}

impl MotorDoCanal {
    /// Insere uma entidade no mundo compartilhado do canal e devolve o identificador.
    #[must_use]
    pub fn spawn(&self, entidade: Entidade) -> EntityId {
        self.simulacao().mundo_mut().spawn(entidade)
    }

    /// Remove a entidade do mundo compartilhado; `false` quando o identificador não existe.
    pub fn despawn(&self, id: EntityId) -> bool {
        self.simulacao().mundo_mut().despawn(id)
    }

    /// Posição atual da entidade no mundo compartilhado.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de erro quando a entidade não existe.
    pub fn posicao(&self, id: EntityId) -> Result<Ponto, String> {
        self.simulacao()
            .mundo()
            .get(id)
            .map(|entidade| entidade.posicao)
            .ok_or_else(|| format!("entidade {} ausente no mundo", id.get()))
    }

    /// Move a entidade para `destino` imediatamente, sem clamp de passo nem avanço de tick.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de erro quando a entidade não existe ou o destino está fora da cena.
    pub fn teleportar_para(&self, id: EntityId, destino: Ponto) -> Result<Teleporte, String> {
        let mut simulacao = self.simulacao();
        if !simulacao.cena().contem(destino) {
            return Err(format!(
                "destino ({},{}) fora da cena",
                destino.x, destino.y
            ));
        }
        let origem = simulacao
            .mundo()
            .get(id)
            .ok_or_else(|| format!("entidade {} ausente no mundo", id.get()))?
            .posicao;
        let entidade = simulacao
            .mundo_mut()
            .get_mut(id)
            .ok_or_else(|| format!("entidade {} ausente no mundo", id.get()))?;
        entidade.posicao = destino;
        entidade.deslocamento = Ponto::novo(0, 0);
        Ok(Teleporte { origem, destino })
    }

    /// Aplica um passo até `destino` com velocidade derivada do próprio destino, avança um tick
    /// do core e devolve a posição resultante.
    ///
    /// O passo por eixo é o deslocamento puro do `wyd-sim` em terreno neutro; o limite da cena e
    /// a validação do deslocamento continuam no sistema `Movimento` do core.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de erro quando a entidade não existe ou o deslocamento estoura `i32`.
    pub fn mover_para(&self, id: EntityId, destino: Ponto) -> Result<Ponto, String> {
        self.mover_com_passo(id, destino, |dx, dy| {
            let velocidade =
                u32::try_from(u64::from(dx.unsigned_abs()).max(u64::from(dy.unsigned_abs())))
                    .unwrap_or(u32::MAX);
            passo_de_um_tick(velocidade)
        })
    }

    fn mover_com_passo(
        &self,
        id: EntityId,
        destino: Ponto,
        passo: impl FnOnce(i32, i32) -> u64,
    ) -> Result<Ponto, String> {
        let mut simulacao = self.simulacao();
        let atual = simulacao
            .mundo()
            .get(id)
            .ok_or_else(|| format!("entidade {} ausente no mundo", id.get()))?
            .posicao;
        let (dx, dy) = delta_verificado(atual, destino)?;
        let passo = passo(dx, dy);
        aplicar_passo(&mut simulacao, id, dx, dy, passo)
    }

    /// Aplica um passo de um tick com a `velocidade` informada, usando o deslocamento puro do
    /// `wyd-sim` em terreno neutro, e devolve a posição resultante.
    ///
    /// O deslocamento é zerado depois do tick para que o personagem não continue andando sozinho;
    /// o limite da cena e a validação do deslocamento continuam no sistema `Movimento` do core.
    ///
    /// # Errors
    ///
    /// Devolve uma descrição de erro quando a entidade não existe ou o deslocamento estoura `i32`.
    pub fn mover_para_com_velocidade(
        &self,
        id: EntityId,
        destino: Ponto,
        velocidade: u32,
    ) -> Result<Ponto, String> {
        self.mover_com_passo(id, destino, |_, _| passo_de_um_tick(velocidade))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use wyd_core::scene::Cena;
    use wyd_sim::movement::FORMULA_VERSION;

    fn motor_com_cena(largura: i32, altura: i32) -> MotorDoCanal {
        MotorDoCanal::iniciar(Simulacao::nova(7, Cena::nova("teste", largura, altura)))
    }

    fn entidade_em(x: i32, y: i32) -> Entidade {
        Entidade {
            posicao: Ponto::novo(x, y),
            ..Entidade::default()
        }
    }

    #[test]
    fn passo_usa_deslocamento_do_sim_com_terreno_neutro_e_limita_por_eixo() {
        assert_eq!(FORMULA_VERSION, 1);
        let motor = motor_com_cena(100, 100);
        let id = motor.spawn(entidade_em(4, 5));
        let ticks = motor.ticks();

        let resultado = motor
            .mover_para_com_velocidade(id, Ponto::novo(9, 8), 4)
            .expect("passo válido");

        assert_eq!(resultado, Ponto::novo(8, 8));
        assert_eq!(motor.ticks(), ticks + 1);
        assert!(motor.resumo().contains(":8,8:"), "{}", motor.resumo());
        assert!(
            motor
                .simulacao
                .lock()
                .expect("simulacao")
                .drenar_eventos()
                .is_empty(),
            "passo deixou eventos no barramento"
        );
    }

    #[test]
    fn velocidade_maxima_atinge_destino_sem_estourar_passo() {
        let motor = motor_com_cena(100, 100);
        let id = motor.spawn(entidade_em(4, 5));
        let ticks = motor.ticks();

        let resultado = motor
            .mover_para_com_velocidade(id, Ponto::novo(50, 50), u32::MAX)
            .expect("passo saturado");

        assert_eq!(resultado, Ponto::novo(50, 50));
        assert_eq!(motor.ticks(), ticks + 1);
    }

    #[test]
    fn entidade_ausente_nao_avanca_tick() {
        let motor = motor_com_cena(100, 100);
        let id = motor.spawn(entidade_em(4, 5));
        assert!(motor.despawn(id));
        let ticks = motor.ticks();

        for erro in [
            motor
                .mover_para_com_velocidade(id, Ponto::novo(9, 8), 4)
                .expect_err("entidade removida"),
            motor
                .mover_para(id, Ponto::novo(9, 8))
                .expect_err("entidade removida"),
        ] {
            assert!(erro.contains("ausente no mundo"), "{erro}");
        }
        assert_eq!(motor.ticks(), ticks, "passo inválido não avança a cena");
    }

    #[test]
    fn velocidade_zero_nao_move_e_avanca_um_tick() {
        let motor = motor_com_cena(100, 100);
        let id = motor.spawn(entidade_em(4, 5));
        let ticks = motor.ticks();

        let resultado = motor
            .mover_para_com_velocidade(id, Ponto::novo(9, 8), 0)
            .expect("passo válido");

        assert_eq!(resultado, Ponto::novo(4, 5));
        assert_eq!(motor.ticks(), ticks + 1);
        assert!(motor.resumo().contains(":4,5:"), "{}", motor.resumo());
    }

    #[test]
    fn sentido_negativo_tambem_limita_cada_eixo_pelo_passo() {
        let motor = motor_com_cena(100, 100);
        let id = motor.spawn(entidade_em(10, 10));

        let resultado = motor
            .mover_para_com_velocidade(id, Ponto::novo(0, 0), 3)
            .expect("passo válido");

        assert_eq!(resultado, Ponto::novo(7, 7));
    }

    #[test]
    fn mover_para_preserva_o_destino_e_consome_a_formula() {
        let motor = motor_com_cena(100, 100);
        let id = motor.spawn(entidade_em(4, 5));

        let resultado = motor
            .mover_para(id, Ponto::novo(9, 8))
            .expect("passo válido");

        assert_eq!(resultado, Ponto::novo(9, 8));
    }

    #[test]
    fn saturacao_do_sim_e_convertida_sem_estourar_i32() {
        assert_eq!(limitar_ao_passo(i32::MIN, u64::MAX), i32::MIN);
        assert_eq!(limitar_ao_passo(i32::MAX, u64::MAX), i32::MAX);
        assert_eq!(limitar_ao_passo(-10, 4), -4);
        assert_eq!(limitar_ao_passo(10, 4), 4);
    }
}
