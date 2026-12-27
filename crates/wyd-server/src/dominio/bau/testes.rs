use super::*;

fn item(index: i16) -> ItemResumo {
    ItemResumo {
        index,
        qty: 1,
        ..ItemResumo::VAZIO
    }
}

#[test]
fn deposito_e_saque_respeitam_saldo_e_limite_de_dois_bilhoes() {
    assert_eq!(
        decidir_moeda(DirecaoDaMoeda::Depositar, 0, 100, 100),
        DecisaoDeMoeda::Silenciosa
    );
    assert_eq!(
        decidir_moeda(DirecaoDaMoeda::Depositar, -1, 100, 0),
        DecisaoDeMoeda::Painel(Aviso::DepositoInvalido)
    );
    assert_eq!(
        decidir_moeda(DirecaoDaMoeda::Depositar, 101, 100, 0),
        DecisaoDeMoeda::Painel(Aviso::DepositoInvalido)
    );
    assert_eq!(
        decidir_moeda(DirecaoDaMoeda::Depositar, 10, 100, 2_000_000_000 - 9),
        DecisaoDeMoeda::Painel(Aviso::LimiteDeDoisBilhoes)
    );
    assert_eq!(
        decidir_moeda(DirecaoDaMoeda::Depositar, 50, 100, 20),
        DecisaoDeMoeda::Transferir {
            valor: 50,
            moeda_personagem_depois: 50,
            moeda_bau_depois: 70,
        }
    );
    assert_eq!(
        decidir_moeda(DirecaoDaMoeda::Sacar, 71, 100, 20),
        DecisaoDeMoeda::Painel(Aviso::SaqueInvalido)
    );
    assert_eq!(
        decidir_moeda(DirecaoDaMoeda::Sacar, 5, 2_000_000_000 - 4, 20),
        DecisaoDeMoeda::Painel(Aviso::LimiteDeDoisBilhoes)
    );
    assert_eq!(
        decidir_moeda(DirecaoDaMoeda::Sacar, 20, 100, 20),
        DecisaoDeMoeda::Transferir {
            valor: 20,
            moeda_personagem_depois: 120,
            moeda_bau_depois: 0,
        }
    );
}

#[test]
fn movimento_troca_slots_entre_mochila_e_bau() {
    let mut personagem = PersonagemResumo::default();
    let mut mochila = item(591);
    mochila.flags = 7;
    let mut guardado = item(1553);
    guardado.flags = 9;
    personagem.carry[2] = mochila;
    let itens_do_bau = [ItemBau {
        slot: 7,
        item: guardado,
    }];
    assert_eq!(
        decidir_movimento(2, 7, 1, 2, &personagem, &itens_do_bau),
        DecisaoDeMovimento::Mover {
            origem: local_de(1, 2).expect("mochila"),
            destino: local_de(2, 7).expect("baú"),
            origem_esperada: Some(mochila),
            origem_resultante: Some(guardado),
            destino_esperado: Some(guardado),
            destino_resultante: Some(mochila),
        }
    );
    assert_eq!(
        decidir_movimento(1, 2, 1, 2, &personagem, &itens_do_bau),
        DecisaoDeMovimento::Silenciosa,
        "mesmo slot"
    );
    assert_eq!(
        decidir_movimento(2, 8, 1, 3, &personagem, &itens_do_bau),
        DecisaoDeMovimento::Silenciosa,
        "dois slots vazios"
    );
}

#[test]
fn lugares_da_outros_e_cargo_movem_apenas_na_faixa_valida() {
    assert_eq!(local_de(0, 15).map(LocalDeMovimento::inv_type), Some(0));
    assert_eq!(local_de(0, 16), None);
    assert_eq!(local_de(1, 59).map(LocalDeMovimento::inv_type), Some(1));
    assert_eq!(local_de(1, 60), None);
    assert_eq!(local_de(2, 127).map(LocalDeMovimento::inv_type), Some(2));
    assert_eq!(local_de(2, 128), None);
    assert_eq!(local_de(3, 0), None);
    assert!(usa_cargo(2, 1) && usa_cargo(1, 2) && !usa_cargo(0, 1));
    assert!(acesso_remoto_ao_cargo(3, 0x2000));
    assert!(!acesso_remoto_ao_cargo(2, 0x2000));
    assert!(!acesso_remoto_ao_cargo(3, 0x1000));
    assert!(eh_guarda_do_cargo(2) && !eh_guarda_do_cargo(1));
}

#[test]
fn validacao_previa_decide_moeda_sem_bau_e_pede_leitura_quando_necessario() {
    assert_eq!(
        validar_moeda(DirecaoDaMoeda::Depositar, 0, 100),
        ValidacaoDeMoeda::Silenciosa
    );
    assert_eq!(
        validar_moeda(DirecaoDaMoeda::Depositar, 101, 100),
        ValidacaoDeMoeda::Painel(Aviso::DepositoInvalido)
    );
    assert_eq!(
        validar_moeda(DirecaoDaMoeda::Depositar, -1, 100),
        ValidacaoDeMoeda::Painel(Aviso::DepositoInvalido)
    );
    assert_eq!(
        validar_moeda(DirecaoDaMoeda::Depositar, 10, 100),
        ValidacaoDeMoeda::ConsultarBau
    );
    assert_eq!(
        validar_moeda(DirecaoDaMoeda::Sacar, -1, 100),
        ValidacaoDeMoeda::Painel(Aviso::SaqueInvalido)
    );
    assert_eq!(
        validar_moeda(DirecaoDaMoeda::Sacar, 5, 2_000_000_000 - 4),
        ValidacaoDeMoeda::Painel(Aviso::LimiteDeDoisBilhoes)
    );
    assert_eq!(
        validar_moeda(DirecaoDaMoeda::Sacar, 10, 100),
        ValidacaoDeMoeda::ConsultarBau
    );
}

#[test]
fn validacao_previa_do_movimento_rejeita_slots_iguais_ou_fora_da_faixa() {
    assert_eq!(validar_movimento(2, 128, 1, 2), None);
    assert_eq!(validar_movimento(1, 2, 1, 2), None);
    assert_eq!(
        validar_movimento(2, 7, 1, 2),
        Some((
            local_de(1, 2).expect("mochila"),
            local_de(2, 7).expect("baú")
        ))
    );
}
