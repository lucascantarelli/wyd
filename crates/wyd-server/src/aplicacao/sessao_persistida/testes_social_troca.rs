//! Testes da reserva de ouro na troca entre jogadores (`G-06`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use wyd_core::dominio::troca::{ErroDeTroca, OfertaDeTroca};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};

use super::testes_social::{personagem, RepoSocial};
use super::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::canal::Canal;
use crate::porta::bau::MoedaDoBau;
use crate::porta::mundo::CenaDePersonagens;
use crate::porta::repositorio_sessao::TrocaDePersonagem;

#[derive(Default)]
struct CenaFalsa {
    estados: Mutex<HashMap<SessionId, (i64, [ItemResumo; 64])>>,
}

impl CenaDePersonagens for CenaFalsa {
    fn sincronizar_personagem(&self, sessao: SessionId, resumo: &PersonagemResumo) {
        self.estados
            .lock()
            .expect("cena")
            .insert(sessao, (resumo.coin, resumo.carry));
    }
}

fn compra(moeda_esperada: i64, moeda_resultante: i64) -> TrocaDePersonagem {
    TrocaDePersonagem {
        moeda_esperada,
        moeda_resultante,
        slot: 0,
        item_esperado: None,
        item_resultante: None,
    }
}

#[test]
fn troca_reserva_ouro_e_cancela_libera_gasto() {
    let (sa, sb) = (SessionId::novo(1), SessionId::novo(2));
    let repo = RepoSocial::new()
        .com_personagem(sa, personagem(1, 10))
        .com_personagem(sb, personagem(2, 10));
    let app = SessoesDoCanal::nova(Arc::new(repo), Canal::novo(1, 1).expect("canal"));
    let (conta, personagem_id) = (AccountId::novo(1), CharacterId::novo(1));
    app.troca_pedir(sa, sb).expect("pedido");
    let _id = app.troca_aceitar(sa, sb).expect("aceite");
    app.troca_ofertar(
        sa,
        OfertaDeTroca {
            slots: Vec::new(),
            moeda: 60,
        },
    )
    .expect("oferta");
    assert_eq!(app.moeda_reservada(sa), 60);
    assert_eq!(app.moeda_reservada(sb), 0);

    let reservado = ErroSessaoPersistida::Troca(ErroDeTroca::MoedaReservada);
    assert_eq!(
        app.persistir_comercio(sa, conta, personagem_id, compra(100, 30))
            .expect_err("gasto invade a reserva"),
        reservado
    );
    app.persistir_comercio(sa, conta, personagem_id, compra(100, 70))
        .expect("gasto dentro da parte livre");
    let deposito = MoedaDoBau {
        moeda_personagem_esperada: 100,
        moeda_personagem_resultante: 30,
        moeda_bau_esperada: 0,
        moeda_bau_resultante: 70,
    };
    assert_eq!(
        app.persistir_moeda_do_bau(sa, conta, personagem_id, deposito)
            .expect_err("depósito invade a reserva"),
        reservado
    );

    app.troca_cancelar(sa).expect("cancelar");
    assert_eq!(app.moeda_reservada(sa), 0);
    app.persistir_comercio(sa, conta, personagem_id, compra(100, 30))
        .expect("gasto liberado após cancelar");
    app.persistir_moeda_do_bau(sa, conta, personagem_id, deposito)
        .expect("depósito liberado após cancelar");
}

#[test]
fn troca_efetivada_sincroniza_moeda_e_inventario_dos_dois_na_cena() {
    let (sa, sb) = (SessionId::novo(1), SessionId::novo(2));
    let mut a = personagem(1, 10);
    a.carry[0] = ItemResumo {
        index: 1001,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let mut b = personagem(2, 10);
    b.coin = 50;
    b.carry[0] = ItemResumo {
        index: 2001,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let repo = RepoSocial::new()
        .com_personagem(sa, a)
        .com_personagem(sb, b);
    let cena = Arc::new(CenaFalsa::default());
    let app = SessoesDoCanal::nova(Arc::new(repo), Canal::novo(1, 1).expect("canal"))
        .com_cena(cena.clone());
    app.troca_pedir(sa, sb).expect("pedido");
    let _id = app.troca_aceitar(sa, sb).expect("aceite");
    app.troca_ofertar(
        sa,
        OfertaDeTroca {
            slots: vec![0],
            moeda: 10,
        },
    )
    .expect("oferta A");
    app.troca_ofertar(
        sb,
        OfertaDeTroca {
            slots: vec![0],
            moeda: 20,
        },
    )
    .expect("oferta B");
    assert!(matches!(
        app.troca_confirmar(sa).expect("confirma A"),
        super::ResultadoDaTroca::Aguardando
    ));
    app.troca_confirmar(sb).expect("confirma B");

    let estados = cena.estados.lock().expect("cena");
    let estado_a = estados.get(&sa).expect("A sincronizado");
    assert_eq!(estado_a.0, 110);
    assert_eq!(estado_a.1[0].index, 2001);
    let estado_b = estados.get(&sb).expect("B sincronizado");
    assert_eq!(estado_b.0, 40);
    assert_eq!(estado_b.1[0].index, 1001);
}
