use super::*;
use std::sync::{Arc, Mutex};
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc::{self, UnboundedSender};
use wyd_core::entities::{Entidade, EntityId};
use wyd_core::porta::persistencia::{ErroPersistencia, PortaDePersistencia};

#[derive(Clone, Default)]
struct PersistenciaFalsa {
    salvas: Arc<Mutex<Vec<EntityId>>>,
    aviso: Option<UnboundedSender<EntityId>>,
    falha: bool,
}

impl PersistenciaFalsa {
    fn nova() -> (Self, Arc<Mutex<Vec<EntityId>>>) {
        let salvas = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                salvas: Arc::clone(&salvas),
                ..Self::default()
            },
            salvas,
        )
    }
}

impl PortaDePersistencia for PersistenciaFalsa {
    fn salvar(&mut self, id: EntityId, _entidade: Entidade) -> Result<(), ErroPersistencia> {
        self.salvas.lock().expect("salvas falsas").push(id);
        if let Some(aviso) = &self.aviso {
            let _ = aviso.send(id);
        }
        if self.falha {
            return Err(ErroPersistencia::Indisponivel(String::from("falha falsa")));
        }
        Ok(())
    }
}

fn motor() -> MotorDoCanal {
    MotorDoCanal::do_canal(&Canal::novo(1, 1).expect("canal"))
}

#[test]
fn motor_do_canal_roda_o_tick_do_core_e_e_deterministico() {
    let canal = Canal::novo(1, 1).expect("canal");
    let mut primeiro = MotorDoCanal::do_canal(&canal);
    let mut segundo = MotorDoCanal::do_canal(&Canal::novo(1, 1).expect("canal"));
    assert_eq!(primeiro.ticks(), 1);
    assert_eq!(primeiro.avancar(), 2);
    assert_eq!(segundo.avancar(), 2);
    assert_eq!(primeiro.resumo(), segundo.resumo());
    assert!(primeiro.resumo().starts_with("tick=2;"));
    assert_ne!(
        primeiro.resumo(),
        MotorDoCanal::do_canal(&Canal::novo(1, 2).expect("canal")).resumo()
    );
}

#[test]
fn cena_do_canal_usa_o_mapa_real_e_limita_a_borda() {
    use wyd_core::modelo::atributos::Entidade;
    use wyd_core::modelo::posicao::Ponto;
    let motor = motor();
    let id = motor.spawn(Entidade {
        posicao: Ponto::novo(2096, 2096),
        ..Entidade::default()
    });

    let passo = motor
        .mover_para_com_velocidade(id, Ponto::novo(2096, 2096), 1)
        .expect("passo no centro do mapa");
    assert_eq!(passo, Ponto::novo(2096, 2096));

    let borda = motor
        .mover_para_com_velocidade(id, Ponto::novo(5000, 5000), 4096)
        .expect("passo até a borda");
    assert_eq!(
        borda,
        Ponto::novo(4095, 4095),
        "a cena real limita a 4095, não a 0"
    );
}

#[tokio::test]
async fn shutdown_drena_e_restart_sobe_de_novo() {
    let fila = Arc::new(FilaEntrega::nova(8).unwrap());
    let (parar, receptor) = watch::channel(false);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let servidor = tokio::spawn({
        let fila = Arc::clone(&fila);
        async move { executar_em(listener, fila, motor(), receptor).await }
    });
    let mut cliente = tokio::net::TcpStream::connect(endereco).await.unwrap();
    cliente.write_all(b"ping").await.unwrap();
    drop(cliente);
    tokio::time::timeout(Duration::from_secs(5), async {
        while fila.pendentes() < 1 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    parar.send(true).unwrap();
    let resumo = servidor.await.unwrap().unwrap();
    assert_eq!(resumo.conexoes, 1);
    assert_eq!(resumo.drenados, 1);
    assert_eq!(resumo.ticks, 2);
    assert_eq!(fila.pendentes(), 0);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let (parar2, receptor2) = watch::channel(false);
    let servidor2 = tokio::spawn({
        let fila = Arc::clone(&fila);
        async move { executar_em(listener, fila, motor(), receptor2).await }
    });
    parar2.send(true).unwrap();
    let segundo = servidor2.await.unwrap().unwrap();
    assert_eq!(segundo.conexoes, 0);
    assert_eq!(segundo.ticks, 1);
}

#[test]
fn fila_recusa_overflow_e_capacidade_zero() {
    let fila = FilaEntrega::nova(1).unwrap();
    assert!(fila.enfileirar(Evento {
        conexao: 1,
        bytes: 1
    }));
    assert!(!fila.enfileirar(Evento {
        conexao: 2,
        bytes: 1
    }));
    assert!(FilaEntrega::nova(0).is_err());
    assert_eq!(fila.capacidade(), 1);
}

#[test]
fn motor_do_canal_consome_eventos_do_tick_sem_acumular() {
    let mut motor = motor();
    assert!(
        motor
            .simulacao
            .lock()
            .expect("simulacao")
            .drenar_eventos()
            .is_empty(),
        "tick de boot deixou eventos no barramento"
    );
    for _ in 0..100 {
        motor.avancar();
    }
    assert_eq!(motor.ticks(), 101);
    assert!(
        motor
            .simulacao
            .lock()
            .expect("simulacao")
            .drenar_eventos()
            .is_empty(),
        "ticks de avanço deixaram eventos no barramento"
    );
}

#[tokio::test]
async fn tick_nao_grava_e_release_grava_checkpoint_com_duble() {
    let (aviso, mut recebido) = mpsc::unbounded_channel();
    let persistencia = PersistenciaFalsa {
        aviso: Some(aviso),
        ..PersistenciaFalsa::default()
    };
    let salvas = Arc::clone(&persistencia.salvas);
    let canal = Canal::novo(1, 1).expect("canal");
    let mut motor = MotorDoCanal::com_persistencia(&canal, persistencia);
    assert!(
        salvas.lock().expect("salvas").is_empty(),
        "tick de boot não pode gravar"
    );
    let id = motor.spawn(Entidade::default());
    for _ in 0..100 {
        motor.avancar();
    }
    assert_eq!(motor.ticks(), 101);
    assert!(
        salvas.lock().expect("salvas").is_empty(),
        "tick não pode gravar"
    );
    let fila = Arc::new(FilaEntrega::nova(8).expect("fila"));
    let (parar, receptor) = watch::channel(false);
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let endereco = listener.local_addr().expect("endereco");
    let servidor = tokio::spawn(async move { executar_em(listener, fila, motor, receptor).await });

    let mut cliente = tokio::net::TcpStream::connect(endereco)
        .await
        .expect("connect");
    cliente.write_all(b"ping").await.expect("write");
    drop(cliente);

    let salvo = tokio::time::timeout(Duration::from_secs(5), recebido.recv())
        .await
        .expect("timeout do checkpoint")
        .expect("aviso do checkpoint");
    assert_eq!(salvo, id);
    parar.send(true).expect("parar");
    let resumo = servidor.await.expect("join").expect("executar");
    assert_eq!(resumo.conexoes, 1);
    assert_eq!(*salvas.lock().expect("salvas"), vec![id]);
}

#[tokio::test]
async fn release_sem_estado_persistido_nao_grava() {
    let (persistencia, salvas) = PersistenciaFalsa::nova();
    let canal = Canal::novo(1, 1).expect("canal");
    let motor = MotorDoCanal::com_persistencia(&canal, persistencia);
    let fila = Arc::new(FilaEntrega::nova(8).expect("fila"));
    let fila_servidor = Arc::clone(&fila);
    let (parar, receptor) = watch::channel(false);
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let endereco = listener.local_addr().expect("endereco");
    let servidor =
        tokio::spawn(async move { executar_em(listener, fila_servidor, motor, receptor).await });

    let mut cliente = tokio::net::TcpStream::connect(endereco)
        .await
        .expect("connect");
    cliente.write_all(b"ping").await.expect("write");
    drop(cliente);
    tokio::time::timeout(Duration::from_secs(5), async {
        while fila.pendentes() < 1 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("timeout da conexao");
    parar.send(true).expect("parar");

    let resumo = tokio::time::timeout(Duration::from_secs(5), servidor)
        .await
        .expect("timeout do release")
        .expect("join")
        .expect("executar");
    assert_eq!(resumo.conexoes, 1);
    assert!(salvas.lock().expect("salvas").is_empty());
}

#[tokio::test]
async fn falha_de_persistencia_no_release_vira_erro() {
    let persistencia = PersistenciaFalsa {
        falha: true,
        ..PersistenciaFalsa::default()
    };
    let canal = Canal::novo(1, 1).expect("canal");
    let motor = MotorDoCanal::com_persistencia(&canal, persistencia);
    let id = motor
        .simulacao
        .lock()
        .expect("simulacao")
        .mundo_mut()
        .spawn(Entidade::default());
    let fila = Arc::new(FilaEntrega::nova(8).expect("fila"));
    let fila_observada = Arc::clone(&fila);
    let (parar, receptor) = watch::channel(false);
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let endereco = listener.local_addr().expect("endereco");
    let servidor = tokio::spawn(async move { executar_em(listener, fila, motor, receptor).await });

    let mut cliente = tokio::net::TcpStream::connect(endereco)
        .await
        .expect("connect");
    cliente.write_all(b"ping").await.expect("write");
    drop(cliente);

    let resultado = tokio::time::timeout(Duration::from_secs(5), servidor)
        .await
        .expect("timeout do release")
        .expect("join");
    let _ = parar.send(true);
    assert_eq!(fila_observada.pendentes(), 0);
    match resultado {
        Err(Erro::Persistencia(falhas)) => {
            assert_eq!(falhas.len(), 1);
            assert_eq!(falhas[0].entidade, id);
            assert_eq!(
                falhas[0].motivo,
                ErroPersistencia::Indisponivel(String::from("falha falsa"))
            );
        }
        outro => panic!("esperado erro de persistencia, veio {outro:?}"),
    }
}
