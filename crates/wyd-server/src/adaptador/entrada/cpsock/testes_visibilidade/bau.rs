//! Depósito e saque do baú da conta (`_MSG_Deposit`/`_MSG_Withdraw`) em loopback.

use wyd_core::modelo::personagem::{BauDeConta, PersonagemResumo};
use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::wire::opcode::Opcode;

use crate::dominio::npc::NpcPronto;

use super::bau_suporte::{
    abrir_bau, enviar, frame_parm, inicial, ler_cargo_coin, ler_close_cargo, ler_deposito,
    ler_saque, npc_guarda, selecionar_com_guarda, CLIENTE_ID, GUARDA,
};
use super::comercio_suporte::{ler_etc, ler_painel};
use super::repo::sem_quadro;

fn bau_guardado() -> Vec<NpcPronto> {
    vec![npc_guarda(GUARDA, 2, (2116, 2110))]
}

#[test]
fn deposito_e_saque_respondem_eco_cargo_e_etc_e_persistem() {
    let bau = BauDeConta {
        coin: 200_000,
        itens: Vec::new(),
    };
    let (mut a, comercio) = abrir_bau(bau_guardado(), bau, inicial(500_000));
    selecionar_com_guarda(&mut a);

    enviar(&mut a, &frame_parm(Opcode::Deposit, 100_000));
    assert_eq!(ler_deposito(&mut a), 100_000);
    assert_eq!(ler_cargo_coin(&mut a), 300_000);
    let etc_deposito = ler_etc(&mut a);
    assert_eq!(etc_deposito.coin, 400_000);
    let moedas = comercio.moedas_bau();
    assert_eq!(moedas.len(), 1);
    assert_eq!(
        (
            moedas[0].moeda_personagem_esperada,
            moedas[0].moeda_personagem_resultante,
            moedas[0].moeda_bau_esperada,
            moedas[0].moeda_bau_resultante
        ),
        (500_000, 400_000, 200_000, 300_000)
    );

    enviar(&mut a, &frame_parm(Opcode::Withdraw, 50_000));
    assert_eq!(ler_saque(&mut a), 50_000);
    assert_eq!(ler_cargo_coin(&mut a), 250_000);
    assert_eq!(ler_etc(&mut a).coin, 450_000);
    let moedas = comercio.moedas_bau();
    assert_eq!(moedas.len(), 2);
    assert_eq!(
        (
            moedas[1].moeda_personagem_esperada,
            moedas[1].moeda_personagem_resultante,
            moedas[1].moeda_bau_esperada,
            moedas[1].moeda_bau_resultante
        ),
        (400_000, 450_000, 300_000, 250_000)
    );
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 2),
        "depósito/saque leem só a moeda, sem carregar game.vault_item"
    );
    sem_quadro(&mut a, "depósito/saque não envia quadro extra");
}

#[test]
fn deposito_e_saque_exigem_guarda_na_vista_ou_skill_ht() {
    let (mut a, comercio) = abrir_bau(
        Vec::new(),
        BauDeConta {
            coin: 200_000,
            itens: Vec::new(),
        },
        inicial(500_000),
    );
    super::suporte::selecionar(&mut a);

    enviar(&mut a, &frame_parm(Opcode::Deposit, 1_000));
    ler_close_cargo(&mut a);
    enviar(&mut a, &frame_parm(Opcode::Withdraw, 1_000));
    ler_close_cargo(&mut a);
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 0),
        "recusa de acesso não consulta o baú"
    );
    assert!(
        comercio.moedas_bau().is_empty(),
        "recusa de acesso não persiste"
    );
    sem_quadro(&mut a, "recusas de acesso à moeda enviam só CloseCargo");

    let mut p = inicial(500_000);
    p.class = 3;
    p.learned_skill_mask = 0x2000;
    let (mut b, comercio_b) = abrir_bau(
        Vec::new(),
        BauDeConta {
            coin: 200_000,
            itens: Vec::new(),
        },
        p,
    );
    super::suporte::selecionar(&mut b);
    enviar(&mut b, &frame_parm(Opcode::Deposit, 10_000));
    assert_eq!(ler_deposito(&mut b), 10_000);
    assert_eq!(ler_cargo_coin(&mut b), 210_000);
    assert_eq!(ler_etc(&mut b).coin, 490_000);
    assert_eq!(comercio_b.moedas_bau().len(), 1);
}

#[test]
fn deposito_recusa_negativo_e_acima_do_saldo_com_painel() {
    let bau = BauDeConta {
        coin: 0,
        itens: Vec::new(),
    };
    let (mut a, comercio) = abrir_bau(bau_guardado(), bau, inicial(100));
    selecionar_com_guarda(&mut a);

    enviar(&mut a, &frame_parm(Opcode::Deposit, 101));
    assert_eq!(
        ler_painel(&mut a),
        b"Esta quantia n\xe3o pode ser armazenada."
    );
    enviar(&mut a, &frame_parm(Opcode::Deposit, -1));
    assert_eq!(
        ler_painel(&mut a),
        b"Esta quantia n\xe3o pode ser armazenada."
    );
    enviar(&mut a, &frame_parm(Opcode::Deposit, 0));
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 0),
        "depósito inválido ou zero não consulta o baú"
    );
    enviar(&mut a, &frame_parm(Opcode::Withdraw, 1));
    assert_eq!(
        ler_painel(&mut a),
        b"Esta quantia n\xe3o pode ser retirada."
    );
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 1),
        "saque válido até aqui lê só a moeda do baú"
    );
    assert!(comercio.moedas_bau().is_empty(), "recusas não persistem");
    sem_quadro(&mut a, "quantia zero e recusas não deixam quadro extra");
}

#[test]
fn deposito_e_saque_barram_limite_de_dois_bilhoes_nos_dois_lados() {
    let bau = BauDeConta {
        coin: 2_000_000_000 - 10,
        itens: Vec::new(),
    };
    let (mut a, comercio) = abrir_bau(bau_guardado(), bau, inicial(1_000));
    selecionar_com_guarda(&mut a);

    enviar(&mut a, &frame_parm(Opcode::Deposit, 11));
    assert_eq!(
        ler_painel(&mut a),
        b"N\xe3o \xe9 poss\xedvel armazenar mais que 2 bilh\xf5es de Gold."
    );
    assert!(comercio.moedas_bau().is_empty());
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 1),
        "depósito válido consulta só a moeda para o limite"
    );
    sem_quadro(&mut a, "excesso no depósito não persiste");

    let bau = BauDeConta {
        coin: 1_000,
        itens: Vec::new(),
    };
    let (mut b, comercio) = abrir_bau(bau_guardado(), bau, inicial(2_000_000_000 - 10));
    selecionar_com_guarda(&mut b);
    enviar(&mut b, &frame_parm(Opcode::Withdraw, 11));
    assert_eq!(
        ler_painel(&mut b),
        b"N\xe3o \xe9 poss\xedvel armazenar mais que 2 bilh\xf5es de Gold."
    );
    assert!(comercio.moedas_bau().is_empty());
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 0),
        "limite do personagem no saque é decidido antes do baú"
    );
    sem_quadro(&mut b, "excesso no saque não persiste");
}

#[test]
fn falha_de_persistencia_da_moeda_silencia_e_preserva_estado() {
    let bau = BauDeConta {
        coin: 200_000,
        itens: Vec::new(),
    };
    let (mut a, comercio) = abrir_bau(bau_guardado(), bau, inicial(500_000));
    selecionar_com_guarda(&mut a);

    comercio.falhar_moeda_uma_vez(StoreError::Unavailable { retryable: false });
    enviar(&mut a, &frame_parm(Opcode::Deposit, 10_000));
    enviar(&mut a, &frame_parm(Opcode::Deposit, 10_000));
    assert_eq!(ler_deposito(&mut a), 10_000);
    assert_eq!(ler_cargo_coin(&mut a), 210_000);
    assert_eq!(ler_etc(&mut a).coin, 490_000);
    assert_eq!(comercio.moedas_bau().len(), 1);
    assert_eq!(
        comercio.leituras_do_bau(),
        (0, 2),
        "tentativas válidas leem só a moeda"
    );
    assert_eq!(CLIENTE_ID, 11);
    sem_quadro(&mut a, "falha de persistência não responde");
}

#[test]
fn deposito_recarrega_moeda_do_personagem_depois_de_conflito() {
    let bau = BauDeConta {
        coin: 200_000,
        itens: Vec::new(),
    };
    let (mut a, comercio) = abrir_bau(bau_guardado(), bau, inicial(500_000));
    selecionar_com_guarda(&mut a);
    let mut fresco: PersonagemResumo = inicial(500_000);
    fresco.coin = 300_000;
    comercio.definir_personagem_recarregado(fresco);
    comercio.falhar_moeda_uma_vez(StoreError::VersionConflict);

    enviar(&mut a, &frame_parm(Opcode::Deposit, 100_000));
    enviar(&mut a, &frame_parm(Opcode::Deposit, 100_000));
    assert_eq!(ler_deposito(&mut a), 100_000);
    assert_eq!(ler_cargo_coin(&mut a), 300_000);
    assert_eq!(ler_etc(&mut a).coin, 200_000);
    let moedas = comercio.moedas_bau();
    assert_eq!(moedas.len(), 1);
    assert_eq!(
        moedas[0].moeda_personagem_esperada, 300_000,
        "a cena foi relida antes da segunda tentativa"
    );
    sem_quadro(&mut a, "conflito ressincronizado não deixa quadro extra");
}
