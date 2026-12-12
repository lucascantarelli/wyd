//! Fila de save, flush de shutdown e validação de grant, sem banco.
//!
//! `shutdown` e a fila são camada de processo: não têm SQL e por isso rodam
//! aqui. A recusa de pedido incoerente acontece antes de qualquer `BEGIN`, então
//! um pool preguiçoso basta para provar `ErroConcessao::Invalid` sem PostgreSQL.

use std::time::Duration;

use wyd_db::adaptador::postgres::concessao as grants_sql;
use wyd_db::aplicacao::salvar_personagem::{
    shutdown, CharacterFields, CharacterSave, EnqueueError, SaveQueue, ScoresFields,
    ShortSkillFields, SpecialFields, StatusFields,
};
use wyd_db::dominio::concessao as grants;
use wyd_db::dominio::concessao::{
    ErroConcessao, PedidoConcessao, TipoConcessao, ViolacaoConcessao,
};

fn campos_do_personagem() -> CharacterFields {
    CharacterFields {
        level: 40,
        exp: 1_000,
        coin: 2_000,
        magic: 10,
        learned_skill_mask: 0,
        score_bonus: 0,
        special_bonus: 0,
        skill_bonus: 0,
        critical: 0,
        save_mana: 0,
    }
}

fn status() -> StatusFields {
    StatusFields {
        hp: 100,
        mp: 50,
        hp_max: 100,
        mp_max: 50,
        pvp_points: 0,
        regen_hp: 1,
        regen_mp: 1,
        resist_fire: 0,
        resist_ice: 0,
        resist_thunder: 0,
        resist_magic: 0,
    }
}

fn scores() -> ScoresFields {
    ScoresFields {
        base_ac: 1,
        base_damage: 2,
        base_attack_run: 3,
        base_direction: 4,
        base_chaos_rate: 5,
        base_str: 6,
        base_int: 7,
        base_dex: 8,
        base_con: 9,
        current_ac: 10,
        current_damage: 11,
        current_attack_run: 12,
        current_direction: 13,
        current_chaos_rate: 14,
        current_str: 15,
        current_int: 16,
        current_dex: 17,
        current_con: 18,
    }
}

fn lote(id: i64) -> CharacterSave {
    CharacterSave {
        character_id: id,
        account_id: 1,
        expected_version: 7,
        character: campos_do_personagem(),
        position: Some((100, 200)),
        status: status(),
        scores: scores(),
        special: SpecialFields {
            special_1: 0,
            special_2: 0,
            special_3: 0,
            special_4: 0,
        },
        short_skill: ShortSkillFields {
            slot_1: 0,
            slot_2: 0,
            slot_3: 0,
            slot_4: 0,
        },
    }
}

#[test]
fn fila_aceita_lote_e_recusa_depois_do_shutdown() {
    let fila = SaveQueue::new();
    assert!(fila.is_accepting());
    assert!(!fila.is_closed());
    fila.enqueue(lote(1)).expect("enfileira");
    fila.enqueue(lote(2)).expect("enfileira");

    let padrao = SaveQueue::default();
    assert!(padrao.is_accepting());

    let relatorio = futures_lite_block_on(shutdown(
        &fila,
        Duration::from_secs(5),
        |salvo| async move {
            Ok::<_, &'static str>(wyd_db::aplicacao::salvar_personagem::SaveReceipt {
                character_id: salvo.character_id,
                version: 8,
            })
        },
        0,
    ));
    assert_eq!(relatorio.flushed, 2);
    assert_eq!(relatorio.discarded, 0);
    assert!(!relatorio.timed_out);
    assert!(!fila.is_accepting());
    assert!(fila.is_closed());
    assert_eq!(
        fila.enqueue(lote(3)).expect_err("fechada"),
        EnqueueError::Closed
    );
    assert_eq!(
        EnqueueError::Closed.to_string(),
        "fila de save fechada para novo trabalho"
    );
    assert_eq!(
        relatorio.summary(),
        "shutdown: 2 lote(s) gravado(s), 0 descartado(s), 0 entrega(s) pendente(s)"
    );
}

fn futures_lite_block_on<F: std::future::Future>(futuro: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(futuro)
}

#[tokio::test]
async fn shutdown_descarta_lote_que_falha_e_lote_que_estoura_o_prazo() {
    let fila = SaveQueue::new();
    fila.enqueue(lote(1)).expect("enfileira");

    let com_erro = shutdown(
        &fila,
        Duration::from_secs(5),
        |_salvo| async move {
            Err::<wyd_db::aplicacao::salvar_personagem::SaveReceipt, &'static str>("falhou")
        },
        3,
    )
    .await;
    assert_eq!(com_erro.flushed, 0);
    assert_eq!(com_erro.discarded, 1);
    assert!(!com_erro.timed_out);
    assert_eq!(com_erro.deliveries_pending, 3);
    assert_eq!(
        com_erro.summary(),
        "shutdown: 0 lote(s) gravado(s), 1 descartado(s), 3 entrega(s) pendente(s)"
    );

    let lenta = SaveQueue::new();
    lenta.enqueue(lote(1)).expect("enfileira");
    let estourado = shutdown(
        &lenta,
        Duration::from_millis(1),
        |salvo| async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            Ok::<_, &'static str>(wyd_db::aplicacao::salvar_personagem::SaveReceipt {
                character_id: salvo.character_id,
                version: 8,
            })
        },
        0,
    )
    .await;
    assert_eq!(estourado.flushed, 0);
    assert_eq!(estourado.discarded, 1);
    assert!(estourado.timed_out);
}

#[tokio::test]
async fn shutdown_sem_prazo_descarta_sem_gravar_e_nao_aceita_mais() {
    let fila = SaveQueue::new();
    fila.enqueue(lote(1)).expect("enfileira");
    fila.enqueue(lote(2)).expect("enfileira");

    let sem_prazo = shutdown(
        &fila,
        Duration::ZERO,
        |salvo| async move {
            Ok::<_, &'static str>(wyd_db::aplicacao::salvar_personagem::SaveReceipt {
                character_id: salvo.character_id,
                version: 8,
            })
        },
        0,
    )
    .await;
    assert_eq!(sem_prazo.flushed, 0);
    assert_eq!(sem_prazo.discarded, 2);
    assert!(sem_prazo.timed_out);

    let vazia = shutdown(
        &SaveQueue::new(),
        Duration::from_secs(1),
        |salvo| async move {
            Ok::<_, &'static str>(wyd_db::aplicacao::salvar_personagem::SaveReceipt {
                character_id: salvo.character_id,
                version: 1,
            })
        },
        0,
    )
    .await;
    assert_eq!(vazia.flushed, 0);
    assert_eq!(vazia.discarded, 0);
    assert!(!vazia.timed_out);
}

#[tokio::test]
async fn grant_recusa_pedido_incoerente_antes_de_abrir_transacao() {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy("postgres://wyd_game:segredo@127.0.0.1:1/wyd")
        .expect("pool preguiçoso");

    let incoerentes = [
        PedidoConcessao {
            idempotency_key: "k1".to_owned(),
            kind: TipoConcessao::Item,
            account_id: None,
            character_id: Some(1),
            item_index: None,
            qty: Some(1),
            amount: None,
            level_delta: None,
        },
        PedidoConcessao {
            idempotency_key: "k2".to_owned(),
            kind: TipoConcessao::Item,
            account_id: None,
            character_id: Some(1),
            item_index: Some(0),
            qty: Some(0),
            amount: None,
            level_delta: None,
        },
        PedidoConcessao {
            idempotency_key: "k3".to_owned(),
            kind: TipoConcessao::Gold,
            account_id: Some(1),
            character_id: None,
            item_index: None,
            qty: None,
            amount: Some(0),
            level_delta: None,
        },
        PedidoConcessao {
            idempotency_key: "k4".to_owned(),
            kind: TipoConcessao::Gold,
            account_id: None,
            character_id: None,
            item_index: None,
            qty: None,
            amount: Some(5),
            level_delta: None,
        },
        PedidoConcessao {
            idempotency_key: "k5".to_owned(),
            kind: TipoConcessao::Level,
            account_id: None,
            character_id: Some(1),
            item_index: None,
            qty: None,
            amount: None,
            level_delta: Some(-1),
        },
    ];
    for pedido in &incoerentes {
        let erro = grants_sql::aplicar(&pool, pedido)
            .await
            .expect_err("incoerente");
        assert_eq!(
            erro,
            ErroConcessao::Invalid(ViolacaoConcessao::InvalidRequest),
            "{pedido:?}"
        );
        assert_eq!(
            erro.to_string(),
            "grant inválido: pedido de grant incoerente com o tipo"
        );
        assert!(!erro.to_string().contains("segredo"));
    }
}

#[test]
fn construtores_de_grant_preenchem_so_o_campo_do_tipo() {
    let item = PedidoConcessao::item("k", 7, 3, 2);
    assert_eq!(item.kind, TipoConcessao::Item);
    assert_eq!(item.character_id, Some(7));
    assert_eq!(item.item_index, Some(3));
    assert_eq!(item.qty, Some(2));
    assert_eq!(item.account_id, None);
    assert_eq!(item.amount, None);

    let ouro = PedidoConcessao::gold("k", 5, 100);
    assert_eq!(ouro.kind, TipoConcessao::Gold);
    assert_eq!(ouro.account_id, Some(5));
    assert_eq!(ouro.amount, Some(100));
    assert_eq!(ouro.character_id, None);

    let nivel = PedidoConcessao::level("k", 9, 4);
    assert_eq!(nivel.kind, TipoConcessao::Level);
    assert_eq!(nivel.character_id, Some(9));
    assert_eq!(nivel.level_delta, Some(4));
    assert_eq!(nivel.item_index, None);

    for (violacao, texto) in [
        (
            ViolacaoConcessao::CharacterMissing,
            "personagem do grant não existe",
        ),
        (
            ViolacaoConcessao::CharacterDeleted,
            "personagem do grant foi excluído",
        ),
        (
            ViolacaoConcessao::AccountBlocked,
            "conta do grant está bloqueada",
        ),
        (
            ViolacaoConcessao::AccountMissing,
            "conta do grant não existe",
        ),
        (
            ViolacaoConcessao::AccountClosed,
            "conta do grant está fechada",
        ),
        (ViolacaoConcessao::InventoryFull, "mochila sem slot livre"),
        (
            ViolacaoConcessao::BalanceOverflow,
            "ouro passaria do teto da carteira",
        ),
        (
            ViolacaoConcessao::LevelOverflow,
            "nível passaria do teto de 400",
        ),
        (
            ViolacaoConcessao::InvalidRequest,
            "pedido de grant incoerente com o tipo",
        ),
    ] {
        assert_eq!(violacao.to_string(), texto);
    }
    assert_eq!(
        ErroConcessao::Duplicate { delivery_id: 12 }.to_string(),
        "grant já aplicado (entrega 12)"
    );
    assert_eq!(
        ErroConcessao::Unavailable {
            detail: "conexão caiu".to_owned()
        }
        .to_string(),
        "banco indisponível: conexão caiu"
    );
}
