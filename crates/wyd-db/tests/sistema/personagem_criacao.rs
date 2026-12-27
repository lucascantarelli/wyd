//! Criação e exclusão de personagem no adaptador PostgreSQL (`AdaptadorCore`).
//!
//! Prova a transação de criação com todos os satélites, o `BaseMob` integral
//! (ouros, scores, especiais, atalhos, posição/recall), o inventário inicial
//! completo com quantidades e kill mark, a leitura pela listagem da seleção e
//! o soft-delete com liberação da sessão viva.

use sqlx::{PgPool, Row};
use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};
use wyd_db::adaptador::postgres::core_repository::{
    AdaptadorCore, PersonagemItemNovo, PersonagemNovo,
};
use wyd_db::pool::Pool;

use crate::factory::{self, Chave, Limpeza};
use crate::pg::{dsn_sqlx, pool_sqlx};

fn executar<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime multi-thread")
        .block_on(future)
}

fn conta_id(valor: i64) -> AccountId {
    AccountId::novo(u64::try_from(valor).expect("conta positiva"))
}

fn item(slot: i16, item_index: i32, qty: i32) -> PersonagemItemNovo {
    PersonagemItemNovo {
        slot,
        item_index,
        qty,
    }
}

struct ClasseInicial {
    codigo: i16,
    face: i32,
    hp_max: i32,
    mp_max: i32,
    atributos: [i16; 4],
    equipamento: [i32; 6],
}

const CLASSES_INICIAIS: [ClasseInicial; 4] = [
    ClasseInicial {
        codigo: 0,
        face: 1,
        hp_max: 83,
        mp_max: 46,
        atributos: [8, 4, 7, 6],
        equipamento: [1103, 1115, 1127, 1139, 1151, 861],
    },
    ClasseInicial {
        codigo: 1,
        face: 11,
        hp_max: 61,
        mp_max: 68,
        atributos: [5, 8, 5, 5],
        equipamento: [1251, 1265, 1277, 1289, 1301, 816],
    },
    ClasseInicial {
        codigo: 2,
        face: 21,
        hp_max: 71,
        mp_max: 57,
        atributos: [6, 6, 9, 5],
        equipamento: [1403, 1406, 1409, 1412, 1415, 861],
    },
    ClasseInicial {
        codigo: 3,
        face: 31,
        hp_max: 77,
        mp_max: 61,
        atributos: [8, 9, 13, 6],
        equipamento: [1553, 1556, 1559, 1562, 1565, 816],
    },
];

fn itens_da_classe(caso: &ClasseInicial) -> Vec<(i16, i32, i32)> {
    let mut itens = Vec::with_capacity(12);
    itens.push((0, caso.face, 1));
    for (indice, item_index) in caso.equipamento.iter().enumerate() {
        let slot = i16::try_from(indice + 1).expect("slot do equipamento");
        itens.push((slot, *item_index, 1));
    }
    itens.extend([
        (16, 401, 120),
        (17, 406, 120),
        (18, 4130, 1),
        (19, 4144, 1),
        (79, 547, 1),
    ]);
    itens
}

fn personagem_da_classe(nome: &str, caso: &ClasseInicial) -> PersonagemNovo {
    PersonagemNovo {
        slot: 2,
        nome: nome.to_owned(),
        classe: caso.codigo,
        hp_max: caso.hp_max,
        mp_max: caso.mp_max,
        forca: caso.atributos[0],
        inteligencia: caso.atributos[1],
        destreza: caso.atributos[2],
        constituicao: caso.atributos[3],
        coin: 5_000_000,
        magic: 0,
        learned_skill_mask: 0,
        score_bonus: 0,
        special_bonus: 0,
        skill_bonus: 0,
        critical: 255,
        save_mana: 255,
        recall_x: 2096,
        recall_y: 2096,
        pos_x: 2096,
        pos_y: 2096,
        regen_hp: 0,
        regen_mp: 0,
        resist: [-11; 4],
        ac: 4,
        damage: 5,
        attack_run: 82,
        direction: 204,
        chaos_rate: 75,
        special: [0; 4],
        short_skill: [255; 4],
        itens: itens_da_classe(caso)
            .into_iter()
            .map(|(slot, item_index, qty)| item(slot, item_index, qty))
            .collect(),
    }
}

fn huntress(nome: &str) -> PersonagemNovo {
    personagem_da_classe(nome, &CLASSES_INICIAIS[3])
}

async fn conferir_base_mob(pool: &PgPool, conta: i64, nome: &str, caso: &ClasseInicial) -> i64 {
    let linha = sqlx::query(
        "SELECT id, class, level, exp, name_fold, coin, magic, learned_skill_mask,\n\
                score_bonus, special_bonus, skill_bonus, critical, save_mana,\n\
                recall_x, recall_y, pos_x, pos_y\n\
           FROM game.character WHERE account_id = $1 AND deleted_at IS NULL",
    )
    .bind(conta)
    .fetch_one(pool)
    .await
    .expect("linha do personagem");
    let personagem: i64 = linha.get("id");
    assert_eq!(linha.get::<i16, _>("class"), caso.codigo);
    assert_eq!(linha.get::<i32, _>("level"), 1);
    assert_eq!(linha.get::<i64, _>("exp"), 0);
    assert_eq!(linha.get::<String, _>("name_fold"), nome.to_lowercase());
    assert_eq!(linha.get::<i64, _>("coin"), 5_000_000);
    assert_eq!(linha.get::<i32, _>("magic"), 0);
    assert_eq!(linha.get::<i64, _>("learned_skill_mask"), 0);
    assert_eq!(linha.get::<i32, _>("score_bonus"), 0);
    assert_eq!(linha.get::<i32, _>("special_bonus"), 0);
    assert_eq!(linha.get::<i32, _>("skill_bonus"), 0);
    assert_eq!(linha.get::<i16, _>("critical"), 255);
    assert_eq!(linha.get::<i16, _>("save_mana"), 255);
    assert_eq!(linha.get::<i16, _>("recall_x"), 2096);
    assert_eq!(linha.get::<i16, _>("recall_y"), 2096);
    assert_eq!(linha.get::<i16, _>("pos_x"), 2096);
    assert_eq!(linha.get::<i16, _>("pos_y"), 2096);

    let status = sqlx::query(
        "SELECT hp, mp, hp_max, mp_max, regen_hp, regen_mp,\n\
                resist_fire, resist_ice, resist_thunder, resist_magic\n\
           FROM game.character_status WHERE character_id = $1",
    )
    .bind(personagem)
    .fetch_one(pool)
    .await
    .expect("status");
    assert_eq!(status.get::<i32, _>("hp"), caso.hp_max);
    assert_eq!(status.get::<i32, _>("mp"), caso.mp_max);
    assert_eq!(status.get::<i32, _>("hp_max"), caso.hp_max);
    assert_eq!(status.get::<i32, _>("mp_max"), caso.mp_max);
    for coluna in [
        "regen_hp",
        "regen_mp",
        "resist_fire",
        "resist_ice",
        "resist_thunder",
        "resist_magic",
    ] {
        let esperado = if coluna.starts_with("resist") { -11 } else { 0 };
        assert_eq!(status.get::<i16, _>(coluna), esperado, "{coluna}");
    }

    let scores = sqlx::query(
        "SELECT base_ac, base_damage, base_attack_run, base_direction, base_chaos_rate,\n\
                base_str, base_int, base_dex, base_con, current_ac, current_damage,\n\
                current_attack_run, current_direction, current_chaos_rate, current_str,\n\
                current_int, current_dex, current_con\n\
           FROM game.character_scores WHERE character_id = $1",
    )
    .bind(personagem)
    .fetch_one(pool)
    .await
    .expect("scores");
    for prefixo in ["base", "current"] {
        assert_eq!(scores.get::<i32, _>(format!("{prefixo}_ac").as_str()), 4);
        assert_eq!(
            scores.get::<i32, _>(format!("{prefixo}_damage").as_str()),
            5
        );
        assert_eq!(
            scores.get::<i16, _>(format!("{prefixo}_attack_run").as_str()),
            82
        );
        assert_eq!(
            scores.get::<i16, _>(format!("{prefixo}_direction").as_str()),
            204
        );
        assert_eq!(
            scores.get::<i16, _>(format!("{prefixo}_chaos_rate").as_str()),
            75
        );
        for (sufixo, valor) in ["str", "int", "dex", "con"].iter().zip(caso.atributos) {
            assert_eq!(
                scores.get::<i16, _>(format!("{prefixo}_{sufixo}").as_str()),
                valor
            );
        }
    }

    let especial = sqlx::query(
        "SELECT special_1, special_2, special_3, special_4\n\
           FROM game.character_special WHERE character_id = $1",
    )
    .bind(personagem)
    .fetch_one(pool)
    .await
    .expect("special");
    for coluna in ["special_1", "special_2", "special_3", "special_4"] {
        assert_eq!(especial.get::<i32, _>(coluna), 0);
    }

    let atalhos = sqlx::query(
        "SELECT slot_1, slot_2, slot_3, slot_4\n\
           FROM game.character_short_skill WHERE character_id = $1",
    )
    .bind(personagem)
    .fetch_one(pool)
    .await
    .expect("short skill");
    for coluna in ["slot_1", "slot_2", "slot_3", "slot_4"] {
        assert_eq!(atalhos.get::<i16, _>(coluna), 255);
    }

    let itens: Vec<(i16, i32, i32)> = sqlx::query_as(
        "SELECT slot, item_index, qty FROM game.character_item\n\
          WHERE character_id = $1 ORDER BY slot",
    )
    .bind(personagem)
    .fetch_all(pool)
    .await
    .expect("itens");
    assert_eq!(itens, itens_da_classe(caso));
    personagem
}

#[test]
fn listar_sem_linha_de_atalhos_usa_slot_vazio_255() {
    let mut limpeza = Limpeza::nova(dsn_sqlx());
    executar(async {
        let pool: PgPool = pool_sqlx().await;
        factory::versao_de_conteudo(&pool).await;
        let chave = Chave::nova();
        let pessoa = factory::pessoa(&pool, &chave, "member", &mut limpeza).await;
        let conta = factory::conta(&pool, &chave, pessoa, 1, &mut limpeza).await;
        let repo = AdaptadorCore::de(Pool::de(pool.clone()));
        let nome = chave.nome();
        let criados = repo
            .criar_personagem(conta_id(conta), &huntress(&nome))
            .expect("criar personagem");
        assert_eq!(criados[0].short_skill, [255; 4]);

        sqlx::query(
            "DELETE FROM game.character_short_skill ss\n\
             USING game.character c\n\
             WHERE ss.character_id = c.id AND c.account_id = $1 AND c.name = $2",
        )
        .bind(conta)
        .bind(&nome)
        .execute(&pool)
        .await
        .expect("remover linha de atalhos");

        let lista = repo
            .listar_personagens(conta_id(conta))
            .expect("listar sem atalhos");
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].short_skill, [255; 4]);
        repo.excluir_personagem(conta_id(conta), 2, &nome)
            .expect("excluir personagem");
    });
}

#[test]
fn criar_grava_basemob_inventario_e_excluir_libera_sessao_viva() {
    let mut limpeza = Limpeza::nova(dsn_sqlx());
    executar(async {
        let pool: PgPool = pool_sqlx().await;
        factory::versao_de_conteudo(&pool).await;
        let chave = Chave::nova();
        let pessoa = factory::pessoa(&pool, &chave, "member", &mut limpeza).await;
        let conta = factory::conta(&pool, &chave, pessoa, 1, &mut limpeza).await;
        let repo = AdaptadorCore::de(Pool::de(pool.clone()));
        let nome = chave.nome();
        let novo = huntress(&nome);
        let criados = repo
            .criar_personagem(conta_id(conta), &novo)
            .expect("criar personagem");
        assert_eq!(criados.len(), 1);

        let lista = repo
            .listar_personagens(conta_id(conta))
            .expect("listar personagens");
        assert_eq!(lista.len(), 1);
        let salvo = &lista[0];
        assert_eq!(salvo.name, nome);
        assert_eq!(salvo.slot, 2);
        assert_eq!(salvo.class, 3);
        assert_eq!(salvo.level, 1);
        assert_eq!((salvo.hp, salvo.mp), (77, 61));
        assert_eq!((salvo.hp_max, salvo.mp_max), (77, 61));
        assert_eq!(salvo.coin, 5_000_000);
        assert_eq!(
            (salvo.pos_x, salvo.pos_y, salvo.recall_x, salvo.recall_y),
            (2096, 2096, 2096, 2096)
        );
        assert_eq!(salvo.posicao_inicial(), Ponto::novo(2096, 2096));
        assert_eq!(
            salvo.last_city, None,
            "personagem novo nasce sem última cidade"
        );
        assert_eq!((salvo.critical, salvo.save_mana), (255, 255));
        assert_eq!(salvo.resist, [-11; 4]);
        assert_eq!(salvo.short_skill, [255; 4]);
        assert_eq!(salvo.special, [0; 4]);
        assert_eq!(salvo.learned_skill_mask, 0);
        assert_eq!(salvo.magic, 0);
        for score in [&salvo.base_score, &salvo.current_score] {
            assert_eq!((score.ac, score.damage), (4, 5));
            assert_eq!((score.attack_run, score.direction), (82, 204));
            assert_eq!(score.chaos_rate, 75);
            assert_eq!((score.max_hp, score.max_mp), (77, 61));
            assert_eq!(
                (
                    score.strength,
                    score.intelligence,
                    score.dexterity,
                    score.constitution
                ),
                (8, 9, 13, 6)
            );
        }
        let equip: Vec<i16> = salvo.equip.iter().map(|item| item.index).collect();
        assert_eq!(
            equip,
            vec![31, 1553, 1556, 1559, 1562, 1565, 816, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!((salvo.carry[0].index, salvo.carry[0].qty), (401, 120));
        assert_eq!((salvo.carry[1].index, salvo.carry[1].qty), (406, 120));
        assert_eq!((salvo.carry[2].index, salvo.carry[2].qty), (4130, 1));
        assert_eq!((salvo.carry[3].index, salvo.carry[3].qty), (4144, 1));
        assert_eq!((salvo.carry[63].index, salvo.carry[63].qty), (547, 1));
        assert_eq!(salvo.carry[4].index, 0);

        let personagem = conferir_base_mob(&pool, conta, &nome, &CLASSES_INICIAIS[3]).await;

        let mut quebrado = huntress(&Chave::nova().nome());
        quebrado.slot = 1;
        quebrado.itens = vec![item(0, 31, 1), item(0, 1553, 1)];
        let erro = repo
            .criar_personagem(conta_id(conta), &quebrado)
            .expect_err("item duplicado deve falhar");
        assert!(
            matches!(
                erro,
                StoreError::InvariantViolation(InvariantViolation::Other)
            ),
            "{erro:?}"
        );
        let vivos: i64 =
            sqlx::query_scalar("SELECT count(*)::bigint FROM game.character WHERE account_id = $1")
                .bind(conta)
                .fetch_one(&pool)
                .await
                .expect("contagem de personagens");
        assert_eq!(vivos, 1, "rollback não deixa personagem parcial");
        let parciais: i64 = sqlx::query_scalar(
            "SELECT (SELECT count(*) FROM game.character_status s JOIN game.character c ON c.id = s.character_id WHERE c.account_id = $1)\n\
                    + (SELECT count(*) FROM game.character_scores s JOIN game.character c ON c.id = s.character_id WHERE c.account_id = $1)\n\
                    + (SELECT count(*) FROM game.character_special s JOIN game.character c ON c.id = s.character_id WHERE c.account_id = $1)\n\
                    + (SELECT count(*) FROM game.character_short_skill s JOIN game.character c ON c.id = s.character_id WHERE c.account_id = $1)\n\
                    + (SELECT count(*) FROM game.character_item i JOIN game.character c ON c.id = i.character_id WHERE c.account_id = $1)",
        )
        .bind(conta)
        .fetch_one(&pool)
        .await
        .expect("contagem de satélites");
        assert_eq!(
            parciais,
            4 + i64::try_from(novo.itens.len()).expect("itens"),
            "rollback não deixa satélites parciais"
        );

        let mut mesma_vaga = huntress(&Chave::nova().nome());
        mesma_vaga.slot = 2;
        let colisao_vaga = repo
            .criar_personagem(conta_id(conta), &mesma_vaga)
            .expect_err("vaga ocupada deve falhar");
        assert_eq!(
            colisao_vaga,
            StoreError::InvariantViolation(InvariantViolation::CharacterSlotTaken)
        );

        let mut mesmo_nome = huntress(&nome);
        mesmo_nome.slot = 1;
        let colisao_nome = repo
            .criar_personagem(conta_id(conta), &mesmo_nome)
            .expect_err("nome ocupado deve falhar");
        assert_eq!(
            colisao_nome,
            StoreError::InvariantViolation(InvariantViolation::CharacterNameTaken)
        );

        let sessao = factory::sessao(&pool, conta, Some(personagem), false, &mut limpeza).await;
        let restantes = repo
            .excluir_personagem(conta_id(conta), 2, &nome.to_uppercase())
            .expect("excluir personagem");
        assert!(restantes.is_empty());
        assert!(repo
            .listar_personagens(conta_id(conta))
            .expect("lista vazia")
            .is_empty());
        let excluido: bool =
            sqlx::query_scalar("SELECT deleted_at IS NOT NULL FROM game.character WHERE id = $1")
                .bind(personagem)
                .fetch_one(&pool)
                .await
                .expect("soft-delete");
        assert!(excluido, "exclusão é soft-delete");
        let (motivo, liberada): (Option<String>, bool) = sqlx::query_as(
            "SELECT released_reason::text, released_at IS NOT NULL FROM game.session WHERE id = $1",
        )
        .bind(sessao)
        .fetch_one(&pool)
        .await
        .expect("sessão");
        assert_eq!(motivo.as_deref(), Some("character_deleted"));
        assert!(liberada);
        assert_eq!(
            repo.excluir_personagem(conta_id(conta), 2, &nome),
            Err(StoreError::NotFound),
            "segunda exclusão não encontra o vivo"
        );
    });
}

#[test]
fn criar_persiste_ficha_inicial_das_quatro_classes() {
    let mut limpeza = Limpeza::nova(dsn_sqlx());
    executar(async {
        let pool: PgPool = pool_sqlx().await;
        factory::versao_de_conteudo(&pool).await;
        let repo = AdaptadorCore::de(Pool::de(pool.clone()));
        for caso in &CLASSES_INICIAIS {
            let chave = Chave::nova();
            let pessoa = factory::pessoa(&pool, &chave, "member", &mut limpeza).await;
            let conta = factory::conta(&pool, &chave, pessoa, 1, &mut limpeza).await;
            let nome = chave.nome();
            let criados = repo
                .criar_personagem(conta_id(conta), &personagem_da_classe(&nome, caso))
                .expect("criar personagem da classe");
            assert_eq!(criados.len(), 1, "classe {}", caso.codigo);
            let salvo = &criados[0];
            assert_eq!(salvo.class, caso.codigo, "classe");
            assert_eq!(salvo.level, 1, "classe {} level", caso.codigo);
            assert_eq!(salvo.exp, 0, "classe {} exp", caso.codigo);
            assert_eq!(
                (salvo.hp, salvo.mp, salvo.hp_max, salvo.mp_max),
                (caso.hp_max, caso.mp_max, caso.hp_max, caso.mp_max),
                "classe {} status",
                caso.codigo
            );
            assert_eq!(salvo.coin, 5_000_000, "classe {} ouro", caso.codigo);
            for score in [&salvo.base_score, &salvo.current_score] {
                assert_eq!(score.ac, 4, "classe {} defesa", caso.codigo);
                assert_eq!(score.damage, 5, "classe {} dano", caso.codigo);
                assert_eq!(
                    (score.max_hp, score.max_mp),
                    (caso.hp_max, caso.mp_max),
                    "classe {} score hp/mp",
                    caso.codigo
                );
                assert_eq!(
                    (
                        score.strength,
                        score.intelligence,
                        score.dexterity,
                        score.constitution
                    ),
                    (
                        caso.atributos[0],
                        caso.atributos[1],
                        caso.atributos[2],
                        caso.atributos[3]
                    ),
                    "classe {} atributos",
                    caso.codigo
                );
            }
            let equip: Vec<i16> = salvo.equip[..7].iter().map(|item| item.index).collect();
            let mut equip_esperado = vec![i16::try_from(caso.face).expect("face")];
            equip_esperado.extend(
                caso.equipamento
                    .iter()
                    .map(|indice| i16::try_from(*indice).expect("equipamento")),
            );
            assert_eq!(equip, equip_esperado, "classe {} equipamento", caso.codigo);
            assert!(
                salvo.equip[7..].iter().all(|item| item.index == 0),
                "classe {} equipamento vazio",
                caso.codigo
            );
            assert_eq!(
                (
                    salvo.carry[0].index,
                    salvo.carry[0].qty,
                    salvo.carry[1].index,
                    salvo.carry[1].qty
                ),
                (401, 120, 406, 120),
                "classe {} poções",
                caso.codigo
            );
            assert_eq!(
                (
                    salvo.carry[2].index,
                    salvo.carry[2].qty,
                    salvo.carry[3].index,
                    salvo.carry[3].qty
                ),
                (4130, 1, 4144, 1),
                "classe {} consumíveis",
                caso.codigo
            );
            assert_eq!(
                (salvo.carry[63].index, salvo.carry[63].qty),
                (547, 1),
                "classe {} kill mark",
                caso.codigo
            );
            assert!(
                salvo.carry[4..63].iter().all(|item| item.index == 0),
                "classe {} mochila vazia",
                caso.codigo
            );
            conferir_base_mob(&pool, conta, &nome, caso).await;
        }
    });
}
