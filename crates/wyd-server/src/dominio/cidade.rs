//! Regras puras de cidade para o ponto de entrada em cena.
//!
//! A tabela fixa reproduz as cinco cidades da referência OpenWYD (`g_pGuildZone`): IDs `0`–`4`,
//! `CityLimit` inclusivo e `CitySpawnX/Y` sem jitter (D2=A, D3=A). Os valores do cliente 7662
//! continuam `H` até a validação real (`lacunas.md` §43 do `wyd-server`).

use wyd_core::modelo::personagem::{cidade_valida, PersonagemResumo};
use wyd_core::modelo::posicao::Ponto;

/// Dados fixos de uma cidade da referência.
struct Cidade {
    id: i16,
    min_x: i32,
    max_x: i32,
    min_y: i32,
    max_y: i32,
    spawn_x: i32,
    spawn_y: i32,
}

const CIDADES: [Cidade; 5] = [
    Cidade {
        id: 0,
        min_x: 2052,
        max_x: 2171,
        min_y: 2052,
        max_y: 2163,
        spawn_x: 2086,
        spawn_y: 2093,
    },
    Cidade {
        id: 1,
        min_x: 2432,
        max_x: 2675,
        min_y: 1672,
        max_y: 1767,
        spawn_x: 2494,
        spawn_y: 1707,
    },
    Cidade {
        id: 2,
        min_x: 2448,
        max_x: 2476,
        min_y: 1966,
        max_y: 2024,
        spawn_x: 2453,
        spawn_y: 2000,
    },
    Cidade {
        id: 3,
        min_x: 3605,
        max_x: 3690,
        min_y: 3090,
        max_y: 3260,
        spawn_x: 3652,
        spawn_y: 3122,
    },
    Cidade {
        id: 4,
        min_x: 1036,
        max_x: 1072,
        min_y: 1700,
        max_y: 1760,
        spawn_x: 1050,
        spawn_y: 1706,
    },
];

impl Cidade {
    fn contem(&self, posicao: Ponto) -> bool {
        (self.min_x..=self.max_x).contains(&posicao.x)
            && (self.min_y..=self.max_y).contains(&posicao.y)
    }

    fn spawn(&self) -> Ponto {
        Ponto::novo(self.spawn_x, self.spawn_y)
    }
}

/// Devolve o ID da cidade cujo `CityLimit` contém a posição, ou `None` fora de todas.
#[must_use]
pub fn cidade_em(posicao: Ponto) -> Option<i16> {
    CIDADES
        .iter()
        .find(|cidade| cidade.contem(posicao))
        .map(|cidade| cidade.id)
}

/// Devolve o ponto-base de spawn da cidade `id`; ID fora de `0..=4` é recusado.
#[must_use]
pub fn spawn_de(id: i16) -> Option<Ponto> {
    CIDADES
        .iter()
        .find(|cidade| cidade.id == id)
        .map(Cidade::spawn)
}

/// Ponto de entrada em cena do personagem.
///
/// Com `last_city` válido, usa o spawn base da cidade; sem valor ou com ID inválido, mantém o
/// comportamento anterior (`pos_x`/`pos_y`, `recall` ou `(2096, 2096)`).
#[must_use]
pub fn posicao_de_entrada(personagem: &PersonagemResumo) -> Ponto {
    personagem
        .last_city
        .and_then(spawn_de)
        .unwrap_or_else(|| personagem.posicao_inicial())
}

/// Cidade de retorno usada pelo `_MSG_Restart` (`0x0289`).
///
/// Prefere a última cidade observada pelo servidor (D5=T1); sem ela, usa a cidade da posição
/// atual; sem nenhuma das duas, cai em Armia (`0`), o mesmo ponto-base da referência.
#[must_use]
pub fn cidade_de_retorno(ultima_cidade: Option<i16>, posicao_atual: Ponto) -> i16 {
    if let Some(cidade) = ultima_cidade.filter(|&id| cidade_valida(id)) {
        return cidade;
    }
    cidade_em(posicao_atual).unwrap_or(0)
}

/// Spawn base do `_MSG_Restart` (`0x0289`) para a última cidade ou, sem ela, para a cidade
/// da posição atual ou Armia.
#[must_use]
pub fn spawn_de_retorno(ultima_cidade: Option<i16>, posicao_atual: Ponto) -> Ponto {
    let cidade = cidade_de_retorno(ultima_cidade, posicao_atual);
    spawn_de(cidade).expect("cidade_de_retorno devolve ID de cidade da tabela")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn personagem_em(x: i16, y: i16) -> PersonagemResumo {
        PersonagemResumo {
            pos_x: x,
            pos_y: y,
            recall_x: 1,
            recall_y: 2,
            ..PersonagemResumo::default()
        }
    }

    #[test]
    fn tabela_tem_as_cinco_cidades_e_spawn_em_cada_id() {
        assert_eq!(CIDADES.len(), 5);
        for id in 0..=4 {
            let spawn = spawn_de(id).expect("cidade válida");
            assert_eq!(cidade_em(spawn), Some(id), "spawn {id} dentro do limite");
        }
        assert_eq!(spawn_de(0), Some(Ponto::novo(2086, 2093)));
        assert_eq!(spawn_de(1), Some(Ponto::novo(2494, 1707)));
        assert_eq!(spawn_de(2), Some(Ponto::novo(2453, 2000)));
        assert_eq!(spawn_de(3), Some(Ponto::novo(3652, 3122)));
        assert_eq!(spawn_de(4), Some(Ponto::novo(1050, 1706)));
        assert_eq!(spawn_de(5), None);
        assert_eq!(spawn_de(-1), None);
    }

    #[test]
    fn limites_sao_inclusivos_e_recusam_o_lado_de_fora() {
        for (id, canto, fora) in [
            (0, (2052, 2052), (2051, 2052)),
            (0, (2171, 2163), (2172, 2163)),
            (1, (2675, 1767), (2675, 1768)),
            (2, (2448, 2024), (2447, 2024)),
            (3, (3690, 3260), (3690, 3261)),
            (4, (1036, 1700), (1036, 1699)),
        ] {
            assert_eq!(
                cidade_em(Ponto::novo(canto.0, canto.1)),
                Some(id),
                "canto {canto:?}"
            );
            assert_eq!(
                cidade_em(Ponto::novo(fora.0, fora.1)),
                None,
                "fora {fora:?}"
            );
        }
        assert_eq!(cidade_em(Ponto::novo(0, 0)), None);
        assert_eq!(cidade_em(Ponto::novo(2086, 2093 - 42)), None);
    }

    #[test]
    fn entrada_usa_spawn_da_cidade_e_ignora_posicao_do_portal() {
        let mut personagem = personagem_em(2116, 2100);
        personagem.last_city = Some(0);
        assert_eq!(
            posicao_de_entrada(&personagem),
            Ponto::novo(2086, 2093),
            "Armia nasce no ponto base, não no teleporte"
        );
        assert_eq!((personagem.pos_x, personagem.pos_y), (2116, 2100));
        assert_eq!((personagem.recall_x, personagem.recall_y), (1, 2));

        personagem.last_city = Some(4);
        assert_eq!(posicao_de_entrada(&personagem), Ponto::novo(1050, 1706));
    }

    #[test]
    fn retorno_prefere_ultima_cidade_e_tem_fallback_para_posicao_e_armia() {
        assert_eq!(
            spawn_de_retorno(Some(4), Ponto::novo(2116, 2100)),
            Ponto::novo(1050, 1706),
            "última cidade da sessão (Noatum)"
        );
        assert_eq!(
            spawn_de_retorno(None, Ponto::novo(2116, 2100)),
            Ponto::novo(2086, 2093),
            "sem última cidade usa a cidade da posição atual (Armia)"
        );
        assert_eq!(
            spawn_de_retorno(None, Ponto::novo(2100, 2040)),
            Ponto::novo(2086, 2093),
            "fora de cidade sem última cidade cai em Armia"
        );
        assert_eq!(
            spawn_de_retorno(Some(5), Ponto::novo(1050, 1706)),
            Ponto::novo(1050, 1706),
            "ID inválido é ignorado e usa a posição atual"
        );
    }

    #[test]
    fn entrada_sem_cidade_ou_com_id_invalido_mantem_a_posicao_salva() {
        for last_city in [None, Some(5), Some(-1)] {
            let mut personagem = personagem_em(2116, 2100);
            personagem.last_city = last_city;
            assert_eq!(
                posicao_de_entrada(&personagem),
                Ponto::novo(2116, 2100),
                "last_city={last_city:?}"
            );
        }
        let mut sem_posicao = PersonagemResumo {
            recall_x: 10,
            recall_y: 20,
            ..PersonagemResumo::default()
        };
        sem_posicao.last_city = None;
        assert_eq!(posicao_de_entrada(&sem_posicao), Ponto::novo(10, 20));
    }
}
