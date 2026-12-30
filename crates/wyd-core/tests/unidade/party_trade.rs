//! Testes puros de party (`G-04`), rateio de EXP em equipe e troca (`G-06`).

use wyd_core::dominio::exp_equipe::{
    distribuir_exp, membros_elegiveis, ratear_exp, MembroDaEquipe, MembroElegivel,
    ParametrosDeRateio, PARTYDIF_PADRAO,
};
use wyd_core::dominio::party::{ErroDeParty, GruposDeParty, MAX_MEMBROS_PARTY, PRAZO_CONVITE_MS};

use wyd_core::dominio::troca::{
    montar_troca, Confirmacao, ErroDeTroca, OfertaDeTroca, Trocas, FLAG_ITEM_PRESO,
    JANELA_DE_TROCA_MS, PRAZO_PEDIDO_MS,
};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::posicao::Ponto;

fn sessao(n: u64) -> SessionId {
    SessionId::novo(n)
}

fn personagem(n: u64, coin: i64) -> PersonagemResumo {
    PersonagemResumo {
        character_id: CharacterId::novo(n),
        account_id: AccountId::novo(n),
        level: 1,
        coin,
        ..PersonagemResumo::default()
    }
}

fn item(index: i16, qty: i32) -> ItemResumo {
    ItemResumo {
        index,
        qty,
        ..ItemResumo::VAZIO
    }
}

#[test]
fn party_cria_no_aceite_limita_oito_e_transfere_lider() {
    let mut grupos = GruposDeParty::novo();
    assert!(grupos.convidar(sessao(1), sessao(2), 0).is_ok());
    let id = grupos.aceitar(sessao(1), sessao(2), 10).expect("aceite");
    assert_eq!(grupos.grupo_de(sessao(1)), Some(id));
    assert_eq!(grupos.grupo(id).map(|g| g.lider()), Some(sessao(1)));
    assert_eq!(grupos.membros_de(sessao(2)), vec![sessao(1), sessao(2)]);

    for n in 3..=(MAX_MEMBROS_PARTY as u64) {
        grupos.convidar(sessao(1), sessao(n), 20).expect("convite");
        grupos.aceitar(sessao(1), sessao(n), 30).expect("aceite");
    }
    assert_eq!(
        grupos.convidar(sessao(1), sessao(MAX_MEMBROS_PARTY as u64 + 1), 40),
        Err(ErroDeParty::GrupoCheio)
    );
    assert_eq!(grupos.membros_de(sessao(1)).len(), MAX_MEMBROS_PARTY);

    grupos
        .transferir_lider(sessao(1), sessao(4))
        .expect("transferir");
    assert_eq!(grupos.grupo(id).map(|g| g.lider()), Some(sessao(4)));
    grupos.sair(sessao(4)).expect("sair do líder");
    assert_eq!(grupos.grupo(id).map(|g| g.lider()), Some(sessao(1)));
    grupos.sair(sessao(1)).expect("sair");
    assert!(grupos.grupo_de(sessao(1)).is_none());
    assert_eq!(grupos.grupo(id).map(|g| g.lider()), Some(sessao(2)));
    assert_eq!(grupos.membros_de(sessao(2)).len(), MAX_MEMBROS_PARTY - 2);
}

#[test]
fn party_visivel_so_para_outros_membros_do_mesmo_grupo() {
    let mut grupos = GruposDeParty::novo();
    assert!(grupos.outros_membros(sessao(1)).is_empty());
    grupos.convidar(sessao(1), sessao(2), 0).expect("convite B");
    grupos.aceitar(sessao(1), sessao(2), 1).expect("aceite B");
    grupos.convidar(sessao(1), sessao(3), 2).expect("convite C");
    grupos.aceitar(sessao(1), sessao(3), 3).expect("aceite C");
    assert_eq!(grupos.outros_membros(sessao(1)), vec![sessao(2), sessao(3)]);
    assert_eq!(grupos.outros_membros(sessao(2)), vec![sessao(1), sessao(3)]);
    grupos.sair(sessao(2)).expect("saída de B");
    assert_eq!(grupos.outros_membros(sessao(1)), vec![sessao(3)]);
    assert!(grupos.outros_membros(sessao(2)).is_empty());
}

#[test]
fn party_convite_expira_e_so_lider_convida() {
    let mut grupos = GruposDeParty::novo();
    grupos.convidar(sessao(1), sessao(2), 0).expect("convite");
    assert_eq!(
        grupos.aceitar(sessao(1), sessao(2), PRAZO_CONVITE_MS),
        Err(ErroDeParty::ConviteInvalido)
    );
    grupos.convidar(sessao(1), sessao(2), 100).expect("convite");
    grupos.aceitar(sessao(1), sessao(2), 200).expect("aceite");
    assert_eq!(
        grupos.convidar(sessao(2), sessao(3), 300),
        Err(ErroDeParty::SomenteLider)
    );
    grupos
        .convidar(sessao(1), sessao(3), 300)
        .expect("líder convida");
}

#[test]
fn party_dissolve_ao_sair_ultimo_e_promove_membro() {
    let mut grupos = GruposDeParty::novo();
    grupos.convidar(sessao(1), sessao(2), 0).expect("convite");
    let id = grupos.aceitar(sessao(1), sessao(2), 1).expect("aceite");
    grupos.sair(sessao(1)).expect("sair líder");
    assert_eq!(grupos.grupo(id).map(|g| g.lider()), Some(sessao(2)));
    grupos.sair(sessao(2)).expect("sair último");
    assert!(grupos.grupo(id).is_none());
}

#[test]
fn exp_equipe_rateia_por_nivel_e_conserva_o_total() {
    let membros = vec![
        MembroElegivel {
            sessao: sessao(1),
            nivel: 10,
        },
        MembroElegivel {
            sessao: sessao(2),
            nivel: 20,
        },
        MembroElegivel {
            sessao: sessao(3),
            nivel: 30,
        },
    ];
    let cotas = ratear_exp(1000, &membros);
    assert_eq!(cotas.iter().map(|(_, e)| e).sum::<i64>(), 1000);
    assert_eq!(cotas[0], (sessao(1), 167));
    assert_eq!(cotas[1], (sessao(2), 333));
    assert_eq!(cotas[2], (sessao(3), 500));
}

#[test]
fn exp_equipe_exclui_fora_de_alcance_morto_e_acima_de_partydif() {
    let origem = Ponto::novo(100, 100);
    let membros = vec![
        MembroDaEquipe {
            sessao: sessao(1),
            nivel: 10,
            posicao: origem,
            vivo: true,
        },
        MembroDaEquipe {
            sessao: sessao(2),
            nivel: 10,
            posicao: Ponto::novo(130, 100),
            vivo: true,
        },
        MembroDaEquipe {
            sessao: sessao(3),
            nivel: 10,
            posicao: Ponto::novo(101, 101),
            vivo: false,
        },
        MembroDaEquipe {
            sessao: sessao(4),
            nivel: 10 + PARTYDIF_PADRAO + 1,
            posicao: Ponto::novo(101, 101),
            vivo: true,
        },
        MembroDaEquipe {
            sessao: sessao(5),
            nivel: 10,
            posicao: Ponto::novo(101, 101),
            vivo: true,
        },
    ];
    let parametros = ParametrosDeRateio::default();
    let elegiveis = membros_elegiveis(&membros, origem, 10, parametros);
    assert_eq!(
        elegiveis.iter().map(|m| m.sessao).collect::<Vec<_>>(),
        vec![sessao(1), sessao(5)]
    );
    let cotas = distribuir_exp(101, &membros, origem, 10, parametros);
    assert_eq!(cotas.iter().map(|(_, e)| e).sum::<i64>(), 101);
    assert_eq!(cotas.len(), 2);
}

#[test]
fn trade_exige_duas_confirmacoes_e_alteracao_derruba_a_do_outro() {
    let mut trocas = Trocas::novo();
    trocas.pedir(sessao(1), sessao(2), 0).expect("pedido");
    let id = trocas.aceitar(sessao(1), sessao(2), 10).expect("aceite");
    let a = personagem(1, 100);
    let _b = personagem(2, 0);
    let mut oferta_a = OfertaDeTroca::vazia();
    oferta_a.moeda = 50;
    trocas
        .ofertar(id, sessao(1), oferta_a.clone(), &a, 20)
        .expect("oferta");
    assert_eq!(
        trocas.confirmar(id, sessao(1), 30).expect("confirma A"),
        Confirmacao::Aguardando
    );
    assert_eq!(
        trocas.confirmar(id, sessao(2), 31).expect("confirma B"),
        Confirmacao::Pronta
    );
    let mut alterada = oferta_a;
    alterada.moeda = 40;
    trocas
        .ofertar(id, sessao(1), alterada, &a, 40)
        .expect("altera");
    assert_eq!(
        trocas
            .confirmar(id, sessao(2), 41)
            .expect("confirma B de novo"),
        Confirmacao::Aguardando
    );
    assert_eq!(trocas.cancelar(id, sessao(2)), Ok(sessao(1)));
    assert!(trocas.sessao(id).is_none());
}

#[test]
fn trade_reserva_moeda_ofertada_e_libera_no_cancelamento() {
    let mut trocas = Trocas::novo();
    trocas.pedir(sessao(1), sessao(2), 0).expect("pedido");
    let id = trocas.aceitar(sessao(1), sessao(2), 10).expect("aceite");
    let a = personagem(1, 100);
    let oferta = OfertaDeTroca {
        slots: Vec::new(),
        moeda: 60,
    };
    trocas
        .ofertar(id, sessao(1), oferta.clone(), &a, 20)
        .expect("oferta");
    assert_eq!(trocas.moeda_reservada(sessao(1)), 60);
    assert_eq!(trocas.moeda_reservada_em(sessao(1), 20), 60);
    assert_eq!(trocas.moeda_reservada(sessao(2)), 0);
    let menor = OfertaDeTroca {
        slots: Vec::new(),
        moeda: 25,
    };
    trocas
        .ofertar(id, sessao(1), menor, &a, 30)
        .expect("nova oferta");
    assert_eq!(trocas.moeda_reservada(sessao(1)), 25);
    assert_eq!(trocas.cancelar(id, sessao(1)), Ok(sessao(2)));
    assert_eq!(trocas.moeda_reservada(sessao(1)), 0);
    assert_eq!(trocas.moeda_reservada(sessao(2)), 0);
}

#[test]
fn trade_pedido_expira_e_so_uma_sessao_por_personagem() {
    let mut trocas = Trocas::novo();
    trocas.pedir(sessao(1), sessao(2), 0).expect("pedido");
    assert_eq!(
        trocas.aceitar(sessao(1), sessao(2), PRAZO_PEDIDO_MS),
        Err(ErroDeTroca::PedidoInvalido)
    );
    trocas.pedir(sessao(1), sessao(2), 100).expect("pedido");
    let id = trocas.aceitar(sessao(1), sessao(2), 101).expect("aceite");
    assert_eq!(
        trocas.pedir(sessao(1), sessao(3), 102),
        Err(ErroDeTroca::JaEmTroca)
    );
    assert_eq!(
        trocas.aceitar(sessao(1), sessao(2), 101 + JANELA_DE_TROCA_MS + 1),
        Err(ErroDeTroca::PedidoInvalido)
    );
    assert!(trocas.sessao(id).is_none());
}

#[test]
fn trade_valida_posse_item_preso_e_saldo() {
    let mut a = personagem(1, 100);
    let mut b = personagem(2, 100);
    a.carry[0] = item(1001, 1);
    a.carry[1] = ItemResumo {
        flags: FLAG_ITEM_PRESO,
        ..item(1002, 1)
    };
    b.carry[0] = item(2001, 1);
    let mut oferta = OfertaDeTroca {
        slots: vec![1],
        moeda: 0,
    };
    assert_eq!(
        montar_troca(&a, &b, &oferta, &OfertaDeTroca::vazia()).err(),
        Some(ErroDeTroca::OfertaInvalida)
    );
    oferta.slots = vec![0];
    oferta.moeda = 101;
    assert_eq!(
        montar_troca(&a, &b, &oferta, &OfertaDeTroca::vazia()).err(),
        Some(ErroDeTroca::OfertaInvalida)
    );
    oferta.slots = vec![1, 1];
    oferta.moeda = 0;
    assert_eq!(
        montar_troca(&a, &b, &oferta, &OfertaDeTroca::vazia()).err(),
        Some(ErroDeTroca::OfertaInvalida)
    );
    oferta.slots = vec![5];
    assert_eq!(
        montar_troca(&a, &b, &oferta, &OfertaDeTroca::vazia()).err(),
        Some(ErroDeTroca::OfertaInvalida)
    );
}

#[test]
fn trade_move_itens_e_ouro_dos_dois_lados() {
    let mut a = personagem(1, 100);
    let mut b = personagem(2, 50);
    a.carry[0] = item(1001, 1);
    b.carry[0] = item(2001, 1);
    let oferta_a = OfertaDeTroca {
        slots: vec![0],
        moeda: 25,
    };
    let oferta_b = OfertaDeTroca {
        slots: vec![0],
        moeda: 10,
    };
    let plano = montar_troca(&a, &b, &oferta_a, &oferta_b).expect("troca");
    assert_eq!(plano.a.moeda_depois, 85);
    assert_eq!(plano.b.moeda_depois, 65);
    assert_eq!(plano.a.itens.len(), 1);
    assert_eq!(plano.b.itens.len(), 1);
    assert_eq!(plano.a.itens[0].expected_item, Some(item(1001, 1)));
    assert_eq!(plano.a.itens[0].after_item, Some(item(2001, 1)));
    assert_eq!(plano.b.itens[0].expected_item, Some(item(2001, 1)));
    assert_eq!(plano.b.itens[0].after_item, Some(item(1001, 1)));
    assert_eq!(plano.a.personagem, CharacterId::novo(1));
    assert_eq!(plano.b.personagem, CharacterId::novo(2));
}

#[test]
fn trade_recusa_sem_espaco_no_destino() {
    let mut a = personagem(1, 0);
    let mut b = personagem(2, 0);
    for (slot, item_slot) in b.carry.iter_mut().enumerate() {
        *item_slot = item(2000 + slot as i16, 1);
    }
    a.carry[0] = item(1001, 1);
    let plano = montar_troca(
        &a,
        &b,
        &OfertaDeTroca {
            slots: vec![0],
            moeda: 0,
        },
        &OfertaDeTroca::vazia(),
    );
    assert_eq!(plano.err(), Some(ErroDeTroca::SemEspaco));
}
