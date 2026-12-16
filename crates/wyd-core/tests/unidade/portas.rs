//! Contrato das portas de eventos, persistência e relógio e dos adaptadores em memória (`C0`/`C4`).
//!
//! A decisão de 2026-12-14 trocou os marcadores `events` e `persistence` por porta + adaptador
//! de memória, e removeu `observability` e `validation` do core. Estes testes provam que as
//! portas existem, que a ordem dos eventos é FIFO, que o repositório de teste não conhece SQL
//! e que o relógio em memória avança sem relógio real.

use wyd_core::adaptador::memoria::barramento::BarramentoEmMemoria;
use wyd_core::adaptador::memoria::relogio::RelogioEmMemoria;
use wyd_core::adaptador::memoria::repositorio::RepositorioEmMemoria;
use wyd_core::entities::{Entidade, Mundo};
use wyd_core::porta::eventos::{Evento, PortaDeEventos};
use wyd_core::porta::persistencia::PortaDePersistencia;
use wyd_core::porta::relogio::Relogio;

#[test]
fn barramento_preserva_ordem_e_drena() {
    let mut barramento = BarramentoEmMemoria::novo();
    let mundo = &mut Mundo::new();
    let origem = mundo.spawn(Entidade::default());
    let primeiro = Evento {
        assunto: String::from("entrada"),
        origem: Some(origem),
    };
    let segundo = Evento {
        assunto: String::from("saida"),
        origem: None,
    };

    barramento.publicar(primeiro.clone());
    barramento.publicar(segundo.clone());
    assert_eq!(barramento.drenar(), vec![primeiro, segundo]);
    assert!(barramento.drenar().is_empty());
}

#[test]
fn repositorio_guarda_e_devolve_entidade() {
    let mut mundo = Mundo::new();
    let entidade = Entidade {
        posicao: wyd_core::entities::Ponto::novo(3, 4),
        deslocamento: wyd_core::entities::Ponto::novo(1, 0),
        vida: 90,
    };
    let id = mundo.spawn(entidade);
    let mut repositorio = RepositorioEmMemoria::novo();

    repositorio.salvar(id, entidade).unwrap();
    assert_eq!(repositorio.carregar(id), Some(entidade));
}

#[test]
fn repositorio_atualiza_e_devolve_none_para_id_ausente() {
    let mut mundo = Mundo::new();
    let id = mundo.spawn(Entidade {
        vida: 10,
        ..Entidade::default()
    });
    let atualizada = Entidade {
        vida: 25,
        ..Entidade::default()
    };
    let mut repositorio = RepositorioEmMemoria::novo();
    repositorio.salvar(id, Entidade::default()).unwrap();
    repositorio.salvar(id, atualizada).unwrap();

    assert_eq!(repositorio.carregar(id), Some(atualizada));
    let ausente = mundo.spawn(Entidade::default());
    assert_eq!(repositorio.carregar(ausente), None);
}

#[test]
fn relogio_em_memoria_avanca_sem_relogio_real() {
    let relogio = RelogioEmMemoria::novo();
    assert_eq!(relogio.agora_ms(), 0);
    relogio.definir_ms(u64::MAX - 5);
    relogio.avancar_ms(10);
    assert_eq!(relogio.agora_ms(), u64::MAX);

    let relogio = RelogioEmMemoria::em(1_000);
    assert_eq!(relogio.agora_ms(), 1_000);
    relogio.avancar_ms(250);
    assert_eq!(relogio.agora_ms(), 1_250);
    relogio.definir_ms(42);
    assert_eq!(relogio.agora_ms(), 42);
}
