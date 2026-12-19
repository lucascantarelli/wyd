//! Contrato público dos bots: configuração, portas, relatório e cenário.
//!
//! O submódulo `guardas` cobre importação entre camadas e teto de 300 linhas (`B6`).

#[path = "contrato/guardas.rs"]
mod guardas;

use std::sync::Arc;
use std::time::{Duration, Instant};

use wyd_bots::adaptador::ambiente::local::AmbienteLocal;
use wyd_bots::adaptador::relatorio::{json, texto};
use wyd_bots::aplicacao::executar_cenario::{executar, Resultado};
use wyd_bots::modelo::cenario::{Cenario, PerfilCarga};
use wyd_bots::porta::ambiente::{Alvo, PortaDeAmbiente};
use wyd_bots::porta::cliente_jogo::{ErroHttp, PortaDeCliente};
use wyd_bots::porta::relogio::PortaDeRelogio;
use wyd_bots::reporting::{PassoQa, RelatorioCarga, RelatorioQa};

struct ClienteProibido;

impl PortaDeCliente for ClienteProibido {
    fn status(&self, _rota: &str, _timeout: Duration) -> Result<u16, ErroHttp> {
        panic!("cliente chamado antes da validação")
    }
}

fn executar_sem_cliente(cenario: Cenario) -> Result<Resultado, String> {
    let alvo = Alvo::local();
    let cliente: Arc<dyn PortaDeCliente> = Arc::new(ClienteProibido);
    let relogio: Arc<dyn PortaDeRelogio> = Arc::new(AmbienteLocal::novo(alvo));
    executar(cenario, cliente, relogio)
}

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
    assert!(executar_sem_cliente(Cenario::Carga(perfil)).is_err());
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
    assert_eq!(json::hash(&a), json::hash(&b));
    assert!(!json::formatar(&a).contains("corpo"));
    assert_eq!(a.p95_ms, 4);
}

#[test]
fn limites_do_perfil_sao_fechados_nas_bordas() {
    let base = PerfilCarga::referencia();
    assert!(PerfilCarga {
        conexoes: 1,
        ..base
    }
    .validar()
    .is_ok());
    assert!(PerfilCarga {
        conexoes: 1_024,
        ..base
    }
    .validar()
    .is_ok());
    assert!(PerfilCarga {
        conexoes: 1_025,
        ..base
    }
    .validar()
    .is_err());
    assert!(PerfilCarga {
        duracao_ms: 1,
        ..base
    }
    .validar()
    .is_ok());
    assert!(PerfilCarga {
        duracao_ms: 60_000,
        ..base
    }
    .validar()
    .is_ok());
    assert!(PerfilCarga {
        duracao_ms: 60_001,
        ..base
    }
    .validar()
    .is_err());
    assert!(PerfilCarga {
        timeout_ms: 1,
        ..base
    }
    .validar()
    .is_ok());
    assert!(PerfilCarga {
        timeout_ms: 30_000,
        ..base
    }
    .validar()
    .is_ok());
    assert!(PerfilCarga {
        timeout_ms: 30_001,
        ..base
    }
    .validar()
    .is_err());
}

#[test]
fn cenario_invalido_falha_antes_do_socket() {
    assert!(executar_sem_cliente(Cenario::Convivencia {
        clientes: 0,
        timeout_ms: 1
    })
    .is_err());
    assert!(executar_sem_cliente(Cenario::Convivencia {
        clientes: 1,
        timeout_ms: 0
    })
    .is_err());
    let perfil = PerfilCarga {
        conexoes: 0,
        ..PerfilCarga::referencia()
    };
    assert!(executar_sem_cliente(Cenario::Carga(perfil)).is_err());
}

#[test]
fn relatorio_fixo_tem_json_texto_e_hash_estaveis() {
    let carga = RelatorioCarga::novo(4, 3, 1, vec![40, 10, 30, 20]);
    assert_eq!(
        json::formatar(&carga),
        "{\"conexoes\":4,\"sucesso\":3,\"erros\":1,\"erro_bps\":2500,\"p50_ms\":20,\"p95_ms\":40,\"p99_ms\":40,\"max_ms\":40}"
    );
    assert_eq!(json::hash(&carga), 0x938f_a6b9_9b02_2851);

    let qa = RelatorioQa {
        passos: vec![
            PassoQa {
                rota: "/health".to_string(),
                esperado: 200,
                obtido: Some(200),
                latencia_ms: 3,
            },
            PassoQa {
                rota: "/ready".to_string(),
                esperado: 200,
                obtido: Some(200),
                latencia_ms: 4,
            },
        ],
        falha: None,
    };
    assert_eq!(
        texto::formatar(&qa),
        "rota=/health;esperado=200;obtido=200;latencia_ms=3\nrota=/ready;esperado=200;obtido=200;latencia_ms=4\n"
    );
    assert_eq!(texto::hash(&qa), 0x4233_1397_6701_01b7);
}
