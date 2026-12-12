//! `load_character`: fotografia do personagem escopada à conta.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/repo/characters.md`. Personagem de outra conta ou
//! excluído é `None`, nunca erro; o core decide o significado. O SQL mora em `super::pg`.

use crate::adaptador::postgres::personagem;
use crate::erro::ErroRepositorio;
use sqlx::PgPool;

/// Fotografia do personagem para o core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetratoPersonagem {
    /// Identificador do personagem.
    pub character_id: i64,
    /// Conta dona; é parte da chave de leitura.
    pub account_id: i64,
    /// Nome do personagem.
    pub name: String,
    /// Classe do personagem.
    pub class: i16,
    /// Tier de progressão.
    pub tier: String,
    /// Nível atual.
    pub level: i32,
    /// Experiência acumulada.
    pub exp: i64,
    /// Moeda do personagem (não é a carteira da conta).
    pub coin: i64,
    /// Mana mágica.
    pub magic: i32,
    /// Máscara de habilidades aprendidas.
    pub learned_skill_mask: i64,
    /// Bônus de atributos.
    pub score_bonus: i32,
    /// Bônus de especiais.
    pub special_bonus: i32,
    /// Bônus de habilidades.
    pub skill_bonus: i32,
    /// Taxa crítica.
    pub critical: i16,
    /// Mana salva.
    pub save_mana: i16,
    /// Posição de retorno gravada pela gema estelar.
    pub recall_x: Option<i16>,
    /// Posição de retorno gravada pela gema estelar.
    pub recall_y: Option<i16>,
    /// Posição atual no mapa, quando conhecida.
    pub pos_x: Option<i16>,
    /// Posição atual no mapa, quando conhecida.
    pub pos_y: Option<i16>,
    /// Versão de conteúdo com que o personagem foi criado.
    pub content_version: i16,
    /// Versão otimista do estado; o save compara com esta.
    pub version: i64,
    /// Instante de exclusão em milissegundos; sempre `None`, porque excluído é ausência.
    pub deleted_at_millis: Option<i64>,
}

/// Lê o personagem pela chave `(character_id, account_id)`.
///
/// # Errors
///
/// [`ErroRepositorio::Indisponivel`] quando o driver ou a conexão falham.
pub async fn carregar(
    pool: &PgPool,
    character_id: i64,
    account_id: i64,
) -> Result<Option<RetratoPersonagem>, ErroRepositorio> {
    let mut conn = pool.acquire().await.map_err(ErroRepositorio::driver)?;
    let found = personagem::character_load(&mut conn, character_id, account_id)
        .await
        .map_err(ErroRepositorio::driver)?;
    Ok(found.map(|row| RetratoPersonagem {
        character_id: row.id,
        account_id: row.account_id,
        name: row.name,
        class: row.class,
        tier: row.tier,
        level: row.level,
        exp: row.exp,
        coin: row.coin,
        magic: row.magic,
        learned_skill_mask: row.learned_skill_mask,
        score_bonus: row.score_bonus,
        special_bonus: row.special_bonus,
        skill_bonus: row.skill_bonus,
        critical: row.critical,
        save_mana: row.save_mana,
        recall_x: row.recall_x,
        recall_y: row.recall_y,
        pos_x: row.pos_x,
        pos_y: row.pos_y,
        content_version: row.content_version,
        version: row.version,
        deleted_at_millis: row.deleted_at_millis,
    }))
}
