//! Aplicação idempotente de grant: fila, efeito e fechamento na mesma transação.
//!
//! Página dona: `planejamento-1.0.0/wyd-db/src/repo/grants.md`. A chave do pedido é a da própria
//! `ops.delivery_queue`; o dreno **não** escreve `ops.idempotency_record` (`wyd_game` não tem
//! privilégio nela). Repetir a chave devolve [`GrantError::Duplicate`] sem aplicar de novo.

use super::pg;
use sqlx::{PgConnection, PgPool};
use thiserror::Error;

/// Tipo de efeito do grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrantKind {
    /// Entrega item a um personagem.
    Item,
    /// Credita ouro na carteira da conta.
    Gold,
    /// Soma nível a um personagem.
    Level,
}

/// Pedido de grant com a chave estável do BFF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantRequest {
    /// Chave do pedido; repetir a mesma chave não aplica duas vezes.
    pub idempotency_key: String,
    /// Tipo do efeito.
    pub kind: GrantKind,
    /// Conta de destino do ouro, ou escopo opcional do item/nível.
    pub account_id: Option<i64>,
    /// Personagem de destino de item ou nível.
    pub character_id: Option<i64>,
    /// Índice do item no catálogo do cliente.
    pub item_index: Option<i32>,
    /// Quantidade do item.
    pub qty: Option<i32>,
    /// Ouro a creditar.
    pub amount: Option<i64>,
    /// Níveis a somar.
    pub level_delta: Option<i32>,
}

impl GrantRequest {
    /// Grant de item para um personagem.
    #[must_use]
    pub fn item(
        idempotency_key: impl Into<String>,
        character_id: i64,
        item_index: i32,
        qty: i32,
    ) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            kind: GrantKind::Item,
            account_id: None,
            character_id: Some(character_id),
            item_index: Some(item_index),
            qty: Some(qty),
            amount: None,
            level_delta: None,
        }
    }

    /// Grant de ouro para uma conta.
    #[must_use]
    pub fn gold(idempotency_key: impl Into<String>, account_id: i64, amount: i64) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            kind: GrantKind::Gold,
            account_id: Some(account_id),
            character_id: None,
            item_index: None,
            qty: None,
            amount: Some(amount),
            level_delta: None,
        }
    }

    /// Grant de nível para um personagem.
    #[must_use]
    pub fn level(idempotency_key: impl Into<String>, character_id: i64, delta: i32) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            kind: GrantKind::Level,
            account_id: None,
            character_id: Some(character_id),
            item_index: None,
            qty: None,
            amount: None,
            level_delta: Some(delta),
        }
    }
}

/// Regra que recusou o grant antes de qualquer efeito.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum GrantViolation {
    /// O pedido não carrega os campos que o `kind` exige.
    #[error("pedido de grant incoerente com o tipo")]
    InvalidRequest,
    /// O personagem não existe.
    #[error("personagem do grant não existe")]
    CharacterMissing,
    /// O personagem foi excluído.
    #[error("personagem do grant foi excluído")]
    CharacterDeleted,
    /// A conta do destino está bloqueada.
    #[error("conta do grant está bloqueada")]
    AccountBlocked,
    /// A conta não existe.
    #[error("conta do grant não existe")]
    AccountMissing,
    /// A conta está fechada.
    #[error("conta do grant está fechada")]
    AccountClosed,
    /// Os 80 slots da mochila estão ocupados.
    #[error("mochila sem slot livre")]
    InventoryFull,
    /// O ouro passaria do teto de 32 bits da carteira.
    #[error("ouro passaria do teto da carteira")]
    BalanceOverflow,
    /// O nível passaria do teto de 400 do schema.
    #[error("nível passaria do teto de 400")]
    LevelOverflow,
}

/// Falha da aplicação do grant.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum GrantError {
    /// A chave já foi fechada por uma aplicação anterior.
    #[error("grant já aplicado (entrega {delivery_id})")]
    Duplicate {
        /// Linha da fila que guarda a chave.
        delivery_id: i64,
    },
    /// O pedido ou o destino não passam na regra; nada foi gravado.
    #[error("grant inválido: {0}")]
    Invalid(GrantViolation),
    /// O driver ou a conexão não confirmaram a operação.
    #[error("banco indisponível: {detail}")]
    Unavailable {
        /// Diagnóstico do driver, com DSN redigida.
        detail: String,
    },
}

/// Resultado de uma aplicação bem-sucedida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrantReceipt {
    /// Linha da fila que guarda a chave.
    pub delivery_id: i64,
    /// `true` quando a chave já existia e a linha foi reivindicada agora.
    pub replayed: bool,
}

/// Efeito resolvido, usado também pelo dreno.
pub(crate) enum Effect {
    Item {
        character_id: i64,
        item_index: i32,
        qty: i32,
    },
    Gold {
        account_id: i64,
        amount: i64,
    },
    Level {
        character_id: i64,
        delta: i32,
    },
}

fn unavailable(error: sqlx::Error) -> GrantError {
    GrantError::Unavailable {
        detail: crate::migrate::error::redigir_dsn(&error.to_string()),
    }
}

fn effect_of(request: &GrantRequest) -> Result<Effect, GrantViolation> {
    match request.kind {
        GrantKind::Item => match (request.character_id, request.item_index, request.qty) {
            (Some(character_id), Some(item_index), Some(qty)) if item_index >= 0 && qty >= 1 => {
                Ok(Effect::Item {
                    character_id,
                    item_index,
                    qty,
                })
            }
            _ => Err(GrantViolation::InvalidRequest),
        },
        GrantKind::Gold => match (request.account_id, request.amount) {
            (Some(account_id), Some(amount)) if amount > 0 => {
                Ok(Effect::Gold { account_id, amount })
            }
            (Some(_), Some(_)) => Err(GrantViolation::InvalidRequest),
            _ => Err(GrantViolation::InvalidRequest),
        },
        GrantKind::Level => match (request.character_id, request.level_delta) {
            (Some(character_id), Some(delta)) if delta > 0 => Ok(Effect::Level {
                character_id,
                delta,
            }),
            _ => Err(GrantViolation::InvalidRequest),
        },
    }
}

pub(crate) fn effect_from_row(row: &pg::DeliveryRow) -> Result<Effect, GrantViolation> {
    match row.kind.as_str() {
        "item" => match (row.character_id, row.item_index, row.qty) {
            (Some(character_id), Some(item_index), Some(qty)) if item_index >= 0 && qty >= 1 => {
                Ok(Effect::Item {
                    character_id,
                    item_index,
                    qty,
                })
            }
            _ => Err(GrantViolation::InvalidRequest),
        },
        "gold" => match (row.account_id, row.gold_amount) {
            (Some(account_id), Some(amount)) if amount > 0 => {
                Ok(Effect::Gold { account_id, amount })
            }
            _ => Err(GrantViolation::InvalidRequest),
        },
        "level" => match (row.character_id, row.level_delta) {
            (Some(character_id), Some(delta)) if delta > 0 => Ok(Effect::Level {
                character_id,
                delta,
            }),
            _ => Err(GrantViolation::InvalidRequest),
        },
        _ => Err(GrantViolation::InvalidRequest),
    }
}

fn new_delivery(request: &GrantRequest) -> pg::NewDelivery<'_> {
    let (kind, account_id, character_id, item_index, qty, gold_amount, level_delta) =
        match request.kind {
            GrantKind::Item => (
                "item",
                request.account_id,
                request.character_id,
                request.item_index,
                request.qty,
                None,
                None,
            ),
            GrantKind::Gold => (
                "gold",
                request.account_id,
                None,
                None,
                None,
                request.amount,
                None,
            ),
            GrantKind::Level => (
                "level",
                request.account_id,
                request.character_id,
                None,
                None,
                None,
                request.level_delta,
            ),
        };
    pg::NewDelivery {
        idempotency_key: &request.idempotency_key,
        kind,
        account_id,
        character_id,
        item_index,
        qty,
        gold_amount,
        level_delta,
    }
}

/// Aplica o efeito dentro da transação corrente.
pub(crate) async fn apply_effect(
    conn: &mut PgConnection,
    effect: &Effect,
) -> Result<(), GrantError> {
    match effect {
        Effect::Item {
            character_id,
            item_index,
            qty,
        } => {
            let destino = pg::character_destination(&mut *conn, *character_id)
                .await
                .map_err(unavailable)?
                .ok_or(GrantError::Invalid(GrantViolation::CharacterMissing))?;
            if destino.deleted {
                return Err(GrantError::Invalid(GrantViolation::CharacterDeleted));
            }
            if destino.blocked {
                return Err(GrantError::Invalid(GrantViolation::AccountBlocked));
            }
            let slot = pg::free_item_slot(&mut *conn, *character_id)
                .await
                .map_err(unavailable)?
                .ok_or(GrantError::Invalid(GrantViolation::InventoryFull))?;
            pg::character_item_insert(&mut *conn, *character_id, slot, *item_index, *qty)
                .await
                .map_err(unavailable)
        }
        Effect::Gold { account_id, amount } => {
            let destino = pg::account_destination(&mut *conn, *account_id)
                .await
                .map_err(unavailable)?
                .ok_or(GrantError::Invalid(GrantViolation::AccountMissing))?;
            if !destino.active {
                return Err(GrantError::Invalid(GrantViolation::AccountClosed));
            }
            if destino.blocked {
                return Err(GrantError::Invalid(GrantViolation::AccountBlocked));
            }
            let saldo = pg::wallet_credit(&mut *conn, *account_id, *amount)
                .await
                .map_err(unavailable)?
                .ok_or(GrantError::Invalid(GrantViolation::BalanceOverflow))?;
            pg::ledger_append(&mut *conn, *account_id, *amount, saldo, "grant")
                .await
                .map_err(unavailable)
        }
        Effect::Level {
            character_id,
            delta,
        } => {
            let destino = pg::character_destination(&mut *conn, *character_id)
                .await
                .map_err(unavailable)?
                .ok_or(GrantError::Invalid(GrantViolation::CharacterMissing))?;
            if destino.deleted {
                return Err(GrantError::Invalid(GrantViolation::CharacterDeleted));
            }
            if destino.blocked {
                return Err(GrantError::Invalid(GrantViolation::AccountBlocked));
            }
            if destino.level.saturating_add(*delta) > 400 {
                return Err(GrantError::Invalid(GrantViolation::LevelOverflow));
            }
            let updated = pg::character_level_add(&mut *conn, *character_id, *delta)
                .await
                .map_err(unavailable)?;
            if updated == 0 {
                return Err(GrantError::Invalid(GrantViolation::CharacterMissing));
            }
            Ok(())
        }
    }
}

/// Aplica o grant uma vez por chave; repetição devolve [`GrantError::Duplicate`].
///
/// # Errors
///
/// [`GrantError::Duplicate`] para chave já fechada, [`GrantError::Invalid`] para pedido ou destino
/// que não passam na regra e [`GrantError::Unavailable`] quando o banco não confirma.
pub async fn apply(pool: &PgPool, request: &GrantRequest) -> Result<GrantReceipt, GrantError> {
    let effect = effect_of(request).map_err(GrantError::Invalid)?;
    let mut tx = pool.begin().await.map_err(unavailable)?;

    let inserted = pg::delivery_enqueue(&mut tx, &new_delivery(request))
        .await
        .map_err(unavailable)?;

    let delivery_id = match inserted {
        Some(delivery_id) => {
            let claimed = pg::delivery_claim_by_key(&mut tx, delivery_id)
                .await
                .map_err(unavailable)?;
            if claimed.is_none() {
                return Err(GrantError::Unavailable {
                    detail: "entrega recém-criada não pôde ser reivindicada".to_owned(),
                });
            }
            apply_effect(&mut tx, &effect).await?;
            pg::delivery_mark_applied(&mut tx, delivery_id)
                .await
                .map_err(unavailable)?;
            tx.commit().await.map_err(unavailable)?;
            return Ok(GrantReceipt {
                delivery_id,
                replayed: false,
            });
        }
        None => {
            let existing = pg::delivery_lock_by_key(&mut tx, &request.idempotency_key)
                .await
                .map_err(unavailable)?
                .ok_or(GrantError::Unavailable {
                    detail: "chave de entrega sumiu durante a transação".to_owned(),
                })?;
            match existing.status.as_str() {
                "pending" => {
                    let claimed = pg::delivery_claim_by_key(&mut tx, existing.id)
                        .await
                        .map_err(unavailable)?;
                    if claimed.is_none() {
                        return Err(GrantError::Duplicate {
                            delivery_id: existing.id,
                        });
                    }
                    apply_effect(&mut tx, &effect).await?;
                    pg::delivery_mark_applied(&mut tx, existing.id)
                        .await
                        .map_err(unavailable)?;
                    tx.commit().await.map_err(unavailable)?;
                    existing.id
                }
                _ => {
                    return Err(GrantError::Duplicate {
                        delivery_id: existing.id,
                    });
                }
            }
        }
    };

    Ok(GrantReceipt {
        delivery_id,
        replayed: true,
    })
}
