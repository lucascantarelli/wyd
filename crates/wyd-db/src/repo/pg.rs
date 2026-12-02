//! Ponto único de SQL das operações de repositório.
//!
//! Nenhuma outra função de `repo/` ou `transfer/` monta `sqlx::query`: este arquivo recebe a conexão,
//! executa instrução parametrizada e devolve linha ou contagem. Transação, commit, rollback e regra
//! ficam no módulo dono da operação (`characters`, `sessions`, `grants`, `delivery`, `economy`,
//! `transfer::save`).

use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

/// Linha de `game.character` lida para o snapshot.
pub(crate) struct CharacterRow {
    pub(crate) id: i64,
    pub(crate) account_id: i64,
    pub(crate) name: String,
    pub(crate) class: i16,
    pub(crate) tier: String,
    pub(crate) level: i32,
    pub(crate) exp: i64,
    pub(crate) coin: i64,
    pub(crate) magic: i32,
    pub(crate) learned_skill_mask: i64,
    pub(crate) score_bonus: i32,
    pub(crate) special_bonus: i32,
    pub(crate) skill_bonus: i32,
    pub(crate) critical: i16,
    pub(crate) save_mana: i16,
    pub(crate) recall_x: Option<i16>,
    pub(crate) recall_y: Option<i16>,
    pub(crate) pos_x: Option<i16>,
    pub(crate) pos_y: Option<i16>,
    pub(crate) content_version: i16,
    pub(crate) version: i64,
    pub(crate) deleted_at_millis: Option<i64>,
}

/// Linha de `game.session` lida para o snapshot.
pub(crate) struct SessionRow {
    pub(crate) id: i64,
    pub(crate) account_id: i64,
    pub(crate) character_id: Option<i64>,
    pub(crate) group_id: i16,
    pub(crate) channel: i16,
    pub(crate) client_version: i32,
    pub(crate) opened_at_millis: i64,
    pub(crate) released_at_millis: Option<i64>,
    pub(crate) released_reason: Option<String>,
}

/// Estado do personagem que o lote de save atualiza por CAS.
pub(crate) struct CharacterSaveRow {
    pub(crate) character_id: i64,
    pub(crate) account_id: i64,
    pub(crate) expected_version: i64,
    pub(crate) level: i32,
    pub(crate) exp: i64,
    pub(crate) coin: i64,
    pub(crate) magic: i32,
    pub(crate) learned_skill_mask: i64,
    pub(crate) score_bonus: i32,
    pub(crate) special_bonus: i32,
    pub(crate) skill_bonus: i32,
    pub(crate) critical: i16,
    pub(crate) save_mana: i16,
    pub(crate) position: Option<(i16, i16)>,
}

/// Valores de `game.character_status` no lote.
pub(crate) struct StatusSaveRow {
    pub(crate) hp: i32,
    pub(crate) mp: i32,
    pub(crate) hp_max: i32,
    pub(crate) mp_max: i32,
    pub(crate) pvp_points: i32,
    pub(crate) regen_hp: i16,
    pub(crate) regen_mp: i16,
    pub(crate) resist_fire: i16,
    pub(crate) resist_ice: i16,
    pub(crate) resist_thunder: i16,
    pub(crate) resist_magic: i16,
}

/// Valores de `game.character_scores` no lote.
pub(crate) struct ScoresSaveRow {
    pub(crate) base_ac: i32,
    pub(crate) base_damage: i32,
    pub(crate) base_attack_run: i16,
    pub(crate) base_direction: i16,
    pub(crate) base_chaos_rate: i16,
    pub(crate) base_str: i16,
    pub(crate) base_int: i16,
    pub(crate) base_dex: i16,
    pub(crate) base_con: i16,
    pub(crate) current_ac: i32,
    pub(crate) current_damage: i32,
    pub(crate) current_attack_run: i16,
    pub(crate) current_direction: i16,
    pub(crate) current_chaos_rate: i16,
    pub(crate) current_str: i16,
    pub(crate) current_int: i16,
    pub(crate) current_dex: i16,
    pub(crate) current_con: i16,
}

/// Valores de `game.character_special` no lote.
pub(crate) struct SpecialSaveRow {
    pub(crate) special_1: i32,
    pub(crate) special_2: i32,
    pub(crate) special_3: i32,
    pub(crate) special_4: i32,
}

/// Valores de `game.character_short_skill` no lote.
pub(crate) struct ShortSkillSaveRow {
    pub(crate) slot_1: i16,
    pub(crate) slot_2: i16,
    pub(crate) slot_3: i16,
    pub(crate) slot_4: i16,
}

/// Linha do pedido de entrega.
pub(crate) struct DeliveryRow {
    pub(crate) id: i64,
    pub(crate) kind: String,
    pub(crate) account_id: Option<i64>,
    pub(crate) character_id: Option<i64>,
    pub(crate) item_index: Option<i32>,
    pub(crate) qty: Option<i32>,
    pub(crate) gold_amount: Option<i64>,
    pub(crate) level_delta: Option<i32>,
    pub(crate) status: String,
}

/// Pedido novo a enfileirar; os campos nulos são os do `kind`.
pub(crate) struct NewDelivery<'a> {
    pub(crate) idempotency_key: &'a str,
    pub(crate) kind: &'a str,
    pub(crate) account_id: Option<i64>,
    pub(crate) character_id: Option<i64>,
    pub(crate) item_index: Option<i32>,
    pub(crate) qty: Option<i32>,
    pub(crate) gold_amount: Option<i64>,
    pub(crate) level_delta: Option<i32>,
}

/// Destino do efeito de item ou nível.
pub(crate) struct CharacterDestination {
    pub(crate) deleted: bool,
    pub(crate) blocked: bool,
    pub(crate) level: i32,
}

/// Destino do efeito de ouro.
pub(crate) struct AccountDestination {
    pub(crate) active: bool,
    pub(crate) blocked: bool,
}

/// Lê o personagem pela chave `(id, account_id)`, ignorando excluído.
pub(crate) async fn character_load(
    conn: &mut PgConnection,
    character_id: i64,
    account_id: i64,
) -> Result<Option<CharacterRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT id, account_id, name, class, tier, level, exp, coin, magic,
                learned_skill_mask, score_bonus, special_bonus, skill_bonus, critical, save_mana,
                recall_x, recall_y, pos_x, pos_y, content_version, version,
                (extract(epoch FROM deleted_at) * 1000)::bigint AS deleted_at_millis
           FROM game.character
          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
    )
    .bind(character_id)
    .bind(account_id)
    .fetch_optional(&mut *conn)
    .await?;
    found.map(character_from_row).transpose()
}

fn character_from_row(line: PgRow) -> Result<CharacterRow, sqlx::Error> {
    Ok(CharacterRow {
        id: line.try_get("id")?,
        account_id: line.try_get("account_id")?,
        name: line.try_get("name")?,
        class: line.try_get("class")?,
        tier: line.try_get("tier")?,
        level: line.try_get("level")?,
        exp: line.try_get("exp")?,
        coin: line.try_get("coin")?,
        magic: line.try_get("magic")?,
        learned_skill_mask: line.try_get("learned_skill_mask")?,
        score_bonus: line.try_get("score_bonus")?,
        special_bonus: line.try_get("special_bonus")?,
        skill_bonus: line.try_get("skill_bonus")?,
        critical: line.try_get("critical")?,
        save_mana: line.try_get("save_mana")?,
        recall_x: line.try_get("recall_x")?,
        recall_y: line.try_get("recall_y")?,
        pos_x: line.try_get("pos_x")?,
        pos_y: line.try_get("pos_y")?,
        content_version: line.try_get("content_version")?,
        version: line.try_get("version")?,
        deleted_at_millis: line.try_get("deleted_at_millis")?,
    })
}

/// Lê a sessão pelo identificador.
pub(crate) async fn session_load(
    conn: &mut PgConnection,
    session_id: i64,
) -> Result<Option<SessionRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT id, account_id, character_id, group_id, channel, client_version,
                (extract(epoch FROM opened_at) * 1000)::bigint AS opened_at_millis,
                (extract(epoch FROM released_at) * 1000)::bigint AS released_at_millis,
                released_reason
           FROM game.session
          WHERE id = $1",
    )
    .bind(session_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|line| {
            Ok(SessionRow {
                id: line.try_get("id")?,
                account_id: line.try_get("account_id")?,
                character_id: line.try_get("character_id")?,
                group_id: line.try_get("group_id")?,
                channel: line.try_get("channel")?,
                client_version: line.try_get("client_version")?,
                opened_at_millis: line.try_get("opened_at_millis")?,
                released_at_millis: line.try_get("released_at_millis")?,
                released_reason: line.try_get("released_reason")?,
            })
        })
        .transpose()
}

/// Versão atual do personagem, se ele existe na conta e não está excluído.
pub(crate) async fn character_version(
    conn: &mut PgConnection,
    character_id: i64,
    account_id: i64,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT version FROM game.character
          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
    )
    .bind(character_id)
    .bind(account_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Aplica o CAS da linha principal e devolve a versão nova, ou `None` quando não achou a esperada.
pub(crate) async fn character_apply_save(
    conn: &mut PgConnection,
    save: &CharacterSaveRow,
) -> Result<Option<i64>, sqlx::Error> {
    let (pos_x, pos_y) = match save.position {
        Some((x, y)) => (Some(x), Some(y)),
        None => (None, None),
    };
    sqlx::query_scalar(
        "UPDATE game.character
            SET level = $3, exp = $4, coin = $5, magic = $6, learned_skill_mask = $7,
                score_bonus = $8, special_bonus = $9, skill_bonus = $10, critical = $11,
                save_mana = $12, pos_x = $13, pos_y = $14, version = version + 1
          WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL AND version = $15
          RETURNING version",
    )
    .bind(save.character_id)
    .bind(save.account_id)
    .bind(save.level)
    .bind(save.exp)
    .bind(save.coin)
    .bind(save.magic)
    .bind(save.learned_skill_mask)
    .bind(save.score_bonus)
    .bind(save.special_bonus)
    .bind(save.skill_bonus)
    .bind(save.critical)
    .bind(save.save_mana)
    .bind(pos_x)
    .bind(pos_y)
    .bind(save.expected_version)
    .fetch_optional(&mut *conn)
    .await
}

/// Atualiza a linha 1:1 de status; `0` significa que o personagem não tem a linha.
pub(crate) async fn character_status_update(
    conn: &mut PgConnection,
    character_id: i64,
    status: &StatusSaveRow,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE game.character_status
            SET hp = $2, mp = $3, hp_max = $4, mp_max = $5, pvp_points = $6,
                regen_hp = $7, regen_mp = $8, resist_fire = $9, resist_ice = $10,
                resist_thunder = $11, resist_magic = $12
          WHERE character_id = $1",
    )
    .bind(character_id)
    .bind(status.hp)
    .bind(status.mp)
    .bind(status.hp_max)
    .bind(status.mp_max)
    .bind(status.pvp_points)
    .bind(status.regen_hp)
    .bind(status.regen_mp)
    .bind(status.resist_fire)
    .bind(status.resist_ice)
    .bind(status.resist_thunder)
    .bind(status.resist_magic)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

/// Atualiza a linha 1:1 de atributos.
pub(crate) async fn character_scores_update(
    conn: &mut PgConnection,
    character_id: i64,
    scores: &ScoresSaveRow,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE game.character_scores
            SET base_ac = $2, base_damage = $3, base_attack_run = $4, base_direction = $5,
                base_chaos_rate = $6, base_str = $7, base_int = $8, base_dex = $9,
                base_con = $10, current_ac = $11, current_damage = $12,
                current_attack_run = $13, current_direction = $14, current_chaos_rate = $15,
                current_str = $16, current_int = $17, current_dex = $18, current_con = $19
          WHERE character_id = $1",
    )
    .bind(character_id)
    .bind(scores.base_ac)
    .bind(scores.base_damage)
    .bind(scores.base_attack_run)
    .bind(scores.base_direction)
    .bind(scores.base_chaos_rate)
    .bind(scores.base_str)
    .bind(scores.base_int)
    .bind(scores.base_dex)
    .bind(scores.base_con)
    .bind(scores.current_ac)
    .bind(scores.current_damage)
    .bind(scores.current_attack_run)
    .bind(scores.current_direction)
    .bind(scores.current_chaos_rate)
    .bind(scores.current_str)
    .bind(scores.current_int)
    .bind(scores.current_dex)
    .bind(scores.current_con)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

/// Atualiza a linha 1:1 de especiais.
pub(crate) async fn character_special_update(
    conn: &mut PgConnection,
    character_id: i64,
    special: &SpecialSaveRow,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE game.character_special
            SET special_1 = $2, special_2 = $3, special_3 = $4, special_4 = $5
          WHERE character_id = $1",
    )
    .bind(character_id)
    .bind(special.special_1)
    .bind(special.special_2)
    .bind(special.special_3)
    .bind(special.special_4)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

/// Atualiza a linha 1:1 de atalhos de habilidade.
pub(crate) async fn character_short_skill_update(
    conn: &mut PgConnection,
    character_id: i64,
    short_skill: &ShortSkillSaveRow,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE game.character_short_skill
            SET slot_1 = $2, slot_2 = $3, slot_3 = $4, slot_4 = $5
          WHERE character_id = $1",
    )
    .bind(character_id)
    .bind(short_skill.slot_1)
    .bind(short_skill.slot_2)
    .bind(short_skill.slot_3)
    .bind(short_skill.slot_4)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

/// Enfileira um pedido novo; `None` quando a chave já existe.
pub(crate) async fn delivery_enqueue(
    conn: &mut PgConnection,
    delivery: &NewDelivery<'_>,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO ops.delivery_queue
             (idempotency_key, kind, account_id, character_id, item_index, qty,
              gold_amount, level_delta)
         VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (idempotency_key) DO NOTHING
         RETURNING id",
    )
    .bind(delivery.idempotency_key)
    .bind(delivery.kind)
    .bind(delivery.account_id)
    .bind(delivery.character_id)
    .bind(delivery.item_index)
    .bind(delivery.qty)
    .bind(delivery.gold_amount)
    .bind(delivery.level_delta)
    .fetch_optional(&mut *conn)
    .await
}

/// Trava a linha da chave para o restante da transação.
pub(crate) async fn delivery_lock_by_key(
    conn: &mut PgConnection,
    idempotency_key: &str,
) -> Result<Option<DeliveryRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT id, kind, account_id, character_id, item_index, qty, gold_amount,
                level_delta, status
           FROM ops.delivery_queue
          WHERE idempotency_key = $1::uuid
          FOR UPDATE",
    )
    .bind(idempotency_key)
    .fetch_optional(&mut *conn)
    .await?;
    found.map(delivery_from_row).transpose()
}

/// Reivindica uma linha que ainda está `pending`.
pub(crate) async fn delivery_claim_by_key(
    conn: &mut PgConnection,
    delivery_id: i64,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE ops.delivery_queue
            SET status = 'claimed', claimed_at = now(), attempt_count = attempt_count + 1
          WHERE id = $1 AND status = 'pending'
          RETURNING id",
    )
    .bind(delivery_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Reserva a próxima linha `pending` em ordem de `id`, sem esperar por outra sessão.
pub(crate) async fn delivery_claim_next(
    conn: &mut PgConnection,
) -> Result<Option<DeliveryRow>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT id, kind, account_id, character_id, item_index, qty, gold_amount,
                level_delta, status
           FROM ops.delivery_queue
          WHERE status = 'pending'
          ORDER BY id
          LIMIT 1
          FOR UPDATE SKIP LOCKED",
    )
    .fetch_optional(&mut *conn)
    .await?;
    found.map(delivery_from_row).transpose()
}

fn delivery_from_row(line: PgRow) -> Result<DeliveryRow, sqlx::Error> {
    Ok(DeliveryRow {
        id: line.try_get("id")?,
        kind: line.try_get("kind")?,
        account_id: line.try_get("account_id")?,
        character_id: line.try_get("character_id")?,
        item_index: line.try_get("item_index")?,
        qty: line.try_get("qty")?,
        gold_amount: line.try_get("gold_amount")?,
        level_delta: line.try_get("level_delta")?,
        status: line.try_get("status")?,
    })
}

/// Fecha a linha como `applied`.
pub(crate) async fn delivery_mark_applied(
    conn: &mut PgConnection,
    delivery_id: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE ops.delivery_queue
            SET status = 'applied', closed_at = now()
          WHERE id = $1 AND status = 'claimed'",
    )
    .bind(delivery_id)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

/// Fecha a linha como `failed`, com motivo de 1–200 caracteres.
pub(crate) async fn delivery_mark_failed(
    conn: &mut PgConnection,
    delivery_id: i64,
    reason: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE ops.delivery_queue
            SET status = 'failed', closed_at = now(), failure_reason = $2
          WHERE id = $1 AND status = 'claimed'",
    )
    .bind(delivery_id)
    .bind(reason)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

/// Quantas linhas ainda aguardam dreno.
pub(crate) async fn delivery_pending_count(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM ops.delivery_queue WHERE status = 'pending'")
        .fetch_one(&mut *conn)
        .await
}

/// Conta, exclusão e bloqueio do personagem de destino.
pub(crate) async fn character_destination(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<Option<CharacterDestination>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT (c.deleted_at IS NOT NULL) AS deleted,
                COALESCE(m.blocked, false) AS blocked,
                c.level
           FROM game.character c
           LEFT JOIN game.account_moderation m ON m.account_id = c.account_id
          WHERE c.id = $1",
    )
    .bind(character_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|line| {
            Ok(CharacterDestination {
                deleted: line.try_get("deleted")?,
                blocked: line.try_get("blocked")?,
                level: line.try_get("level")?,
            })
        })
        .transpose()
}

/// Estado e bloqueio da conta de destino.
pub(crate) async fn account_destination(
    conn: &mut PgConnection,
    account_id: i64,
) -> Result<Option<AccountDestination>, sqlx::Error> {
    let found = sqlx::query(
        "SELECT a.status, COALESCE(m.blocked, false) AS blocked
           FROM game.account a
           LEFT JOIN game.account_moderation m ON m.account_id = a.id
          WHERE a.id = $1",
    )
    .bind(account_id)
    .fetch_optional(&mut *conn)
    .await?;
    found
        .map(|line| {
            let status: String = line.try_get("status")?;
            Ok(AccountDestination {
                active: status == "active",
                blocked: line.try_get("blocked")?,
            })
        })
        .transpose()
}

/// Primeiro slot livre da mochila (0–79), ou `None` quando os 80 estão ocupados.
pub(crate) async fn free_item_slot(
    conn: &mut PgConnection,
    character_id: i64,
) -> Result<Option<i16>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT s::smallint
           FROM generate_series(0, 79) AS s
          WHERE NOT EXISTS (
                SELECT 1 FROM game.character_item i
                 WHERE i.character_id = $1 AND i.slot = s
          )
          ORDER BY s
          LIMIT 1",
    )
    .bind(character_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Grava o item concedido no slot reservado.
pub(crate) async fn character_item_insert(
    conn: &mut PgConnection,
    character_id: i64,
    slot: i16,
    item_index: i32,
    qty: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.character_item (character_id, slot, item_index, qty)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(character_id)
    .bind(slot)
    .bind(item_index)
    .bind(qty)
    .execute(&mut *conn)
    .await
    .map(|_| ())
}

/// Soma nível respeitando o teto de `ck_character_nivel`, e invalida a versão lida.
pub(crate) async fn character_level_add(
    conn: &mut PgConnection,
    character_id: i64,
    delta: i32,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE game.character
            SET level = least(level + $2, 400), version = version + 1
          WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(character_id)
    .bind(delta)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

/// Credita a carteira, criando a linha que faltar; `None` quando o teto de 32 bits seria passado.
pub(crate) async fn wallet_credit(
    conn: &mut PgConnection,
    account_id: i64,
    amount: i64,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO game.account_wallet (account_id, coin)
         VALUES ($1, $2)
         ON CONFLICT (account_id) DO UPDATE
            SET coin = game.account_wallet.coin + EXCLUDED.coin
          WHERE game.account_wallet.coin + EXCLUDED.coin <= 2147483647
         RETURNING coin",
    )
    .bind(account_id)
    .bind(amount)
    .fetch_optional(&mut *conn)
    .await
}

/// Acrescenta a linha de histórico da carteira.
pub(crate) async fn ledger_append(
    conn: &mut PgConnection,
    account_id: i64,
    delta: i64,
    balance_after: i64,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.account_ledger (account_id, delta, balance_after, reason)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(account_id)
    .bind(delta)
    .bind(balance_after)
    .bind(reason)
    .execute(&mut *conn)
    .await
    .map(|_| ())
}
