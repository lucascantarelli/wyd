//! Leitura de conteúdo do mundo (NPCs, templates e itens de loja) para o servidor.

use super::erros::map_erro_sql;
use sqlx::{PgPool, Row};
use wyd_core::porta::core_repository::StoreError;

/// Definição de NPC lida de `content.npc_definition`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinicaoNpcBanco {
    /// `id` do insumo.
    pub id: i32,
    /// Template em `content.npc_template`.
    pub template_name: String,
    /// Nome exibido no cliente.
    pub display_name: String,
    /// `enabled`.
    pub enabled: bool,
    /// `map_id`.
    pub map_id: i16,
    /// `pos_x`.
    pub pos_x: i16,
    /// `pos_y`.
    pub pos_y: i16,
    /// `route_type`.
    pub route_type: i16,
    /// `merchant` de `npc_definition`.
    pub merchant: i16,
    /// `generator_index` (reservado ao gerador/respawn posterior).
    pub generator_index: Option<i32>,
}

/// Hash de template de NPC lido de `content.npc_template`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateNpcBanco {
    /// `template_name`.
    pub template_name: String,
    /// `sha256` em hexadecimal minúsculo.
    pub sha256: String,
}

/// Item de loja lido de `content.npc_shop_item`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemLojaBanco {
    /// `npc_id`.
    pub npc_id: i32,
    /// `slot` (índice posicional de `MSG_ShopList`, 0..26).
    pub slot: i16,
    /// `item_index`.
    pub item_index: i32,
    /// Três pares `(efeito, valor)`.
    pub efeitos: [[i16; 2]; 3],
    /// `quantity` (quantidade da pilha no slot).
    pub quantity: i16,
}

/// Linha de `content.item_catalog` combinada com o override de `game.item_price`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemCatalogoBanco {
    /// `item_index` do catálogo.
    pub item_index: i32,
    /// `base_price` do catálogo.
    pub base_price: i64,
    /// `buy_price` do override global, quando houver linha em `game.item_price`.
    pub compra_override: Option<i64>,
    /// `sell_price` do override global, quando houver linha em `game.item_price`.
    pub venda_override: Option<i64>,
    /// `true` quando `effect_names` contém `ef_volatile`.
    pub volatil: bool,
    /// Grau do item (`content.item_catalog.grade`).
    pub grade: i16,
}

/// Linha de `content.skill_catalog` necessária ao cálculo do ataque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillCatalogoBanco {
    /// `skill_index` (`0..=247`).
    pub skill_index: i16,
    /// `mana_spent` base.
    pub mana_spent: i16,
    /// `instance_type`.
    pub instance_type: i16,
    /// `instance_value`.
    pub instance_value: i16,
    /// `affect_value`.
    pub affect_value: i16,
    /// `passive`.
    pub passive: bool,
    /// `max_target`.
    pub max_target: i16,
    /// `range_tiles`.
    pub range_tiles: i16,
    /// `aggressive`.
    pub aggressive: bool,
    /// `target_type`.
    pub target_type: i16,
    /// `party`.
    pub party: bool,
}

/// Conteúdo de NPCs lido do banco para um mapa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConteudoNpcBanco {
    /// Definições habilitadas do mapa, em ordem de `id`.
    pub definicoes: Vec<DefinicaoNpcBanco>,
    /// Todos os templates conhecidos, em ordem de `template_name`.
    pub templates: Vec<TemplateNpcBanco>,
    /// Itens de `content.npc_shop_item` dos NPCs habilitados do mapa, em ordem de `npc_id`/`slot`.
    pub lojas: Vec<ItemLojaBanco>,
}

/// Lê as definições habilitadas do mapa e os hashes de todos os templates de NPC.
pub(super) async fn npcs_do_mapa(
    pool: &PgPool,
    map_id: i16,
) -> Result<ConteudoNpcBanco, StoreError> {
    let linhas = sqlx::query(
        "SELECT id, template_name, display_name, enabled, map_id, pos_x, pos_y, route_type,\n                merchant, generator_index\n           FROM content.npc_definition\n          WHERE enabled AND map_id = $1\n          ORDER BY id",
    )
    .bind(map_id)
    .fetch_all(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let mut definicoes = Vec::with_capacity(linhas.len());
    for linha in linhas {
        definicoes.push(DefinicaoNpcBanco {
            id: linha.try_get("id").map_err(|e| map_erro_sql(&e))?,
            template_name: linha
                .try_get("template_name")
                .map_err(|e| map_erro_sql(&e))?,
            display_name: linha
                .try_get("display_name")
                .map_err(|e| map_erro_sql(&e))?,
            enabled: linha.try_get("enabled").map_err(|e| map_erro_sql(&e))?,
            map_id: linha.try_get("map_id").map_err(|e| map_erro_sql(&e))?,
            pos_x: linha.try_get("pos_x").map_err(|e| map_erro_sql(&e))?,
            pos_y: linha.try_get("pos_y").map_err(|e| map_erro_sql(&e))?,
            route_type: linha.try_get("route_type").map_err(|e| map_erro_sql(&e))?,
            merchant: linha.try_get("merchant").map_err(|e| map_erro_sql(&e))?,
            generator_index: linha
                .try_get("generator_index")
                .map_err(|e| map_erro_sql(&e))?,
        });
    }
    let templates = sqlx::query(
        "SELECT template_name, sha256 FROM content.npc_template ORDER BY template_name",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let mut hashes = Vec::with_capacity(templates.len());
    for linha in templates {
        hashes.push(TemplateNpcBanco {
            template_name: linha
                .try_get("template_name")
                .map_err(|e| map_erro_sql(&e))?,
            sha256: linha.try_get("sha256").map_err(|e| map_erro_sql(&e))?,
        });
    }
    let lojas = sqlx::query(
        "SELECT s.npc_id, s.slot, s.item_index,\n                s.eff1, s.effv1, s.eff2, s.effv2, s.eff3, s.effv3, s.quantity\n           FROM content.npc_shop_item s\n           JOIN content.npc_definition d ON d.id = s.npc_id\n          WHERE d.enabled AND d.map_id = $1\n          ORDER BY s.npc_id, s.slot",
    )
    .bind(map_id)
    .fetch_all(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let mut itens_de_loja = Vec::with_capacity(lojas.len());
    for linha in lojas {
        let coluna = |nome: &str| linha.try_get::<i16, _>(nome).map_err(|e| map_erro_sql(&e));
        itens_de_loja.push(ItemLojaBanco {
            npc_id: linha.try_get("npc_id").map_err(|e| map_erro_sql(&e))?,
            slot: coluna("slot")?,
            item_index: linha.try_get("item_index").map_err(|e| map_erro_sql(&e))?,
            efeitos: [
                [coluna("eff1")?, coluna("effv1")?],
                [coluna("eff2")?, coluna("effv2")?],
                [coluna("eff3")?, coluna("effv3")?],
            ],
            quantity: coluna("quantity")?,
        });
    }
    Ok(ConteudoNpcBanco {
        definicoes,
        templates: hashes,
        lojas: itens_de_loja,
    })
}

/// Lê o catálogo habilitado e o override global de preço por item.
///
/// `game.item_price` tem PK `(item_index, npc_id)` e ainda não define precedência
/// entre linhas do mesmo item; até a migração `0041`, a linha de `updated_at`
/// mais recente (desempate por `npc_id`) vale como override global (`H`).
pub(super) async fn catalogo_de_loja(pool: &PgPool) -> Result<Vec<ItemCatalogoBanco>, StoreError> {
    let linhas = sqlx::query(
        "SELECT c.item_index, c.base_price,\n                p.buy_price AS compra_override, p.sell_price AS venda_override,\n                ('ef_volatile' = ANY(c.effect_names)) AS volatil, c.grade\n           FROM content.item_catalog c\n           LEFT JOIN (\n               SELECT DISTINCT ON (item_index) item_index, buy_price, sell_price\n                 FROM game.item_price\n                ORDER BY item_index, updated_at DESC, npc_id\n           ) p ON p.item_index = c.item_index\n          WHERE c.enabled\n          ORDER BY c.item_index",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let mut catalogo = Vec::with_capacity(linhas.len());
    for linha in linhas {
        catalogo.push(ItemCatalogoBanco {
            item_index: linha.try_get("item_index").map_err(|e| map_erro_sql(&e))?,
            base_price: linha.try_get("base_price").map_err(|e| map_erro_sql(&e))?,
            compra_override: linha
                .try_get("compra_override")
                .map_err(|e| map_erro_sql(&e))?,
            venda_override: linha
                .try_get("venda_override")
                .map_err(|e| map_erro_sql(&e))?,
            volatil: linha.try_get("volatil").map_err(|e| map_erro_sql(&e))?,
            grade: linha.try_get("grade").map_err(|e| map_erro_sql(&e))?,
        });
    }
    Ok(catalogo)
}

/// Lê as skills habilitadas de `content.skill_catalog` para o cálculo do ataque.
pub(super) async fn catalogo_de_skills(
    pool: &PgPool,
) -> Result<Vec<SkillCatalogoBanco>, StoreError> {
    let linhas = sqlx::query(
        "SELECT skill_index, mana_spent, instance_type, instance_value, affect_value,\n                passive, max_target, range_tiles, aggressive, target_type, party\n           FROM content.skill_catalog\n          WHERE enabled\n          ORDER BY skill_index",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| map_erro_sql(&e))?;
    let mut skills = Vec::with_capacity(linhas.len());
    for linha in linhas {
        let campo = |nome: &str| linha.try_get::<i16, _>(nome).map_err(|e| map_erro_sql(&e));
        skills.push(SkillCatalogoBanco {
            skill_index: campo("skill_index")?,
            mana_spent: campo("mana_spent")?,
            instance_type: campo("instance_type")?,
            instance_value: campo("instance_value")?,
            affect_value: campo("affect_value")?,
            passive: linha.try_get("passive").map_err(|e| map_erro_sql(&e))?,
            max_target: campo("max_target")?,
            range_tiles: campo("range_tiles")?,
            aggressive: linha.try_get("aggressive").map_err(|e| map_erro_sql(&e))?,
            target_type: campo("target_type")?,
            party: linha.try_get("party").map_err(|e| map_erro_sql(&e))?,
        });
    }
    Ok(skills)
}
