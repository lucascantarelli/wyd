//! Casos de repositório e save do alvo `sistema_pg`, contra PostgreSQL 17 real.
//!
//! Prova as operações de `repo/` e `transfer/save/`: leitura escopada à conta, CAS de versão,
//! lote tudo-ou-nada, grant idempotente, dreno da fila com falha sem efeito, e o flush de shutdown.
//! O resto de `sistema_pg` fala `psql` (o schema); estes casos falam `sqlx` (a porta). Também mede
//! `CAP-39` executando o binário `wyd-db-boot` como processo novo.
//!
//! Exige `WYD_DB_TEST_DSN` (ou `WYD_DB_TEST_URL`) apontando para a base já migrada. Os testes são
//! serializados no próprio binário (`SERIAL`), porque o dreno lê a fila inteira e um cenário paralelo
//! mudaria a contagem.

use crate::pg::pool_sqlx as comum_pool;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sqlx::PgPool;
use wyd_db::adaptador::postgres::concessao as grants_sql;
use wyd_db::aplicacao::salvar_personagem::{
    self as save, CharacterFields, CharacterSave, SaveError, SaveQueue, ScoresFields,
    ShortSkillFields, SpecialFields, StatusFields,
};
use wyd_db::dominio::concessao as grants;
use wyd_db::dominio::concessao::ErroConcessao;
use wyd_db::dominio::concessao::ViolacaoConcessao;
use wyd_db::pool::Pool;
use wyd_db::porta::entrega as delivery;
use wyd_db::porta::personagem as characters;
use wyd_db::porta::sessao as sessions;

const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdGQ$Zml4dHVyZQ";
static SEQ: AtomicU64 = AtomicU64::new(0);
static SERIAL: Mutex<()> = Mutex::new(());

fn executar<F: std::future::Future>(future: F) -> F::Output {
    let _guard = SERIAL.lock().unwrap_or_else(|erro| erro.into_inner());
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime de teste")
        .block_on(future)
}

fn seq() -> u64 {
    SEQ.fetch_add(1, Ordering::SeqCst)
}

/// Marca única por execução e por cenário: o banco de teste sobrevive entre execuções.
fn tag() -> String {
    let n = seq();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos()) as u64;
    let valor = (nanos ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) & 0xffff_ffff_ffff;
    format!("{valor:012x}")
}

fn uuid_key() -> String {
    format!("00000000-0000-4000-8000-{}", tag())
}

struct Cenario {
    account_id: i64,
    character_id: i64,
}

async fn novo_personagem(pool: &PgPool) -> Cenario {
    let marca = tag();
    let person_id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("{marca}@test.local"))
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("criar pessoa");
    let login = format!("r{marca}");
    let account_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, $2, $3) RETURNING id",
    )
    .bind(person_id)
    .bind(login)
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("criar conta");
    sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)")
        .bind(account_id)
        .execute(pool)
        .await
        .expect("criar carteira");
    sqlx::query(
        "INSERT INTO content.content_version (id, version) VALUES (1, 1) ON CONFLICT DO NOTHING",
    )
    .execute(pool)
    .await
    .expect("versão de conteúdo");
    let nome = format!("r{marca}");
    let character_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.character (account_id, slot, name, content_version)
         VALUES ($1, 0, $2, 1) RETURNING id",
    )
    .bind(account_id)
    .bind(nome)
    .fetch_one(pool)
    .await
    .expect("criar personagem");
    for sql in [
        "INSERT INTO game.character_status (character_id) VALUES ($1)",
        "INSERT INTO game.character_scores (character_id) VALUES ($1)",
        "INSERT INTO game.character_special (character_id) VALUES ($1)",
        "INSERT INTO game.character_short_skill (character_id) VALUES ($1)",
    ] {
        sqlx::query(sql)
            .bind(character_id)
            .execute(pool)
            .await
            .expect("criar linha 1:1");
    }
    Cenario {
        account_id,
        character_id,
    }
}

fn salvar(character_id: i64, account_id: i64, version: i64) -> CharacterSave {
    CharacterSave {
        character_id,
        account_id,
        expected_version: version,
        character: CharacterFields {
            level: 1,
            exp: 0,
            coin: 0,
            magic: 0,
            learned_skill_mask: 0,
            score_bonus: 0,
            special_bonus: 0,
            skill_bonus: 0,
            critical: 0,
            save_mana: 0,
        },
        position: None,
        status: StatusFields {
            hp: 10,
            mp: 0,
            hp_max: 10,
            mp_max: 0,
            pvp_points: 0,
            regen_hp: 0,
            regen_mp: 0,
            resist_fire: 0,
            resist_ice: 0,
            resist_thunder: 0,
            resist_magic: 0,
        },
        scores: ScoresFields {
            base_ac: 0,
            base_damage: 0,
            base_attack_run: 0,
            base_direction: 0,
            base_chaos_rate: 0,
            base_str: 0,
            base_int: 0,
            base_dex: 0,
            base_con: 0,
            current_ac: 0,
            current_damage: 0,
            current_attack_run: 0,
            current_direction: 0,
            current_chaos_rate: 0,
            current_str: 0,
            current_int: 0,
            current_dex: 0,
            current_con: 0,
        },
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
fn character_load_escopa_a_conta() {
    executar(async {
        let pool = comum_pool().await;
        let c = novo_personagem(&pool).await;
        let achado = characters::carregar(&pool, c.character_id, c.account_id)
            .await
            .expect("leitura")
            .expect("personagem existe");
        assert_eq!(achado.character_id, c.character_id);
        assert_eq!(achado.version, 0);

        let outro = novo_personagem(&pool).await;
        assert!(
            characters::carregar(&pool, c.character_id, outro.account_id)
                .await
                .expect("leitura")
                .is_none(),
            "personagem de outra conta é ausência"
        );

        sqlx::query("UPDATE game.character SET deleted_at = now() WHERE id = $1")
            .bind(c.character_id)
            .execute(&pool)
            .await
            .expect("excluir");
        assert!(
            characters::carregar(&pool, c.character_id, c.account_id)
                .await
                .expect("leitura")
                .is_none(),
            "excluído é ausência"
        );
    });
}

#[test]
fn session_load_devolve_ausencia_sem_erro() {
    executar(async {
        let pool = comum_pool().await;
        assert!(sessions::carregar(&pool, i64::MAX)
            .await
            .expect("leitura")
            .is_none());

        let c = novo_personagem(&pool).await;
        sqlx::query(
            "INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role)
             VALUES (1, 1, '127.0.0.1', 10, false, 'normal') ON CONFLICT DO NOTHING",
        )
        .execute(&pool)
        .await
        .expect("canal");
        let session_id: i64 = sqlx::query_scalar(
            "INSERT INTO game.session (account_id, group_id, channel, client_version)
             VALUES ($1, 1, 1, 7662) RETURNING id",
        )
        .bind(c.account_id)
        .fetch_one(&pool)
        .await
        .expect("sessão");
        let sessao = sessions::carregar(&pool, session_id)
            .await
            .expect("leitura")
            .expect("sessão existe");
        assert_eq!(sessao.account_id, c.account_id);
        assert_eq!(sessao.character_id, None);
        assert_eq!(sessao.client_version, 7662);
    });
}

#[test]
fn save_grava_tudo_ou_nada() {
    executar(async {
        let pool = comum_pool().await;
        let c = novo_personagem(&pool).await;
        let mut lote = salvar(c.character_id, c.account_id, 0);
        lote.character.level = 42;
        lote.position = Some((100, 200));
        lote.status.hp = 50;
        lote.status.hp_max = 100;
        lote.scores.base_str = 9;
        lote.special.special_1 = 7;
        lote.short_skill.slot_1 = 3;

        let recibo = save::save_batch(&Pool::de(pool.clone()), &lote)
            .await
            .expect("primeiro save");
        assert_eq!(recibo.version, 1);

        let (nivel, x, y, versao): (i32, Option<i16>, Option<i16>, i64) =
            sqlx::query_as("SELECT level, pos_x, pos_y, version FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("linha");
        assert_eq!((nivel, x, y, versao), (42, Some(100), Some(200), 1));
        let hp: (i32, i32) =
            sqlx::query_as("SELECT hp, hp_max FROM game.character_status WHERE character_id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("status");
        assert_eq!(hp, (50, 100));
        let forca: i16 = sqlx::query_scalar(
            "SELECT base_str FROM game.character_scores WHERE character_id = $1",
        )
        .bind(c.character_id)
        .fetch_one(&pool)
        .await
        .expect("scores");
        assert_eq!(forca, 9);

        let mut invalido = salvar(c.character_id, c.account_id, 1);
        invalido.character.level = 99;
        invalido.position = None;
        invalido.status.hp = 500;
        invalido.status.hp_max = 100;
        invalido.special.special_1 = 99;
        let erro = save::save_batch(&Pool::de(pool.clone()), &invalido)
            .await
            .expect_err("hp acima do máximo recusa o lote");
        match erro {
            SaveError::Invariant { detail, .. } => {
                assert!(detail.contains("ck_character_status_hp"), "{detail}");
            }
            outro => panic!("esperava Invariant, veio {outro:?}"),
        }

        let (nivel, x, y, versao): (i32, Option<i16>, Option<i16>, i64) =
            sqlx::query_as("SELECT level, pos_x, pos_y, version FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("linha");
        assert_eq!(
            (nivel, x, y, versao),
            (42, Some(100), Some(200), 1),
            "o CAS não pode ficar gravado quando o lote falha"
        );
        let especial: i32 = sqlx::query_scalar(
            "SELECT special_1 FROM game.character_special WHERE character_id = $1",
        )
        .bind(c.character_id)
        .fetch_one(&pool)
        .await
        .expect("special");
        assert_eq!(especial, 7, "nenhum campo do lote pode sobressair");
    });
}

#[test]
fn save_duas_versoes_concorrentes_nao_se_sobrescrevem() {
    executar(async {
        let pool = comum_pool().await;
        let c = novo_personagem(&pool).await;
        let mut primeiro = salvar(c.character_id, c.account_id, 0);
        primeiro.character.level = 10;
        save::save_batch(&Pool::de(pool.clone()), &primeiro)
            .await
            .expect("primeiro");

        let mut segundo = salvar(c.character_id, c.account_id, 0);
        segundo.character.level = 20;
        let erro = save::save_batch(&Pool::de(pool.clone()), &segundo)
            .await
            .expect_err("versão velha conflita");
        match erro {
            SaveError::VersaoConflict {
                expected, actual, ..
            } => assert_eq!((expected, actual), (0, 1)),
            outro => panic!("esperava VersaoConflict, veio {outro:?}"),
        }
        let nivel: i32 = sqlx::query_scalar("SELECT level FROM game.character WHERE id = $1")
            .bind(c.character_id)
            .fetch_one(&pool)
            .await
            .expect("linha");
        assert_eq!(nivel, 10);
    });
}

#[test]
fn grant_aplica_uma_vez_por_chave() {
    executar(async {
        let pool = comum_pool().await;
        let c = novo_personagem(&pool).await;
        let chave = uuid_key();
        let pedido = grants::PedidoConcessao::item(chave.clone(), c.character_id, 4242, 2);
        let recibo = grants_sql::aplicar(&pool, &pedido)
            .await
            .expect("primeiro grant");
        assert!(!recibo.replayed);

        let erro = grants_sql::aplicar(&pool, &pedido)
            .await
            .expect_err("repetição");
        match erro {
            ErroConcessao::Duplicate { delivery_id } => assert_eq!(delivery_id, recibo.delivery_id),
            outro => panic!("esperava Duplicate, veio {outro:?}"),
        }
        let linhas: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character_item WHERE character_id = $1 AND item_index = 4242",
        )
        .bind(c.character_id)
        .fetch_one(&pool)
        .await
        .expect("itens");
        assert_eq!(linhas, 1);
        let qtd: i32 = sqlx::query_scalar(
            "SELECT qty FROM game.character_item WHERE character_id = $1 AND item_index = 4242",
        )
        .bind(c.character_id)
        .fetch_one(&pool)
        .await
        .expect("qtd");
        assert_eq!(qtd, 2);
    });
}

#[test]
fn grant_de_item_nao_sobrescreve_slot_ocupado_e_usa_o_proximo_livre() {
    executar(async {
        let pool = comum_pool().await;
        let c = novo_personagem(&pool).await;
        let mut tx = pool
            .begin()
            .await
            .expect("abrir transação do item existente");
        sqlx::query(
            "INSERT INTO game.character_item
                 (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
             VALUES ($1, 0, 5150, 1, 4, true, 1, 10, 7)",
        )
        .bind(c.character_id)
        .execute(&mut *tx)
        .await
        .expect("reservar slot 0 com metadados");

        let pedido = grants::PedidoConcessao::item(uuid_key(), c.character_id, 6161, 2);
        let tarefa = tokio::spawn({
            let pool = pool.clone();
            async move { grants_sql::aplicar(&pool, &pedido).await }
        });

        let mut bloqueado = false;
        for _ in 0..5_000 {
            let esperando: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_locks
                  WHERE NOT granted AND pid <> pg_backend_pid()",
            )
            .fetch_one(&mut *tx)
            .await
            .expect("consultar espera do insert");
            if esperando > 0 {
                bloqueado = true;
                break;
            }
            tokio::task::yield_now().await;
        }
        assert!(
            bloqueado,
            "o grant deveria esperar o slot ocupado em concorrência"
        );
        tx.commit().await.expect("liberar o slot 0 existente");

        let recibo = tarefa
            .await
            .expect("juntar tarefa do grant")
            .expect("grant deve usar o próximo slot livre");
        assert!(!recibo.replayed);

        type LinhaDeItem = (i16, i32, i32, i16, bool, i16, i16, i32);
        let linhas: Vec<LinhaDeItem> = sqlx::query_as(
            "SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags
               FROM game.character_item
              WHERE character_id = $1
              ORDER BY slot",
        )
        .bind(c.character_id)
        .fetch_all(&pool)
        .await
        .expect("ler os dois itens");
        assert_eq!(
            linhas,
            vec![
                (0, 5150, 1, 4, true, 1, 10, 7),
                (1, 6161, 2, 0, false, 0, 0, 0),
            ],
            "o slot existente preserva todos os metadados e o novo ocupa o próximo livre"
        );
    });
}

#[test]
fn grant_invalido_nao_grava_nada() {
    executar(async {
        let pool = comum_pool().await;
        let c = novo_personagem(&pool).await;
        sqlx::query("UPDATE game.character SET deleted_at = now() WHERE id = $1")
            .bind(c.character_id)
            .execute(&pool)
            .await
            .expect("excluir");
        let chave = uuid_key();
        let pedido = grants::PedidoConcessao::item(chave.clone(), c.character_id, 7, 1);
        let erro = grants_sql::aplicar(&pool, &pedido)
            .await
            .expect_err("excluído");
        assert_eq!(
            erro,
            ErroConcessao::Invalid(ViolacaoConcessao::CharacterDeleted)
        );

        let na_fila: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM ops.delivery_queue WHERE idempotency_key = $1::uuid",
        )
        .bind(&chave)
        .fetch_one(&pool)
        .await
        .expect("fila");
        assert_eq!(na_fila, 0, "o rollback desfaz a linha pending");
        let itens: i64 =
            sqlx::query_scalar("SELECT count(*) FROM game.character_item WHERE character_id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("itens");
        assert_eq!(itens, 0);
    });
}

#[test]
fn grant_cobre_cada_regra_de_recusa() {
    executar(async {
        let pool = comum_pool().await;
        // `CharacterMissing`/`AccountMissing` não são alcançáveis por `apply`: a FK de
        // `ops.delivery_queue` recusa a linha `pending` antes de qualquer efeito, e o
        // `RESTRICT` impede que o destino suma depois de enfileirado. O ramo fica para o
        // dreno, que só o vê com dado que o schema não deixa gravar.

        recusa_mochila_cheia(&pool).await;
        recusa_conta_bloqueada(&pool).await;
        recusa_conta_fechada(&pool).await;
        recusa_teto_da_carteira(&pool).await;
        credita_ouro_feliz(&pool).await;
        sobe_nivel_ate_o_teto(&pool).await;
    });
}

/// Mochila cheia: os 80 slots ocupados recusam o item.
async fn recusa_mochila_cheia(pool: &sqlx::PgPool) {
    // Mochila cheia: os 80 slots ocupados recusam o item.
    let cheio = novo_personagem(pool).await;
    sqlx::query(
        "INSERT INTO game.character_item (character_id, slot, item_index, qty)
             SELECT $1, s, 1, 1 FROM generate_series(0, 79) AS s",
    )
    .bind(cheio.character_id)
    .execute(pool)
    .await
    .expect("ocupar a mochila");
    let pedido = grants::PedidoConcessao::item(uuid_key(), cheio.character_id, 2, 1);
    assert_eq!(
        grants_sql::aplicar(pool, &pedido)
            .await
            .expect_err("mochila cheia"),
        ErroConcessao::Invalid(ViolacaoConcessao::InventoryFull)
    );
}

/// Conta bloqueada recusa item, ouro e nível.
async fn recusa_conta_bloqueada(pool: &sqlx::PgPool) {
    // Conta bloqueada recusa item, ouro e nível.
    let bloqueado = novo_personagem(pool).await;
    sqlx::query(
        "INSERT INTO game.account_moderation (account_id, blocked, reason, blocked_by, blocked_at)
             SELECT id, true, 'teste', person_id, now() FROM game.account WHERE id = $1",
    )
    .bind(bloqueado.account_id)
    .execute(pool)
    .await
    .expect("bloquear conta");
    for pedido in [
        grants::PedidoConcessao::item(uuid_key(), bloqueado.character_id, 3, 1),
        grants::PedidoConcessao::level(uuid_key(), bloqueado.character_id, 1),
        grants::PedidoConcessao::gold(uuid_key(), bloqueado.account_id, 5),
    ] {
        assert_eq!(
            grants_sql::aplicar(pool, &pedido)
                .await
                .expect_err("bloqueado"),
            ErroConcessao::Invalid(ViolacaoConcessao::AccountBlocked),
            "{pedido:?}"
        );
    }
}

/// Conta fechada recusa ouro; o fechamento exige a data coerente.
async fn recusa_conta_fechada(pool: &sqlx::PgPool) {
    // Conta fechada recusa ouro; o fechamento exige a data coerente.
    let fechado = novo_personagem(pool).await;
    sqlx::query("UPDATE game.account SET status = 'closed', closed_at = now() WHERE id = $1")
        .bind(fechado.account_id)
        .execute(pool)
        .await
        .expect("fechar conta");
    let pedido = grants::PedidoConcessao::gold(uuid_key(), fechado.account_id, 5);
    assert_eq!(
        grants_sql::aplicar(pool, &pedido)
            .await
            .expect_err("fechada"),
        ErroConcessao::Invalid(ViolacaoConcessao::AccountClosed)
    );
}

/// Teto da carteira: 32 bits não estouram em silêncio.
async fn recusa_teto_da_carteira(pool: &sqlx::PgPool) {
    // Teto da carteira: 32 bits não estouram em silêncio.
    let rico = novo_personagem(pool).await;
    sqlx::query("UPDATE game.account_wallet SET coin = 2147483647 WHERE account_id = $1")
        .bind(rico.account_id)
        .execute(pool)
        .await
        .expect("encher a carteira");
    let pedido = grants::PedidoConcessao::gold(uuid_key(), rico.account_id, 1);
    assert_eq!(
        grants_sql::aplicar(pool, &pedido).await.expect_err("teto"),
        ErroConcessao::Invalid(ViolacaoConcessao::BalanceOverflow)
    );
}

/// Caminho feliz do ouro: saldo e histórico na mesma transação.
async fn credita_ouro_feliz(pool: &sqlx::PgPool) {
    // Caminho feliz do ouro: saldo e histórico na mesma transação.
    let pago = novo_personagem(pool).await;
    let recibo = grants_sql::aplicar(
        pool,
        &grants::PedidoConcessao::gold(uuid_key(), pago.account_id, 50),
    )
    .await
    .expect("creditar ouro");
    assert!(!recibo.replayed);
    let saldo: i64 =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(pago.account_id)
            .fetch_one(pool)
            .await
            .expect("saldo");
    assert_eq!(saldo, 50);
    let motivo: String = sqlx::query_scalar(
        "SELECT reason FROM game.account_ledger WHERE account_id = $1 ORDER BY id DESC LIMIT 1",
    )
    .bind(pago.account_id)
    .fetch_one(pool)
    .await
    .expect("histórico");
    assert_eq!(motivo, "grant");
}

/// Caminho feliz do nível e o teto de 400 do schema.
async fn sobe_nivel_ate_o_teto(pool: &sqlx::PgPool) {
    // Caminho feliz do nível e o teto de 400 do schema.
    let sobe = novo_personagem(pool).await;
    sqlx::query("UPDATE game.character SET level = 10 WHERE id = $1")
        .bind(sobe.character_id)
        .execute(pool)
        .await
        .expect("nivelar");
    grants_sql::aplicar(
        pool,
        &grants::PedidoConcessao::level(uuid_key(), sobe.character_id, 5),
    )
    .await
    .expect("somar nível");
    let nivel: i32 = sqlx::query_scalar("SELECT level FROM game.character WHERE id = $1")
        .bind(sobe.character_id)
        .fetch_one(pool)
        .await
        .expect("nível");
    assert_eq!(nivel, 15);
    sqlx::query("UPDATE game.character SET level = 399 WHERE id = $1")
        .bind(sobe.character_id)
        .execute(pool)
        .await
        .expect("nível 399");
    let pedido = grants::PedidoConcessao::level(uuid_key(), sobe.character_id, 5);
    assert_eq!(
        grants_sql::aplicar(pool, &pedido)
            .await
            .expect_err("teto de nível"),
        ErroConcessao::Invalid(ViolacaoConcessao::LevelOverflow)
    );
}
#[test]
fn fila_vazia_nao_falha() {
    executar(async {
        let pool = comum_pool().await;
        // Drena o que testes anteriores possam ter deixado; o alvo é serial.
        for _ in 0..20 {
            let restante = delivery::drenar(&pool, 100).await.expect("drenar");
            if restante.applied == 0 && restante.failed == 0 {
                break;
            }
        }
        let vazio = delivery::drenar(&pool, 10).await.expect("drenar vazio");
        assert_eq!(vazio.applied, 0);
        assert_eq!(vazio.failed, 0);
    });
}

#[test]
fn drain_processa_pendente_e_reentrega_nao_duplica() {
    executar(async {
        let pool = comum_pool().await;
        let c = novo_personagem(&pool).await;
        let chave_item = uuid_key();
        let chave_ouro = uuid_key();
        sqlx::query(
            "INSERT INTO ops.delivery_queue
                 (idempotency_key, kind, character_id, item_index, qty)
             VALUES ($1::uuid, 'item', $2, 5151, 1)",
        )
        .bind(&chave_item)
        .bind(c.character_id)
        .execute(&pool)
        .await
        .expect("enfileirar item");
        sqlx::query(
            "INSERT INTO ops.delivery_queue (idempotency_key, kind, account_id, gold_amount)
             VALUES ($1::uuid, 'gold', $2, 500)",
        )
        .bind(&chave_ouro)
        .bind(c.account_id)
        .execute(&pool)
        .await
        .expect("enfileirar ouro");

        let primeiro = delivery::drenar(&pool, 50).await.expect("drenar");
        assert!(primeiro.applied >= 2, "{primeiro:?}");
        let segundo = delivery::drenar(&pool, 50).await.expect("reentrega");
        assert_eq!(segundo.applied, 0);

        let itens: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character_item WHERE character_id = $1 AND item_index = 5151",
        )
        .bind(c.character_id)
        .fetch_one(&pool)
        .await
        .expect("itens");
        assert_eq!(itens, 1);
        let saldo: i64 =
            sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
                .bind(c.account_id)
                .fetch_one(&pool)
                .await
                .expect("saldo");
        assert_eq!(saldo, 500, "reentrega não credita de novo");
        let ledger: i64 =
            sqlx::query_scalar("SELECT count(*) FROM game.account_ledger WHERE account_id = $1")
                .bind(c.account_id)
                .fetch_one(&pool)
                .await
                .expect("ledger");
        assert_eq!(ledger, 1);
        let estados: (String, String) = sqlx::query_as(
            "SELECT (SELECT status FROM ops.delivery_queue WHERE idempotency_key = $1::uuid),
                    (SELECT status FROM ops.delivery_queue WHERE idempotency_key = $2::uuid)",
        )
        .bind(&chave_item)
        .bind(&chave_ouro)
        .fetch_one(&pool)
        .await
        .expect("estados");
        assert_eq!(estados, ("applied".to_owned(), "applied".to_owned()));
    });
}

#[test]
fn drain_falha_nao_marca_aplicado() {
    executar(async {
        let pool = comum_pool().await;
        let c = novo_personagem(&pool).await;
        sqlx::query(
            "INSERT INTO game.character_item (character_id, slot, item_index, qty)
             SELECT $1, s, 1, 1 FROM generate_series(0, 79) AS s",
        )
        .bind(c.character_id)
        .execute(&pool)
        .await
        .expect("encher mochila");
        let chave = uuid_key();
        sqlx::query(
            "INSERT INTO ops.delivery_queue
                 (idempotency_key, kind, character_id, item_index, qty)
             VALUES ($1::uuid, 'item', $2, 6161, 1)",
        )
        .bind(&chave)
        .bind(c.character_id)
        .execute(&pool)
        .await
        .expect("enfileirar");

        let relatorio = delivery::drenar(&pool, 50).await.expect("drenar");
        assert!(relatorio.failed >= 1, "{relatorio:?}");
        let (status, motivo): (String, Option<String>) = sqlx::query_as(
            "SELECT status, failure_reason FROM ops.delivery_queue
              WHERE idempotency_key = $1::uuid",
        )
        .bind(&chave)
        .fetch_one(&pool)
        .await
        .expect("linha");
        assert_eq!(status, "failed");
        assert!(motivo.is_some_and(|m| m.contains("mochila")));
        let itens: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character_item WHERE character_id = $1 AND item_index = 6161",
        )
        .bind(c.character_id)
        .fetch_one(&pool)
        .await
        .expect("itens");
        assert_eq!(itens, 0, "falha de regra não grava efeito parcial");
    });
}

#[test]
fn shutdown_grava_lote_em_voo() {
    executar(async {
        let pool = comum_pool().await;
        let a = novo_personagem(&pool).await;
        let b = novo_personagem(&pool).await;
        let fila = SaveQueue::new();
        fila.enqueue(salvar(a.character_id, a.account_id, 0))
            .expect("enfileirar a");
        fila.enqueue(salvar(b.character_id, b.account_id, 0))
            .expect("enfileirar b");

        let escritor = {
            let pool = pool.clone();
            move |lote: CharacterSave| {
                let pool = pool.clone();
                async move { save::save_batch(&Pool::de(pool.clone()), &lote).await }
            }
        };
        let relatorio = save::shutdown(&fila, Duration::from_secs(5), escritor, 0).await;
        assert_eq!(relatorio.flushed, 2);
        assert_eq!(relatorio.discarded, 0);
        assert!(!relatorio.timed_out);
        assert!(fila.is_closed());
        assert!(!fila.is_accepting());
        assert!(fila
            .enqueue(salvar(a.character_id, a.account_id, 1))
            .is_err());

        for id in [a.character_id, b.character_id] {
            let versao: i64 =
                sqlx::query_scalar("SELECT version FROM game.character WHERE id = $1")
                    .bind(id)
                    .fetch_one(&pool)
                    .await
                    .expect("versão");
            assert_eq!(versao, 1);
        }
    });
}

#[test]
fn shutdown_descarta_explicito_e_respeita_timeout() {
    executar(async {
        let fila = SaveQueue::new();
        fila.enqueue(salvar(1, 1, 0)).expect("enfileirar 1");
        fila.enqueue(salvar(2, 2, 0)).expect("enfileirar 2");
        let escritor = |lote: CharacterSave| async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            Ok::<save::SaveReceipt, SaveError>(save::SaveReceipt {
                character_id: lote.character_id,
                version: 1,
            })
        };
        let relatorio = save::shutdown(&fila, Duration::from_millis(20), escritor, 7).await;
        assert!(relatorio.timed_out);
        assert_eq!(relatorio.flushed, 0);
        assert_eq!(relatorio.discarded, 2);
        assert_eq!(relatorio.deliveries_pending, 7);
        let resumo = relatorio.summary();
        assert!(resumo.contains("0 lote(s) gravado(s)"), "{resumo}");
        assert!(resumo.contains("2 descartado(s)"), "{resumo}");
        assert!(resumo.contains("7 entrega(s) pendente(s)"), "{resumo}");
    });
}

#[test]
fn shutdown_nao_fecha_fila_antes_da_gravacao() {
    executar(async {
        let fila = Arc::new(SaveQueue::new());
        fila.enqueue(salvar(9, 9, 0)).expect("enfileirar");
        let observado = Arc::new(AtomicBool::new(false));
        let escritor = {
            let fila = Arc::clone(&fila);
            let observado = Arc::clone(&observado);
            move |lote: CharacterSave| {
                let fila = Arc::clone(&fila);
                let observado = Arc::clone(&observado);
                async move {
                    assert!(!fila.is_accepting(), "a entrada para antes do flush");
                    assert!(!fila.is_closed(), "a fila só fecha depois do flush");
                    observado.store(true, Ordering::SeqCst);
                    Ok::<save::SaveReceipt, SaveError>(save::SaveReceipt {
                        character_id: lote.character_id,
                        version: 1,
                    })
                }
            }
        };
        let relatorio = save::shutdown(&fila, Duration::from_secs(5), escritor, 0).await;
        assert_eq!(relatorio.flushed, 1);
        assert!(observado.load(Ordering::SeqCst));
        assert!(fila.is_closed());
    });
}

/// `CAP-38` — o p95 da leitura de personagem é medido e registrado, **sem limiar**.
///
/// Cenário do alvo `sistema_pg` §5: fixture com volume declarado (1 conta, 1 personagem e as
/// quatro linhas 1:1), 20 leituras de aquecimento e 200 medidas por `repo::characters::carregar` no
/// pool real. A prova é a medição completar e o número sair datado; o cenário não afirma teto e não
/// troca p95 por média (`specs/alvos/sistema-pg.md` §5).
#[test]
fn cap38_p95_da_leitura_de_personagem() {
    executar(async {
        let pool = comum_pool().await;
        let cenario = novo_personagem(&pool).await;
        const AQUECIMENTO: usize = 20;
        const AMOSTRAS: usize = 200;
        for _ in 0..AQUECIMENTO {
            let lido = characters::carregar(&pool, cenario.character_id, cenario.account_id)
                .await
                .expect("leitura de aquecimento")
                .expect("personagem da fixture");
            assert_eq!(lido.character_id, cenario.character_id);
        }
        let mut micros = Vec::with_capacity(AMOSTRAS);
        for _ in 0..AMOSTRAS {
            let inicio = std::time::Instant::now();
            let lido = characters::carregar(&pool, cenario.character_id, cenario.account_id)
                .await
                .expect("leitura medida");
            micros.push(inicio.elapsed().as_micros() as u64);
            assert_eq!(lido.expect("personagem da fixture").version, 0);
        }
        micros.sort_unstable();
        let p50 = micros[AMOSTRAS / 2];
        let p95 = micros[AMOSTRAS * 95 / 100];
        assert!(p95 > 0, "p95 medido em 0 us: a amostra não mediu nada");
        assert!(p95 >= p50, "p95 {p95} us abaixo do p50 {p50} us");
        println!(
            "CAP-38 p95={p95} us p50={p50} us amostras={AMOSTRAS} aquecimento={AQUECIMENTO} \
             volume=1_conta_1_personagem ambiente=PG17_container_wyd-repo-pg"
        );
    });
}

/// 0043: sob concorrência em REPEATABLE READ, o índice único físico continua
/// impedindo um Mortal de outro dono de usar o nome reservado pelo Arch vivo.
///
/// A transação A cria o Arch vinculado a um Mortal soft-deletado e segura a
/// transação aberta. A transação B (REPEATABLE READ, snapshot anterior ao
/// commit de A) tenta criar um Mortal com o mesmo nome; ela espera o índice
/// único e falha após o commit de A, mesmo sem enxergar a linha criada por A.
#[test]
fn arch_0043_unicidade_mantida_sob_concorrencia_em_repeatable_read() {
    executar(async {
        let pool = comum_pool().await;
        let a = novo_personagem(&pool).await;
        let nome: String = sqlx::query_scalar("SELECT name FROM game.character WHERE id = $1")
            .bind(a.character_id)
            .fetch_one(&pool)
            .await
            .expect("nome do Mortal A");
        sqlx::query("UPDATE game.character SET deleted_at = now() WHERE id = $1")
            .bind(a.character_id)
            .execute(&pool)
            .await
            .expect("soft-deletar Mortal A");

        let marca = tag();
        let person_b: i64 = sqlx::query_scalar(
            "INSERT INTO portal.person (email, password_hash) VALUES ($1, $2) RETURNING id",
        )
        .bind(format!("{marca}b@test.local"))
        .bind(HASH)
        .fetch_one(&pool)
        .await
        .expect("pessoa B");
        let conta_b: i64 = sqlx::query_scalar(
            "INSERT INTO game.account (person_id, slot, login, password_hash)
             VALUES ($1, 1, $2, $3) RETURNING id",
        )
        .bind(person_b)
        .bind(format!("r{marca}b"))
        .bind(HASH)
        .fetch_one(&pool)
        .await
        .expect("conta B");

        let mut tx_a = pool.begin().await.expect("abrir transação A");
        sqlx::query(
            "INSERT INTO game.character
                 (account_id, slot, name, tier, level, exp, content_version, arch_of_id)
             VALUES ($1, 1, $2, 'arch', 1, 0, 1, $3)",
        )
        .bind(a.account_id)
        .bind(&nome)
        .bind(a.character_id)
        .execute(&mut *tx_a)
        .await
        .expect("criar Arch A vinculado ao Mortal soft-deletado");

        let pool_b = pool.clone();
        let nome_b = nome.clone();
        let tarefa = tokio::spawn(async move {
            let mut tx_b = pool_b.begin().await.expect("abrir transação B");
            sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ")
                .execute(&mut *tx_b)
                .await
                .expect("isolar B em REPEATABLE READ");
            let resultado = sqlx::query(
                "INSERT INTO game.character (account_id, slot, name, content_version)
                 VALUES ($1, 0, $2, 1)",
            )
            .bind(conta_b)
            .bind(&nome_b)
            .execute(&mut *tx_b)
            .await;
            match resultado {
                Ok(_) => {
                    tx_b.commit().await.expect("commit de B");
                    Ok(())
                }
                Err(erro) => {
                    let _ = tx_b.rollback().await;
                    Err(erro)
                }
            }
        });

        let mut bloqueado = false;
        for _ in 0..5_000 {
            let esperando: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_locks
                  WHERE NOT granted AND pid <> pg_backend_pid()",
            )
            .fetch_one(&mut *tx_a)
            .await
            .expect("consultar espera do insert concorrente");
            if esperando > 0 {
                bloqueado = true;
                break;
            }
            tokio::task::yield_now().await;
        }
        assert!(
            bloqueado,
            "a transação B deveria esperar o índice único reservado por A"
        );
        tx_a.commit().await.expect("commit de A");

        let resultado = tarefa.await.expect("juntar tarefa da transação B");
        assert!(
            resultado.is_err(),
            "a transação B não pode gravar o nome reservado pelo Arch de A"
        );
        let vivos: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character
              WHERE name_fold = lower($1) AND deleted_at IS NULL",
        )
        .bind(&nome)
        .fetch_one(&pool)
        .await
        .expect("contar linhas vivas");
        assert_eq!(vivos, 1, "o nome deve ter uma única linha viva");
    });
}

/// Extrai o `boot_us` da linha JSON da sonda, sem depender de crate de JSON no alvo.
fn boot_us(linha: &str) -> u64 {
    linha
        .split("\"boot_us\":")
        .nth(1)
        .and_then(|resto| resto.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|digitos| digitos.parse().ok())
        .unwrap_or_else(|| panic!("linha da sonda sem boot_us: {linha}"))
}

/// `CAP-39` (`RNF-DB-005`): boot do processo `wyd-db` até a primeira conexão **do pool**.
///
/// A âncora é a sonda `crates/wyd-db/src/bin/wyd-db-boot.rs`: `t0` na primeira instrução de `main`
/// e `t1` no primeiro `acquire()` bem-sucedido de um `PgPool` aberto com `connect_lazy` — a conexão
/// de verdade acontece dentro da janela medida. Cada execução é um processo novo, como o boot real.
/// A prova é a medição existir, datada e repetida; o cenário **não** afirma prazo (`RNF-DB-005` não
/// tem teto aprovado).
#[test]
fn cap39_tempo_de_boot_ate_a_primeira_conexao_do_pool() {
    let dsn = crate::pg::dsn_sqlx();
    const EXECUCOES: usize = 5;
    let mut micros = Vec::with_capacity(EXECUCOES);
    let mut servidor = String::new();
    for _ in 0..EXECUCOES {
        let saida = std::process::Command::new(env!("CARGO_BIN_EXE_wyd-db-boot"))
            .env("WYD_DB_BOOT_DSN", &dsn)
            .output()
            .expect("a sonda de boot executou");
        assert!(
            saida.status.success(),
            "sonda saiu com {}: {}",
            saida.status,
            String::from_utf8_lossy(&saida.stderr)
        );
        let linha = String::from_utf8(saida.stdout).expect("saída da sonda em UTF-8");
        assert!(
            linha.contains("\"marco\":\"primeira_conexao_do_pool\""),
            "marco ausente na linha da sonda: {linha}"
        );
        let medida = boot_us(&linha);
        assert!(medida > 0, "boot medido em 0 us: a sonda não mediu nada");
        if servidor.is_empty() {
            servidor = linha
                .split("\"servidor\":\"")
                .nth(1)
                .and_then(|resto| resto.split('"').next())
                .unwrap_or("desconhecido")
                .to_owned();
        }
        micros.push(medida);
    }
    micros.sort_unstable();
    let p50 = micros[EXECUCOES / 2];
    println!(
        "CAP-39 boot_us={micros:?} p50={p50} execucoes={EXECUCOES} \
         marco=primeira_conexao_do_pool servidor={servidor} ambiente=PG17_container_wyd-repo-pg"
    );
}
