use wyd_core::modelo::atributos::Entidade;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::scene::Cena;
use wyd_core::tick::Simulacao;

use super::MotorDoCanal;
use crate::dominio::teleporte::Teleporte;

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
fn teleporte_move_alem_do_passo_sem_avancar_tick() {
    let motor = motor_com_cena(4096, 4096);
    let id = motor.spawn(entidade_em(2116, 2100));
    let ticks = motor.ticks();

    let resultado = motor
        .teleportar_para(id, Ponto::novo(1044, 1724))
        .expect("teleporte válido");

    assert_eq!(
        resultado,
        Teleporte {
            origem: Ponto::novo(2116, 2100),
            destino: Ponto::novo(1044, 1724),
        }
    );
    assert_eq!(motor.posicao(id).expect("posição"), Ponto::novo(1044, 1724));
    assert_eq!(
        motor.ticks(),
        ticks,
        "teleporte não avança tick de movimento"
    );
    assert!(motor.resumo().contains(":1044,1724:"), "{}", motor.resumo());
}

#[test]
fn teleporte_recusa_destino_fora_da_cena_sem_mover() {
    let motor = motor_com_cena(100, 100);
    let id = motor.spawn(entidade_em(4, 5));
    let erro = motor
        .teleportar_para(id, Ponto::novo(100, 50))
        .expect_err("fora da cena");
    assert!(erro.contains("fora da cena"), "{erro}");
    assert_eq!(motor.posicao(id).expect("posição"), Ponto::novo(4, 5));
}
