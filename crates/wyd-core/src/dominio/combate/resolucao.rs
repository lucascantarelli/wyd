//! Decisão de um golpe (`G-03`/frente 2): alcance, dano do `wyd-sim`, morte e
//! cadência.
//!
//! A fórmula completa (corpo a corpo x skill, crítico, aparo, resistência,
//! perfuração PvP, forçar e reflexo) mora em
//! [`wyd_sim::dominio::combate`]; este módulo só decide se o alvo está no
//! alcance, limita o dano à vida e classifica o resultado. Não lê relógio, não
//! sorteia e não persiste: o chamador passa posição, vida e o gerador.

use wyd_sim::dominio::combate::{
    resolver_golpe as resolver_golpe_sim, AlvoDeGolpe, CasterDeGolpe, EntradaDeGolpe, GeradorMsvc,
    GolpeResolvido, HabilidadeDeGolpe,
};

use super::ataque::AttackRules;
use super::morte::sem_vida;

/// Dados de um golpe antes da resolução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PedidoDeGolpe {
    /// Regras de alcance do atacante.
    pub regras: AttackRules,
    /// Posição do atacante.
    pub atacante: (i32, i32),
    /// Posição do alvo.
    pub alvo: (i32, i32),
    /// Vida atual do alvo.
    pub vida_alvo: u32,
    /// Atacante resolvido (`CurrentScore` + máscara de skills).
    pub caster: CasterDeGolpe,
    /// Alvo resolvido (`CurrentScore` + resistências).
    pub alvo_estado: AlvoDeGolpe,
    /// Skill do pacote; `None` = corpo a corpo.
    pub habilidade: Option<HabilidadeDeGolpe>,
    /// `DoubleCritical` calculado uma vez por pacote (corpo a corpo).
    pub critico_duplo: u8,
    /// Posição do alvo no `Dam[]` (proc de Lâmina Aérea só em `i == 0`).
    pub indice_alvo: u16,
    /// `true` quando o pacote tem `AttackTwo` ou maior.
    pub permite_proc_aereo: bool,
    /// Clima corrente (`0` neutro).
    pub clima: i32,
}

/// Resultado de um golpe que estava no alcance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultadoDeGolpe {
    /// `true` quando o golpe aplicou dano positivo.
    pub acertou: bool,
    /// Dano final; `-3`/`-4` são os códigos legados de aparo/bloqueio.
    pub dano: i32,
    /// Vida restante do alvo.
    pub vida_restante: u32,
    /// `true` quando a vida restante chegou a zero.
    pub morte: bool,
    /// `DoubleCritical` do pacote (inclui bit 4 do proc de Lâmina Aérea).
    pub critico_duplo: u8,
}

/// Decisão de um pedido de golpe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisaoDeGolpe {
    /// Alvo fora do alcance; nenhum dano e nenhuma morte.
    ForaDeAlcance,
    /// Golpe resolvido pelo alcance e pela fórmula do `wyd-sim`.
    Golpe(ResultadoDeGolpe),
}

fn aplicar(vida_alvo: u32, saida: GolpeResolvido) -> ResultadoDeGolpe {
    if saida.dano <= 0 {
        return ResultadoDeGolpe {
            acertou: false,
            dano: saida.dano,
            vida_restante: vida_alvo,
            morte: false,
            critico_duplo: saida.critico_duplo,
        };
    }
    let dano = saida.dano.cast_unsigned().min(vida_alvo);
    let restante = vida_alvo - dano;
    ResultadoDeGolpe {
        acertou: true,
        dano: i32::try_from(dano).unwrap_or(i32::MAX),
        vida_restante: restante,
        morte: sem_vida(restante),
        critico_duplo: saida.critico_duplo,
    }
}

/// Resolve um golpe: recusa alvo fora do alcance e, dentro dele, aplica a
/// fórmula do `wyd-sim` e a morte sobre a vida atual do alvo.
#[must_use]
pub fn resolver_golpe(pedido: &PedidoDeGolpe, rng: &mut GeradorMsvc) -> DecisaoDeGolpe {
    if !pedido.regras.in_range(pedido.atacante, pedido.alvo) {
        return DecisaoDeGolpe::ForaDeAlcance;
    }
    let entrada = EntradaDeGolpe {
        caster: pedido.caster,
        alvo: pedido.alvo_estado,
        habilidade: pedido.habilidade,
        critico_duplo: pedido.critico_duplo,
        indice_alvo: pedido.indice_alvo,
        permite_proc_aereo: pedido.permite_proc_aereo,
        clima: pedido.clima,
    };
    let saida = resolver_golpe_sim(rng, &entrada);
    DecisaoDeGolpe::Golpe(aplicar(pedido.vida_alvo, saida))
}

/// `true` quando um ataque pode ocorrer agora.
///
/// Sem ataque anterior (`None`) está pronto; com ataque anterior, exige que o
/// intervalo não seja anterior ao último ataque e alcance `cooldown_ms`.
#[must_use]
pub fn pronto_para_atacar(ultimo_ataque_ms: Option<u64>, agora_ms: u64, cooldown_ms: u64) -> bool {
    let Some(ultimo) = ultimo_ataque_ms else {
        return true;
    };
    agora_ms
        .checked_sub(ultimo)
        .is_some_and(|decorrido| decorrido >= cooldown_ms)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pedido(regras: AttackRules, alvo: (i32, i32), vida_alvo: u32) -> PedidoDeGolpe {
        PedidoDeGolpe {
            regras,
            atacante: (10, 10),
            alvo,
            vida_alvo,
            caster: CasterDeGolpe {
                dano_atual: 100,
                ..CasterDeGolpe::default()
            },
            alvo_estado: AlvoDeGolpe {
                e_jogador: true,
                ..AlvoDeGolpe::default()
            },
            habilidade: None,
            critico_duplo: 0,
            indice_alvo: 0,
            permite_proc_aereo: false,
            clima: 0,
        }
    }

    #[test]
    fn alvo_fora_do_alcance_nao_sofre_dano_nem_morte() {
        let regras = AttackRules::new(2, 1_000).expect("regras válidas");
        let mut rng = GeradorMsvc::novo(1);
        let decisao = resolver_golpe(&pedido(regras, (20, 10), 5), &mut rng);
        assert_eq!(decisao, DecisaoDeGolpe::ForaDeAlcance);
    }

    #[test]
    fn golpe_no_alcance_acerta_e_mata_ao_zerar_a_vida() {
        let regras = AttackRules::new(2, 1_000).expect("regras válidas");
        let mut rng = GeradorMsvc::novo(1);
        let decisao = resolver_golpe(&pedido(regras, (12, 12), 5), &mut rng);
        match decisao {
            DecisaoDeGolpe::Golpe(rodada) => {
                assert!(rodada.acertou);
                assert!(rodada.dano > 0);
                assert_eq!(rodada.vida_restante, 0);
                assert!(rodada.morte);
            }
            DecisaoDeGolpe::ForaDeAlcance => panic!("deveria acertar"),
        }
    }

    #[test]
    fn aparo_preserva_a_vida_e_devolve_codigo_legado() {
        let regras = AttackRules::new(2, 1_000).expect("regras válidas");
        let mut entrada = pedido(regras, (10, 10), 5);
        entrada.alvo_estado.destreza = 5_000;
        let mut rng = GeradorMsvc::novo(1);
        let decisao = resolver_golpe(&entrada, &mut rng);
        match decisao {
            DecisaoDeGolpe::Golpe(rodada) => {
                assert!(!rodada.acertou);
                assert_eq!(rodada.dano, -3);
                assert_eq!(rodada.vida_restante, 5);
                assert!(!rodada.morte);
            }
            DecisaoDeGolpe::ForaDeAlcance => panic!("deveria estar no alcance"),
        }
    }

    #[test]
    fn skill_com_afeto_de_dano_reduz_pela_resistencia() {
        let regras = AttackRules::new(2, 1_000).expect("regras válidas");
        let mut entrada = pedido(regras, (10, 10), 5_000);
        entrada.habilidade = Some(HabilidadeDeGolpe {
            indice: 2,
            mana_spent: 10,
            instance_type: 1,
            instance_value: 13,
            affect_value: 0,
            passive: false,
            max_target: 2,
            range_tiles: 3,
            aggressive: true,
            target_type: 1,
            party: false,
        });
        entrada.alvo_estado.resistencias = [100, 0, 0, 0];
        let mut rng = GeradorMsvc::novo(1);
        let decisao = resolver_golpe(&entrada, &mut rng);
        match decisao {
            DecisaoDeGolpe::Golpe(rodada) => {
                assert!(rodada.acertou);
                assert!(rodada.dano > 0);
            }
            DecisaoDeGolpe::ForaDeAlcance => panic!("deveria estar no alcance"),
        }
    }

    #[test]
    fn cadencia_respeita_cooldown_e_relogio_anterior() {
        assert!(pronto_para_atacar(None, 0, 1_000));
        assert!(!pronto_para_atacar(Some(1_000), 1_999, 1_000));
        assert!(pronto_para_atacar(Some(1_000), 2_000, 1_000));
        assert!(!pronto_para_atacar(Some(2_000), 1_000, 1_000));
    }
}
