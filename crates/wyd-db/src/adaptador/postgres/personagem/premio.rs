//! Entrega idempotente dos prêmios de nível (`content.level_item`).
//!
//! A seleção pura fica no `wyd-core`; aqui ficam a leitura das linhas de conteúdo, a
//! reivindicação única em `game.level_item_claim`, a inserção no primeiro slot livre da
//! mochila (`16..=79`) e o fallback para `ops.delivery_queue` quando os 64 slots estão ocupados.
//!
//! `extras` é o array posicional de pares `(efeito, valor)` do `LevelItem.txt`; a entrega aplica
//! o refino de `EF_SANC` (`43`). O seed não traz ancient nem gema nesses extras, e os demais
//! pares de efeito não têm coluna em `game.character_item`; a fila de mochila cheia também guarda
//! apenas `item_index`/`qty` e não preserva o refino.
//!
//! Avaliação para preservar o refino no fallback (`H`, sem mudança de schema nesta rodada): uma
//! coluna aditiva `item_refine smallint NOT NULL DEFAULT 0` em `ops.delivery_queue` mantém
//! compatibilidade com linhas e `INSERT`s atuais; o enfileiramento gravaria `premio.refino` e o
//! dreno (`gateway/entrega.rs`) aplicaria o refino no item entregue. Não foi implementada agora
//! porque exige migration própria, ajuste do dreno e teste de fila cheia com refino.

use std::fmt::Write;

use sqlx::{PgConnection, Row};
use wyd_core::modelo::nivel_item::{
    refino_dos_extras, selecionar_premios_de_nivel, PremioDeNivel, TIPO_INDEPENDENTE_DE_CLASSE,
};

use crate::adaptador::postgres::{economia, personagem};

const PRIMEIRO_SLOT_MOCHILA: i32 = 16;
const ULTIMO_SLOT_MOCHILA: i32 = 79;
const TENTATIVAS_SLOT: usize = 64;

/// Dados do personagem para selecionar e entregar os prêmios de nível.
pub(crate) struct PedidoDePremio {
    pub(crate) character_id: i64,
    pub(crate) account_id: i64,
    pub(crate) class_id: i16,
    pub(crate) level_expected: i32,
    pub(crate) level_after: i32,
    pub(crate) forca: i16,
    pub(crate) inteligencia: i16,
    pub(crate) destreza: i16,
}

/// Entrega os prêmios dos níveis atravessados entre `level_expected` e `level_after`.
pub(crate) async fn entregar_premios_de_nivel(
    conn: &mut PgConnection,
    pedido: PedidoDePremio,
) -> Result<(), sqlx::Error> {
    if pedido.level_after <= pedido.level_expected {
        return Ok(());
    }
    let linhas = sqlx::query(
        "SELECT ordinal, level, class_id, type_id, item_index, extras::text AS extras
           FROM content.level_item
          WHERE level > $1 AND level <= $2
            AND (type_id = $3 OR class_id = $4)
          ORDER BY level, ordinal",
    )
    .bind(pedido.level_expected)
    .bind(pedido.level_after)
    .bind(TIPO_INDEPENDENTE_DE_CLASSE)
    .bind(pedido.class_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut candidatos = Vec::with_capacity(linhas.len());
    for linha in linhas {
        let extras: Vec<i16> = ler_extras(&linha.try_get::<String, _>("extras")?)?;
        candidatos.push(PremioDeNivel {
            ordinal: linha.try_get("ordinal")?,
            level: linha.try_get("level")?,
            class_id: linha.try_get("class_id")?,
            type_id: linha.try_get("type_id")?,
            item_index: linha.try_get("item_index")?,
            refino: refino_dos_extras(&extras),
        });
    }
    let premios = selecionar_premios_de_nivel(
        pedido.level_expected,
        pedido.level_after,
        pedido.class_id,
        pedido.forca,
        pedido.inteligencia,
        pedido.destreza,
        &candidatos,
    );
    for premio in premios {
        if !reivindicar(conn, pedido.character_id, premio.ordinal).await? {
            continue;
        }
        if !entregar_na_mochila(conn, pedido.character_id, premio.item_index, premio.refino).await?
        {
            enfileirar(conn, pedido.account_id, pedido.character_id, premio).await?;
        }
    }
    Ok(())
}

async fn reivindicar(
    conn: &mut PgConnection,
    character_id: i64,
    level_item_id: i16,
) -> Result<bool, sqlx::Error> {
    sqlx::query(
        "INSERT INTO game.level_item_claim (character_id, level_item_id)
         VALUES ($1, $2)
         ON CONFLICT (character_id, level_item_id) DO NOTHING",
    )
    .bind(character_id)
    .bind(level_item_id)
    .execute(&mut *conn)
    .await
    .map(|resultado| resultado.rows_affected() == 1)
}

fn ler_extras(texto: &str) -> Result<Vec<i16>, sqlx::Error> {
    serde_json::from_str(texto).map_err(|erro| sqlx::Error::Decode(Box::new(erro)))
}

async fn entregar_na_mochila(
    conn: &mut PgConnection,
    character_id: i64,
    item_index: i32,
    refino: u8,
) -> Result<bool, sqlx::Error> {
    for _ in 0..TENTATIVAS_SLOT {
        let Some(slot) = economia::free_backpack_slot(
            &mut *conn,
            character_id,
            PRIMEIRO_SLOT_MOCHILA,
            ULTIMO_SLOT_MOCHILA,
        )
        .await?
        else {
            return Ok(false);
        };
        if personagem::character_item_insert(
            &mut *conn,
            character_id,
            slot,
            item_index,
            1,
            i16::from(refino),
        )
        .await?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

async fn enfileirar(
    conn: &mut PgConnection,
    account_id: i64,
    character_id: i64,
    premio: PremioDeNivel,
) -> Result<(), sqlx::Error> {
    let chave = chave_de_entrega(character_id, premio.ordinal);
    sqlx::query(
        "INSERT INTO ops.delivery_queue
                (idempotency_key, kind, account_id, character_id, item_index, qty, status)
         VALUES ($1::uuid, 'item', $2, $3, $4, 1, 'pending')",
    )
    .bind(chave)
    .bind(account_id)
    .bind(character_id)
    .bind(premio.item_index)
    .execute(&mut *conn)
    .await
    .map(|_| ())
}

/// Chave UUID determinística para o fallback da fila: personagem (64 bits), ordinal (16 bits)
/// e o sufixo fixo `LVLITM`, sem perder bits de nenhum dos dois.
fn chave_de_entrega(character_id: i64, level_item_id: i16) -> String {
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&(character_id as u64).to_be_bytes());
    bytes[8..10].copy_from_slice(&(level_item_id as u16).to_be_bytes());
    bytes[10..].copy_from_slice(b"LVLITM");
    let mut hex = String::with_capacity(32);
    for byte in bytes {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn chave_de_entrega_e_uuid_estavel_e_unica_por_personagem_e_nivel() {
        let primeira = chave_de_entrega(42, 29);
        assert_eq!(primeira, chave_de_entrega(42, 29));
        assert_eq!(primeira.len(), 36);
        assert_eq!(
            primeira.chars().filter(|c| *c == '-').count(),
            4,
            "formato UUID com quatro hífens"
        );
        assert_ne!(primeira, chave_de_entrega(43, 29));
        assert_ne!(primeira, chave_de_entrega(42, 30));
    }

    #[test]
    fn extras_json_preserva_os_pares_de_inteiros() {
        assert_eq!(
            ler_extras("[43,3,2,20,42,40]").expect("extras"),
            vec![43, 3, 2, 20, 42, 40]
        );
        assert_eq!(ler_extras("[]").expect("vazio"), Vec::<i16>::new());
        assert!(ler_extras("[43,3").is_err());
    }
}
