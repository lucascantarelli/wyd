//! Tick determinístico e ECS mínimo — `RF-CORE-001`/`RF-CORE-002` (`WYDCORE-F1`).
//!
//! O critério da fatia é reprodutibilidade: mesma semente e mesma cena produzem o mesmo
//! resumo em N execuções, e a sequência de um cenário fixo está congelada num teste de
//! regressão. Os testes de `C4` provam a ligação das portas e do relógio no tick com
//! implementações falsas, sem relógio real.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use wyd_core::entities::{Entidade, EntityId, Ponto};
use wyd_core::porta::eventos::{Evento, PortaDeEventos};
use wyd_core::porta::persistencia::{ErroPersistencia, FalhaDePersistencia, PortaDePersistencia};
use wyd_core::porta::relogio::Relogio;
use wyd_core::scene::Cena;
use wyd_core::sistema::{ErroDoSistema, NomeDoSistema, ORDEM_DOS_SISTEMAS};
use wyd_core::tick::{Simulacao, Sorteio};

#[derive(Clone, Default)]
struct RelogioFalso {
    agora: Arc<AtomicU64>,
    leituras: Arc<AtomicU64>,
}

impl Relogio for RelogioFalso {
    fn agora_ms(&self) -> u64 {
        self.leituras.fetch_add(1, Ordering::SeqCst);
        self.agora.load(Ordering::SeqCst)
    }
}

#[derive(Clone, Default)]
struct EventosFalsos {
    publicados: Arc<Mutex<Vec<Evento>>>,
}

impl PortaDeEventos for EventosFalsos {
    fn publicar(&mut self, evento: Evento) {
        self.publicados
            .lock()
            .expect("fila de eventos falsa")
            .push(evento);
    }

    fn drenar(&mut self) -> Vec<Evento> {
        self.publicados
            .lock()
            .expect("fila de eventos falsa")
            .drain(..)
            .collect()
    }
}

#[derive(Clone, Default)]
struct PersistenciaFalsa {
    registros: Arc<Mutex<BTreeMap<EntityId, Entidade>>>,
    tentativas: Arc<Mutex<Vec<EntityId>>>,
    falhas: Arc<Mutex<BTreeMap<EntityId, ErroPersistencia>>>,
}

impl PersistenciaFalsa {
    fn tentativas(&self) -> Vec<EntityId> {
        self.tentativas.lock().expect("tentativas falsas").clone()
    }

    fn salvo(&self, id: EntityId) -> Option<Entidade> {
        self.registros
            .lock()
            .expect("registros falsos")
            .get(&id)
            .copied()
    }

    fn falhar(&self, id: EntityId, motivo: ErroPersistencia) {
        self.falhas
            .lock()
            .expect("falhas falsas")
            .insert(id, motivo);
    }

    fn limpar_falhas(&self) {
        self.falhas.lock().expect("falhas falsas").clear();
    }
}

impl PortaDePersistencia for PersistenciaFalsa {
    fn salvar(&mut self, id: EntityId, entidade: Entidade) -> Result<(), ErroPersistencia> {
        self.tentativas.lock().expect("tentativas falsas").push(id);
        if let Some(motivo) = self.falhas.lock().expect("falhas falsas").get(&id).cloned() {
            return Err(motivo);
        }
        self.registros
            .lock()
            .expect("registros falsos")
            .insert(id, entidade);
        Ok(())
    }
}

fn cena() -> Cena {
    Cena::nova("teste", 20, 20)
}

fn populada(semente: u64) -> Simulacao {
    let mut sim = Simulacao::nova(semente, cena());
    let mundo = sim.mundo_mut();
    mundo.spawn(Entidade {
        posicao: Ponto::novo(2, 3),
        deslocamento: Ponto::novo(1, 2),
        vida: 10,
    });
    mundo.spawn(Entidade {
        posicao: Ponto::novo(18, 19),
        deslocamento: Ponto::novo(4, 4),
        vida: 5,
    });
    mundo.spawn(Entidade {
        posicao: Ponto::novo(0, 0),
        deslocamento: Ponto::novo(-3, -3),
        vida: 1,
    });
    sim
}

#[test]
fn mesmo_seed_produz_o_mesmo_resumo_em_n_execucoes() {
    let mut resumos = Vec::new();
    for _ in 0..3 {
        let mut sim = populada(42);
        for _ in 0..50 {
            sim.avancar();
        }
        resumos.push(sim.resumo());
    }
    assert_eq!(resumos[0], resumos[1]);
    assert_eq!(resumos[1], resumos[2]);
}

#[test]
fn sementes_diferentes_mudam_o_resumo() {
    let mut a = populada(1);
    let mut b = populada(2);
    a.avancar();
    b.avancar();
    assert_ne!(a.resumo(), b.resumo());
}

#[test]
fn posicao_e_limitada_a_cena() {
    let mut sim = Simulacao::nova(7, Cena::nova("borda", 10, 10));
    let id = sim.mundo_mut().spawn(Entidade {
        posicao: Ponto::novo(9, 9),
        deslocamento: Ponto::novo(5, 5),
        vida: 1,
    });
    sim.avancar();
    let entidade = sim.mundo().get(id).expect("entidade viva");
    assert_eq!(entidade.posicao, Ponto::novo(9, 9));

    let id = sim.mundo_mut().spawn(Entidade {
        posicao: Ponto::novo(0, 0),
        deslocamento: Ponto::novo(-4, -4),
        vida: 1,
    });
    sim.avancar();
    let entidade = sim.mundo().get(id).expect("entidade viva");
    assert_eq!(entidade.posicao, Ponto::novo(0, 0));
}

#[test]
fn mundo_faz_crud_e_a_ordem_e_a_dos_identificadores() {
    let mut sim = Simulacao::nova(3, cena());
    let primeiro = sim.mundo_mut().spawn(Entidade::default());
    let segundo = sim.mundo_mut().spawn(Entidade::default());
    assert_eq!(sim.mundo().len(), 2);
    assert_eq!(sim.mundo().ids(), vec![primeiro, segundo]);
    assert!(sim.mundo().get(primeiro).is_some());

    assert!(sim.mundo_mut().despawn(primeiro));
    assert!(!sim.mundo_mut().despawn(primeiro));
    assert_eq!(sim.mundo().len(), 1);
    assert_eq!(sim.mundo().ids(), vec![segundo]);
}

#[test]
fn regressao_de_tick() {
    let mut sim = populada(42);
    for _ in 0..3 {
        sim.avancar();
    }
    assert_eq!(
        sim.resumo(),
        "tick=3;sorteio=142435135655313518;mundo=1:5,9:1,2;2:19,19:4,4;3:0,0:-3,-3;"
    );
}

#[test]
fn sistemas_rodam_na_ordem_fixa_e_o_resultado_fica_estavel() {
    let mut sim = populada(42);
    sim.avancar();

    assert_eq!(
        sim.ordem_do_ultimo_tick(),
        [
            NomeDoSistema::Entrada,
            NomeDoSistema::Movimento,
            NomeDoSistema::Combate,
            NomeDoSistema::Habilidade,
            NomeDoSistema::Ia,
            NomeDoSistema::Saida,
        ]
    );
    assert_eq!(sim.ordem_do_ultimo_tick(), ORDEM_DOS_SISTEMAS);
    assert!(sim.erros_do_ultimo_tick().is_empty());
    assert_eq!(
        sim.resumo(),
        "tick=1;sorteio=1409286176;mundo=1:3,5:1,2;2:19,19:4,4;3:0,0:-3,-3;"
    );

    let mut sorteio = Sorteio::novo(42);
    sorteio.proximo();
    assert_eq!(
        sim.resumo(),
        format!(
            "tick=1;sorteio={};mundo={}",
            sorteio.estado(),
            sim.mundo().resumo()
        )
    );
}

#[test]
fn erro_de_sistema_nao_interrompe_o_lote() {
    let mut sim = Simulacao::nova(7, Cena::nova("limites", 10, 10));
    let estourada = sim.mundo_mut().spawn(Entidade {
        posicao: Ponto::novo(10, 10),
        deslocamento: Ponto::novo(i32::MAX, 0),
        vida: 1,
    });
    let normal = sim.mundo_mut().spawn(Entidade {
        posicao: Ponto::novo(2, 2),
        deslocamento: Ponto::novo(1, 1),
        vida: 1,
    });

    sim.avancar();
    assert_eq!(sim.tick(), 1);
    assert_eq!(
        sim.mundo().get(estourada).expect("entidade").posicao,
        Ponto::novo(10, 10)
    );
    assert_eq!(
        sim.mundo().get(normal).expect("entidade").posicao,
        Ponto::novo(3, 3)
    );
    assert_eq!(
        sim.erros_do_ultimo_tick(),
        &[wyd_core::sistema::ErroRegistrado {
            sistema: NomeDoSistema::Movimento,
            erro: ErroDoSistema::DeslocamentoInvalido {
                entidade: estourada
            },
        }]
    );
    assert_eq!(
        sim.ordem_do_ultimo_tick(),
        [
            NomeDoSistema::Entrada,
            NomeDoSistema::Movimento,
            NomeDoSistema::Combate,
            NomeDoSistema::Habilidade,
            NomeDoSistema::Ia,
            NomeDoSistema::Saida,
        ]
    );

    sim.avancar();
    assert_eq!(sim.erros_do_ultimo_tick().len(), 1);
    assert_eq!(
        sim.mundo().get(normal).expect("entidade").posicao,
        Ponto::novo(4, 4)
    );
}

#[test]
fn cena_vazia_e_semente_zero_sao_deterministicas() {
    let mut a = Simulacao::nova(0, Cena::nova("vazia", 0, 0));
    let mut b = Simulacao::nova(0, Cena::nova("vazia", 0, 0));
    for _ in 0..5 {
        assert_eq!(a.avancar(), a.tick());
        b.avancar();
    }
    assert_eq!(a.resumo(), b.resumo());
    assert!(a.mundo().is_empty());
    assert_eq!(a.tick(), 5);
    assert_eq!(a.instante_do_ultimo_tick(), Some(0));
    assert_eq!(a.drenar_eventos().len(), 5);
    assert!(a.drenar_eventos().is_empty());
}

#[test]
fn tick_liga_relogio_e_eventos_falsos_sem_gravar_persistencia() {
    let relogio = RelogioFalso::default();
    relogio.agora.store(1_000, Ordering::SeqCst);
    let eventos = EventosFalsos::default();
    let persistencia = PersistenciaFalsa::default();
    let mut sim = Simulacao::com_portas(
        42,
        Cena::nova("portas", 10, 10),
        eventos.clone(),
        persistencia.clone(),
        relogio.clone(),
    );
    let id = sim.mundo_mut().spawn(Entidade {
        posicao: Ponto::novo(2, 2),
        deslocamento: Ponto::novo(1, 1),
        vida: 7,
    });

    assert_eq!(sim.avancar(), 1);
    assert_eq!(sim.tick(), 1);
    assert_eq!(sim.instante_do_ultimo_tick(), Some(1_000));
    assert_eq!(relogio.leituras.load(Ordering::SeqCst), 1);
    assert_eq!(sim.ordem_do_ultimo_tick(), ORDEM_DOS_SISTEMAS);
    assert!(sim.erros_do_ultimo_tick().is_empty());
    assert_eq!(persistencia.salvo(id), None);
    assert!(persistencia.tentativas().is_empty());
    assert_eq!(
        sim.drenar_eventos(),
        vec![Evento {
            assunto: String::from("tick"),
            origem: None,
        }]
    );
    assert!(sim.drenar_eventos().is_empty());

    relogio.agora.store(1_250, Ordering::SeqCst);
    sim.avancar();
    assert_eq!(sim.instante_do_ultimo_tick(), Some(1_250));
    assert_eq!(relogio.leituras.load(Ordering::SeqCst), 2);
    assert_eq!(sim.tick(), 2);
    assert_eq!(
        sim.mundo().get(id).expect("entidade viva").posicao,
        Ponto::novo(4, 4)
    );
    assert!(persistencia.tentativas().is_empty());
    assert_eq!(sim.drenar_eventos().len(), 1);
    assert_eq!(eventos.publicados.lock().expect("eventos falsos").len(), 0);
}

#[test]
fn checkpoint_grava_entidades_em_ordem_deterministica() {
    let persistencia = PersistenciaFalsa::default();
    let mut sim = Simulacao::com_portas(
        42,
        Cena::nova("checkpoint", 10, 10),
        EventosFalsos::default(),
        persistencia.clone(),
        RelogioFalso::default(),
    );
    assert_eq!(sim.checkpoint(), Ok(()));
    assert!(persistencia.tentativas().is_empty());
    let primeiro = sim.mundo_mut().spawn(Entidade {
        posicao: Ponto::novo(2, 2),
        deslocamento: Ponto::novo(1, 1),
        vida: 7,
    });
    let segundo = sim.mundo_mut().spawn(Entidade {
        posicao: Ponto::novo(5, 5),
        deslocamento: Ponto::novo(2, 0),
        vida: 3,
    });

    sim.avancar();
    assert!(persistencia.tentativas().is_empty());
    assert_eq!(sim.checkpoint(), Ok(()));
    assert_eq!(sim.tick(), 1);
    assert_eq!(persistencia.tentativas(), vec![primeiro, segundo]);
    assert_eq!(
        persistencia.salvo(primeiro),
        Some(Entidade {
            posicao: Ponto::novo(3, 3),
            deslocamento: Ponto::novo(1, 1),
            vida: 7,
        })
    );
    assert_eq!(
        persistencia.salvo(segundo),
        Some(Entidade {
            posicao: Ponto::novo(7, 5),
            deslocamento: Ponto::novo(2, 0),
            vida: 3,
        })
    );

    sim.avancar();
    assert_eq!(sim.checkpoint(), Ok(()));
    assert_eq!(
        persistencia
            .salvo(primeiro)
            .expect("entidade gravada")
            .posicao,
        Ponto::novo(4, 4)
    );
    assert_eq!(persistencia.tentativas().len(), 4);
}

#[test]
fn falha_de_persistencia_no_checkpoint_nao_para_as_seguintes() {
    let persistencia = PersistenciaFalsa::default();
    let mut sim = Simulacao::com_portas(
        7,
        cena(),
        EventosFalsos::default(),
        persistencia.clone(),
        RelogioFalso::default(),
    );
    let falha = sim.mundo_mut().spawn(Entidade::default());
    let salva = sim.mundo_mut().spawn(Entidade::default());
    persistencia.falhar(
        falha,
        ErroPersistencia::Indisponivel(String::from("falha falsa")),
    );

    sim.avancar();
    assert!(sim.erros_do_ultimo_tick().is_empty());
    assert!(persistencia.tentativas().is_empty());

    assert_eq!(
        sim.checkpoint(),
        Err(vec![FalhaDePersistencia {
            entidade: falha,
            motivo: ErroPersistencia::Indisponivel(String::from("falha falsa")),
        }])
    );
    assert_eq!(persistencia.tentativas(), vec![falha, salva]);
    assert_eq!(persistencia.salvo(falha), None);
    assert_eq!(persistencia.salvo(salva), Some(Entidade::default()));
    assert_eq!(sim.ordem_do_ultimo_tick(), ORDEM_DOS_SISTEMAS);
    assert_eq!(sim.drenar_eventos().len(), 1);
    assert_eq!(sim.avancar(), 2);
    assert_eq!(sim.tick(), 2);

    persistencia.limpar_falhas();
    assert_eq!(sim.checkpoint(), Ok(()));
    assert_eq!(persistencia.salvo(falha), Some(Entidade::default()));
}

#[test]
fn checkpoint_devolve_todas_as_falhas_em_ordem_deterministica() {
    let persistencia = PersistenciaFalsa::default();
    let mut sim = Simulacao::com_portas(
        7,
        cena(),
        EventosFalsos::default(),
        persistencia.clone(),
        RelogioFalso::default(),
    );
    let primeiro = sim.mundo_mut().spawn(Entidade {
        vida: 1,
        ..Entidade::default()
    });
    let segundo = sim.mundo_mut().spawn(Entidade::default());
    let terceiro = sim.mundo_mut().spawn(Entidade {
        vida: 3,
        ..Entidade::default()
    });
    let erro_indisponivel = ErroPersistencia::Indisponivel(String::from("sem banco"));
    let erro_invalido = ErroPersistencia::Invalida(String::from("estado inválido"));
    persistencia.falhar(primeiro, erro_indisponivel.clone());
    persistencia.falhar(terceiro, erro_invalido.clone());

    assert_eq!(
        sim.checkpoint(),
        Err(vec![
            FalhaDePersistencia {
                entidade: primeiro,
                motivo: erro_indisponivel,
            },
            FalhaDePersistencia {
                entidade: terceiro,
                motivo: erro_invalido,
            },
        ])
    );
    assert_eq!(persistencia.tentativas(), vec![primeiro, segundo, terceiro]);
    assert_eq!(persistencia.salvo(primeiro), None);
    assert_eq!(persistencia.salvo(segundo), Some(Entidade::default()));
    assert_eq!(persistencia.salvo(terceiro), None);
    assert_eq!(sim.tick(), 0);
}
