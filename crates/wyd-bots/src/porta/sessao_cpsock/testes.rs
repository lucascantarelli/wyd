//! Testes puros de `B7.1`: porta falsa em memória, prazo e segredo em `Debug`.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::porta::relogio::PortaDeRelogio;

use super::{
    CredencialCpsock, ErroDeSessao, EventoDaSessao, MotivoDeFechamento, MotivoDeRecusa,
    PassoDeSessao, PortaDeSessaoCpsock, PrazoDaSessao,
};

struct RelogioFixo(Instant);

impl PortaDeRelogio for RelogioFixo {
    fn agora(&self) -> Instant {
        self.0
    }
}

#[derive(Default)]
struct EstadoFalso {
    aberta: bool,
    eventos: VecDeque<EventoDaSessao>,
    acoes: Vec<PassoDeSessao>,
    logouts: usize,
}

#[derive(Default)]
struct SessaoFalsa {
    estado: Mutex<EstadoFalso>,
}

impl SessaoFalsa {
    fn enfileirar(&self, eventos: impl IntoIterator<Item = EventoDaSessao>) {
        let mut estado = self.estado.lock().expect("estado");
        estado.eventos.extend(eventos);
    }

    fn acoes(&self) -> Vec<PassoDeSessao> {
        self.estado.lock().expect("estado").acoes.clone()
    }

    fn logouts(&self) -> usize {
        self.estado.lock().expect("estado").logouts
    }
}

impl PortaDeSessaoCpsock for SessaoFalsa {
    fn abrir(
        &self,
        _credencial: &CredencialCpsock,
        _slot: i16,
        _timeout: Duration,
    ) -> Result<(), ErroDeSessao> {
        self.estado.lock().expect("estado").aberta = true;
        Ok(())
    }

    fn enviar_action(&self, passo: PassoDeSessao, _timeout: Duration) -> Result<(), ErroDeSessao> {
        let mut estado = self.estado.lock().expect("estado");
        if !estado.aberta {
            return Err(ErroDeSessao::Fechada);
        }
        estado.acoes.push(passo);
        Ok(())
    }

    fn receber_evento(&self, timeout: Duration) -> Result<EventoDaSessao, ErroDeSessao> {
        if timeout.is_zero() {
            return Err(ErroDeSessao::TempoEsgotado);
        }
        let mut estado = self.estado.lock().expect("estado");
        if !estado.aberta {
            return Err(ErroDeSessao::Fechada);
        }
        estado
            .eventos
            .pop_front()
            .ok_or(ErroDeSessao::TempoEsgotado)
    }

    fn logout(&self, _timeout: Duration) -> Result<(), ErroDeSessao> {
        let mut estado = self.estado.lock().expect("estado");
        estado.aberta = false;
        estado.logouts += 1;
        Ok(())
    }

    fn fechar(&self) -> Result<(), ErroDeSessao> {
        self.estado.lock().expect("estado").aberta = false;
        Ok(())
    }
}

fn credencial() -> CredencialCpsock {
    CredencialCpsock::nova("admin2", "senha-de-teste", Some("4321".into()))
}

#[test]
fn credencial_oculta_senha_e_pin_no_debug() {
    let credencial = credencial();
    let texto = format!("{credencial:?}");
    assert!(texto.contains("admin2"));
    assert!(!texto.contains("senha-de-teste"));
    assert!(!texto.contains("4321"));
    assert_eq!(credencial.conta(), "admin2");
    assert_eq!(credencial.senha(), "senha-de-teste");
    assert_eq!(credencial.pin(), Some("4321"));
    let sem_pin = CredencialCpsock::nova("admin2", "senha-de-teste", None);
    assert_eq!(sem_pin.pin(), None);
    assert!(!format!("{sem_pin:?}").contains("senha-de-teste"));
}

#[test]
fn porta_falsa_entrega_eventos_na_ordem_e_fecha() {
    let porta = SessaoFalsa::default();
    let prazo = Duration::from_millis(10);
    porta.abrir(&credencial(), 1, prazo).expect("abre");
    let eventos = vec![
        EventoDaSessao::LoginAceito,
        EventoDaSessao::PinAceito,
        EventoDaSessao::SelecaoAceita,
        EventoDaSessao::PersonagemEntrou { slot: 1 },
        EventoDaSessao::AcaoAceita {
            client_tick: 7,
            pos_x: 9,
            pos_y: 8,
        },
        EventoDaSessao::Recusa {
            motivo: MotivoDeRecusa::SelecaoRecusada,
        },
        EventoDaSessao::Painel {
            texto: String::from("mensagem"),
        },
        EventoDaSessao::Fechado {
            motivo: MotivoDeFechamento::Logout,
        },
    ];
    porta.enfileirar(eventos.clone());
    let recebidos: Vec<_> = (0..eventos.len())
        .map(|_| porta.receber_evento(prazo).expect("evento"))
        .collect();
    assert_eq!(recebidos, eventos);
    assert_eq!(
        porta.receber_evento(prazo),
        Err(ErroDeSessao::TempoEsgotado)
    );
    let passo = PassoDeSessao {
        client_tick: 7,
        destino_x: 9,
        destino_y: 8,
    };
    porta.enviar_action(passo, prazo).expect("ação");
    assert_eq!(porta.acoes(), vec![passo]);
    porta.logout(prazo).expect("logout");
    assert_eq!(porta.logouts(), 1);
    assert_eq!(porta.receber_evento(prazo), Err(ErroDeSessao::Fechada));
}

#[test]
fn prazo_esgota_e_timeout_zero_nao_consome_fila() {
    let base = Instant::now();
    let inicio = RelogioFixo(base);
    let prazo = PrazoDaSessao::novo(Duration::from_millis(10), &inicio);
    assert_eq!(
        prazo.restante(&RelogioFixo(base + Duration::from_millis(4))),
        Ok(Duration::from_millis(6))
    );
    assert_eq!(
        prazo.restante(&RelogioFixo(base + Duration::from_millis(10))),
        Err(ErroDeSessao::TempoEsgotado)
    );
    let zerado = PrazoDaSessao::novo(Duration::ZERO, &inicio);
    assert_eq!(zerado.restante(&inicio), Err(ErroDeSessao::TempoEsgotado));

    let porta = SessaoFalsa::default();
    porta
        .abrir(&credencial(), 0, Duration::from_millis(10))
        .expect("abre");
    porta.enfileirar([EventoDaSessao::LoginAceito]);
    assert_eq!(
        porta.receber_evento(Duration::ZERO),
        Err(ErroDeSessao::TempoEsgotado)
    );
    assert_eq!(
        porta.receber_evento(Duration::from_millis(1)),
        Ok(EventoDaSessao::LoginAceito)
    );
}
