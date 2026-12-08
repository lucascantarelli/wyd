//! Seeds de conteúdo — as linhas que os seis arquivos `_seed_` gravam, provadas por consulta.
//!
//! Roda dentro do alvo `sistema_pg`, contra a base que o job migra antes
//! (`apply-series.sh` aplica os 36 `up`). A prova é por **linha**, não por `exit 0` do aplicador:
//! seed ausente, metade aplicada ou `content_version` errada reprovam aqui e no job.
//!
//! As contagens vêm de `plano-migrations.md` §4 (tabela "Declarada × Medida") e dos cabeçalhos dos
//! seis arquivos, que nomeiam cada diferença em relação ao legado: 3.220 itens catalogados com 59
//! efeitos (55 do vocabulário + 4 códigos de gema), 154 skills, 1.983 templates (8 aliases de blob),
//! 6.100 NPCs do snapshot + 11 do Campo de Treinamento, 6.704 slots de loja, 159 `level_item` (item
//! 3751 vazio no cliente), 52 regiões, 49 itens de chão **omitidos** por falta de mapa na origem,
//! 15 passos de refino, 4 gemas, 36 SANC, 36 combinações, 52 regras de acessório (15 sem item de
//! bônus provado) e a cadeia de 1 quest com 4 passos e 3 recompensas.

use super::valor;

/// `SELECT count(*)` de uma tabela de conteúdo, como número.
fn contar(tabela: &str) -> i64 {
    valor(&format!("SELECT count(*) FROM content.{tabela}"))
        .parse()
        .unwrap_or_else(|erro| panic!("count de {tabela} não é inteiro: {erro}"))
}

/// Confere a contagem e nomeia a seed dona da tabela quando divergir.
fn conferir(seed: &str, tabela: &str, esperado: i64) {
    assert_eq!(
        contar(tabela),
        esperado,
        "{seed}: content.{tabela} deveria ter {esperado} linha(s); a seed está incompleta, ausente ou sobrou linha"
    );
}

#[test]
fn taxonomia_item_e_skill_tem_as_linhas_de_lookup_e_catalogo() {
    // 0016_seed_taxonomy
    conferir("0016", "game_system", 20);
    conferir("0016", "game_class", 6);
    conferir("0016", "skill_lineage", 13);
    conferir("0016", "item_kind", 16);

    // 0017_seed_item_catalog: 55 `EF_*` + 4 códigos de gema de 0023, e o catálogo inteiro.
    conferir("0017", "item_effect", 59);
    conferir("0017", "item_catalog", 3220);

    // 0018_seed_skill_catalog: 151 skills + 3 Kersef.
    conferir("0018", "skill_catalog", 154);
}

#[test]
fn mundo_tem_templates_npcs_lojas_niveis_e_regioes() {
    // 0020_seed_world: o cabeçalho nomeia as exclusões; a linha existe só onde foi provada.
    conferir("0020", "npc_template", 1983);
    conferir("0020", "npc_definition", 6111);
    conferir("0020", "npc_shop_item", 6704);
    conferir("0020", "level_item", 159);
    conferir("0020", "region", 52);
    // As 49 linhas de `world_item_seed` ficam fora porque a origem não tem mapa (`0020` §cabeçalho).
    conferir("0020", "world_item_seed", 0);
    conferir("0020", "npc_shop_item", 6704);
}

#[test]
fn regras_tem_refino_gemas_sanc_composicao_e_acessorio() {
    conferir("0023", "refine_rate", 15);
    conferir("0023", "refine_gem_effect", 4);
    conferir("0023", "sanc_rate", 36);
    conferir("0023", "combine_value", 36);
    conferir("0023", "accessory_refine_rule", 52);
}

#[test]
fn quests_eventos_e_arenas_do_campo_existem() {
    conferir("0027", "quest", 1);
    conferir("0027", "quest_step", 4);
    conferir("0027", "quest_reward", 3);
    conferir("0027", "world_event", 3);
    conferir("0027", "event_schedule", 3);
    conferir("0027", "arena", 2);
    // Os 11 NPCs do Campo têm ids próprios, fora do snapshot de 6.100 de 0020.
    assert_eq!(
        valor("SELECT count(*) FROM content.npc_definition WHERE id BETWEEN 6301 AND 6311"),
        "11",
        "0027: os 11 NPCs do Campo de Treinamento precisam estar gravados"
    );
}

#[test]
fn vocabulario_e_linhas_reais_nao_so_contagem() {
    // Linha de lookup e linha de catálogo, lidas por chave: uma seed truncada que ainda contasse
    // certo não passa aqui.
    assert_eq!(
        valor("SELECT name FROM content.game_system WHERE slug = 'armazem'"),
        "Armazém"
    );
    assert_eq!(
        valor("SELECT name FROM content.item_catalog WHERE item_index = 1"),
        "TransKnight"
    );
    assert_eq!(
        valor("SELECT name FROM content.skill_catalog WHERE skill_index = 1"),
        "Toque_Sagrado"
    );
    assert_eq!(
        valor("SELECT count(*) FROM content.content_source"),
        "12",
        "0016/0017/0018/0020/0023: a proveniência dos datasets acompanha as seeds"
    );
    assert_eq!(
        valor("SELECT name FROM content.quest WHERE code = 'campo_de_treinamento'"),
        "Campo de Treinamento"
    );
    assert_eq!(
        valor("SELECT code FROM content.arena ORDER BY code"),
        "arena_real\nbattle_royale",
        "0027: as duas arenas medidas"
    );
}

#[test]
fn content_version_sela_a_serie() {
    assert_eq!(
        valor("SELECT count(*) FROM content.content_version"),
        "1",
        "0016/0027: `content_version` tem linha única"
    );
    assert_eq!(
        valor("SELECT version FROM content.content_version"),
        "7",
        "0027: a série de seeds fecha `content_version` em 7 (plano §4)"
    );
    assert_eq!(
        valor("SELECT note FROM content.content_version"),
        "seeds 0016, 0017, 0018, 0020, 0023 e 0027 aplicados",
        "0027: a nota nomeia quais seeds fecharam a versão"
    );
}
