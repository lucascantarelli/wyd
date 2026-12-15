//! Contrato público dos bots: configuração, relatório e executor.

use std::time::Instant;

use wyd_bots::adaptador::ambiente::local::AmbienteLocal;
use wyd_bots::config::{Alvo, PerfilCarga};
use wyd_bots::porta::ambiente::PortaDeAmbiente;
use wyd_bots::reporting::RelatorioCarga;
use wyd_bots::scenario_runner::{executar, Cenario};

#[test]
fn perfil_e_alvo_sao_validados_antes_do_socket() {
    assert!(PerfilCarga::referencia().validar().is_ok());
    assert!(PerfilCarga {
        conexoes: 0,
        ..PerfilCarga::referencia()
    }
    .validar()
    .is_err());
    assert!(Alvo::parse("127.0.0.1:7100").is_ok());
}

#[test]
fn carga_invalida_nao_abre_conexao() {
    let perfil = PerfilCarga {
        duracao_ms: 0,
        ..PerfilCarga::referencia()
    };
    assert!(executar(Cenario::Carga(perfil), Alvo::local()).is_err());
}

#[test]
fn ambiente_local_entrega_alvo_e_relogio() {
    let alvo = Alvo::parse("127.0.0.1:7100").expect("alvo válido");
    let ambiente = AmbienteLocal::novo(alvo);
    assert_eq!(ambiente.alvo(), alvo);
    let antes = Instant::now();
    assert!(ambiente.agora() >= antes);
}

#[test]
fn relatorio_tem_hash_estavel_e_sem_corpo() {
    let a = RelatorioCarga::novo(4, 4, 0, vec![1, 2, 3, 4]);
    let b = RelatorioCarga::novo(4, 4, 0, vec![4, 3, 2, 1]);
    assert_eq!(a.hash(), b.hash());
    assert!(!a.json().contains("corpo"));
    assert_eq!(a.p95_ms, 4);
}
