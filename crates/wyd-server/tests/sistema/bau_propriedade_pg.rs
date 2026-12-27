#![cfg(feature = "pg")]

//! Propriedades de baú e comércio contra PostgreSQL 17 real (`--features pg`).
//!
//! Gera sequências pseudoaleatórias determinísticas de comandos de baú
//! (`MoedaDoBau`, `MovimentoDoBau`) e comércio (`TrocaDePersonagem`, compra e
//! venda) e confere, a cada passo, que moeda, itens e `game.character.version`
//! não perdem nem duplicam valor. Parte dos comandos usa expectativa obsoleta
//! para forçar `VersionConflict` sem alterar estado nem versão.
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` o teste retorna sem rodar.

use std::collections::{BTreeMap, BTreeSet};

use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::porta::core_repository::StoreError;
use wyd_server::adaptador::saida::postgres::SessaoPostgres;
use wyd_server::porta::bau::{LocalDeItem, MoedaDoBau, MovimentoDoBau};
use wyd_server::porta::repositorio_sessao::{RepositorioSessao, TrocaDePersonagem};

use super::login_comum::{abrir_pool, runtime, url_setup, url_wyd_game};
use super::sessao_pg::{limpar, semear, Cenario};

type LinhaItem = (i16, i32, i32, i16, bool, i16, i16, i32);

const SEMENTES: [u64; 3] = [0x5eed_0001, 0x5eed_0002, 0x5eed_0003];
const PASSOS: usize = 30;
const LIMITE_MOEDA: i64 = 2_000_000_000;
const MOEDA_PERSONAGEM: i64 = 1_000_000;
const MOEDA_BAU: i64 = 500_000;
const SLOTS_ITEM: [LocalDeItem; 8] = [
    LocalDeItem::Equipamento { slot: 0 },
    LocalDeItem::Equipamento { slot: 1 },
    LocalDeItem::Equipamento { slot: 2 },
    LocalDeItem::Mochila { slot: 0 },
    LocalDeItem::Mochila { slot: 1 },
    LocalDeItem::Mochila { slot: 3 },
    LocalDeItem::Bau { slot: 2 },
    LocalDeItem::Bau { slot: 7 },
];
const SLOTS_COMERCIO: [u8; 8] = [0, 1, 2, 16, 17, 18, 19, 20];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Estado {
    moeda_personagem: i64,
    moeda_bau: i64,
    versao: i64,
    itens: BTreeMap<(u8, u8), ItemResumo>,
}

#[derive(Debug)]
enum Comando {
    Moeda(MoedaDoBau),
    Item(MovimentoDoBau),
    Comercio(TrocaDePersonagem),
}

struct Sorteio(u64);

impl Sorteio {
    fn novo(semente: u64) -> Self {
        Self(semente.max(1))
    }

    fn proximo(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn ate(&mut self, limite: u64) -> u64 {
        if limite == 0 {
            0
        } else {
            self.proximo() % limite
        }
    }

    fn chance(&mut self, por_cento: u64) -> bool {
        self.ate(100) < por_cento
    }

    fn intervalo(&mut self, minimo: i64, maximo: i64) -> i64 {
        minimo + self.ate((maximo - minimo + 1) as u64) as i64
    }
}

fn item(
    index: i16,
    qty: i32,
    refine: u8,
    ancient: bool,
    gem_effect: u8,
    gem_value: u8,
    flags: i32,
) -> ItemResumo {
    ItemResumo {
        index,
        qty,
        refine,
        ancient,
        gem_effect,
        gem_value,
        flags,
    }
}

fn sentinela() -> ItemResumo {
    item(9999, 1, 0, false, 0, 0, 0)
}

fn chave_local(local: LocalDeItem) -> (u8, u8) {
    match local {
        LocalDeItem::Equipamento { slot } => (0, slot),
        LocalDeItem::Mochila { slot } => (1, slot),
        LocalDeItem::Bau { slot } => (2, slot),
    }
}

fn chave_slot_comercio(slot: u8) -> (u8, u8) {
    if slot <= 15 {
        (0, slot)
    } else {
        (1, slot - 16)
    }
}

fn item_da_linha(linha: LinhaItem) -> ItemResumo {
    let (_, index, qty, refine, ancient, gem_effect, gem_value, flags) = linha;
    ItemResumo {
        index: i16::try_from(index).expect("item_index cabe em i16"),
        qty,
        refine: u8::try_from(refine).expect("refine cabe em u8"),
        ancient,
        gem_effect: u8::try_from(gem_effect).expect("gem_effect cabe em u8"),
        gem_value: u8::try_from(gem_value).expect("gem_value cabe em u8"),
        flags,
    }
}

async fn preparar_estado(pool: &sqlx::PgPool, cenario: &Cenario) {
    sqlx::query("UPDATE game.character SET coin = $2, version = 0 WHERE id = $1")
        .bind(cenario.character_id)
        .bind(MOEDA_PERSONAGEM)
        .execute(pool)
        .await
        .expect("moeda/versão iniciais");
    sqlx::query("UPDATE game.account_wallet SET coin = $2 WHERE account_id = $1")
        .bind(cenario.account_id)
        .bind(MOEDA_BAU)
        .execute(pool)
        .await
        .expect("moeda inicial do baú");
    sqlx::query("DELETE FROM game.character_item WHERE character_id = $1")
        .bind(cenario.character_id)
        .execute(pool)
        .await
        .expect("limpar itens do personagem");
    sqlx::query("DELETE FROM game.vault_item WHERE account_id = $1")
        .bind(cenario.account_id)
        .execute(pool)
        .await
        .expect("limpar itens do baú");
    let iniciais = [
        (1i16, item(591, 2, 4, true, 1, 3, 7)),
        (16, item(2000, 1, 0, false, 0, 0, 0)),
        (19, item(400, 1, 15, true, 0, 0, 1)),
    ];
    for (slot, it) in iniciais {
        sqlx::query(
            "INSERT INTO game.character_item
                (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(cenario.character_id)
        .bind(slot)
        .bind(i32::from(it.index))
        .bind(it.qty)
        .bind(i16::from(it.refine))
        .bind(it.ancient)
        .bind(i16::from(it.gem_effect))
        .bind(i16::from(it.gem_value))
        .bind(it.flags)
        .execute(pool)
        .await
        .expect("item inicial do personagem");
    }
    let bau = [
        (2i16, item(1553, 5, 10, false, 2, 6, 9)),
        (7, item(31, 3, 0, false, 0, 0, 0)),
    ];
    for (slot, it) in bau {
        sqlx::query(
            "INSERT INTO game.vault_item
                (account_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(cenario.account_id)
        .bind(slot)
        .bind(i32::from(it.index))
        .bind(it.qty)
        .bind(i16::from(it.refine))
        .bind(it.ancient)
        .bind(i16::from(it.gem_effect))
        .bind(i16::from(it.gem_value))
        .bind(it.flags)
        .execute(pool)
        .await
        .expect("item inicial do baú");
    }
}

async fn ler_estado(pool: &sqlx::PgPool, cenario: &Cenario) -> Estado {
    let (moeda_personagem, versao): (i64, i64) =
        sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(pool)
            .await
            .expect("personagem");
    let moeda_bau: i64 =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1")
            .bind(cenario.account_id)
            .fetch_one(pool)
            .await
            .expect("carteira");
    let mut itens = BTreeMap::new();
    let linhas: Vec<LinhaItem> = sqlx::query_as(
        "SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.character_item WHERE character_id = $1 ORDER BY slot",
    )
    .bind(cenario.character_id)
    .fetch_all(pool)
    .await
    .expect("itens do personagem");
    for linha in linhas {
        let slot = linha.0;
        let chave = if slot <= 15 {
            (0u8, u8::try_from(slot).expect("slot equip"))
        } else {
            (1u8, u8::try_from(slot - 16).expect("slot mochila"))
        };
        itens.insert(chave, item_da_linha(linha));
    }
    let linhas: Vec<LinhaItem> = sqlx::query_as(
        "SELECT slot, item_index, qty, refine, ancient, gem_effect, gem_value, flags
           FROM game.vault_item WHERE account_id = $1 ORDER BY slot",
    )
    .bind(cenario.account_id)
    .fetch_all(pool)
    .await
    .expect("itens do baú");
    for linha in linhas {
        let slot = u8::try_from(linha.0).expect("slot baú");
        itens.insert((2, slot), item_da_linha(linha));
    }
    Estado {
        moeda_personagem,
        moeda_bau,
        versao,
        itens,
    }
}

fn deslocar(valor: i64) -> i64 {
    if valor < LIMITE_MOEDA {
        valor + 1
    } else {
        valor - 1
    }
}

fn novo_item(indice: &mut i16) -> ItemResumo {
    let index = *indice;
    *indice += 1;
    let com_gema = index % 3 == 0;
    item(
        index,
        1,
        if com_gema { 10 } else { 0 },
        com_gema,
        if com_gema { 1 } else { 0 },
        if com_gema { 2 } else { 0 },
        i32::from(index % 13),
    )
}

fn gerar_moeda(rng: &mut Sorteio, estado: &Estado) -> Option<Comando> {
    let depositar = rng.chance(50);
    let disponivel = if depositar {
        estado.moeda_personagem
    } else {
        estado.moeda_bau
    };
    if disponivel <= 0 {
        return None;
    }
    let valor = rng.intervalo(1, disponivel.min(400_000));
    let (p1, b1) = if depositar {
        (estado.moeda_personagem - valor, estado.moeda_bau + valor)
    } else {
        (estado.moeda_personagem + valor, estado.moeda_bau - valor)
    };
    if !(0..=LIMITE_MOEDA).contains(&p1) || !(0..=LIMITE_MOEDA).contains(&b1) {
        return None;
    }
    Some(Comando::Moeda(MoedaDoBau {
        moeda_personagem_esperada: estado.moeda_personagem,
        moeda_personagem_resultante: p1,
        moeda_bau_esperada: estado.moeda_bau,
        moeda_bau_resultante: b1,
    }))
}

fn gerar_item(rng: &mut Sorteio, estado: &Estado) -> Option<Comando> {
    let origem = SLOTS_ITEM[rng.ate(SLOTS_ITEM.len() as u64) as usize];
    let destino = SLOTS_ITEM[rng.ate(SLOTS_ITEM.len() as u64) as usize];
    if chave_local(origem) == chave_local(destino) {
        return None;
    }
    let o = estado.itens.get(&chave_local(origem)).copied();
    let d = estado.itens.get(&chave_local(destino)).copied();
    if o.is_none() && d.is_none() {
        return None;
    }
    Some(Comando::Item(MovimentoDoBau {
        origem,
        destino,
        origem_esperada: o,
        origem_resultante: d,
        destino_esperado: d,
        destino_resultante: o,
    }))
}

fn gerar_comercio(rng: &mut Sorteio, estado: &Estado, proximo_item: &mut i16) -> Option<Comando> {
    let comprar = rng.chance(50);
    let vazios: Vec<u8> = SLOTS_COMERCIO
        .iter()
        .copied()
        .filter(|slot| !estado.itens.contains_key(&chave_slot_comercio(*slot)))
        .collect();
    let ocupados: Vec<u8> = SLOTS_COMERCIO
        .iter()
        .copied()
        .filter(|slot| estado.itens.contains_key(&chave_slot_comercio(*slot)))
        .collect();
    if estado.moeda_personagem <= 0 {
        return None;
    }
    let preco = rng.intervalo(1, estado.moeda_personagem.min(100_000));
    if comprar {
        let slot = *vazios.get(rng.ate(vazios.len() as u64) as usize)?;
        let moeda_resultante = estado.moeda_personagem.checked_sub(preco)?;
        Some(Comando::Comercio(TrocaDePersonagem {
            moeda_esperada: estado.moeda_personagem,
            moeda_resultante,
            slot,
            item_esperado: None,
            item_resultante: Some(novo_item(proximo_item)),
        }))
    } else {
        let slot = *ocupados.get(rng.ate(ocupados.len() as u64) as usize)?;
        let moeda_resultante = estado.moeda_personagem.checked_add(preco)?;
        if moeda_resultante > LIMITE_MOEDA {
            return None;
        }
        let atual = *estado.itens.get(&chave_slot_comercio(slot))?;
        Some(Comando::Comercio(TrocaDePersonagem {
            moeda_esperada: estado.moeda_personagem,
            moeda_resultante,
            slot,
            item_esperado: Some(atual),
            item_resultante: None,
        }))
    }
}

fn tornar_obsoleto(rng: &mut Sorteio, estado: &Estado, comando: Comando) -> Option<Comando> {
    match comando {
        Comando::Moeda(moeda) => {
            let mut obsoleta = moeda;
            if rng.chance(50) {
                obsoleta.moeda_personagem_esperada = deslocar(estado.moeda_personagem);
            } else {
                obsoleta.moeda_bau_esperada = deslocar(estado.moeda_bau);
            }
            Some(Comando::Moeda(obsoleta))
        }
        Comando::Item(movimento) => {
            let mut obsoleta = movimento;
            if rng.chance(50) {
                obsoleta.origem_esperada = Some(sentinela());
            } else {
                obsoleta.destino_esperado = Some(sentinela());
            }
            Some(Comando::Item(obsoleta))
        }
        Comando::Comercio(mut troca) => {
            if rng.chance(50) {
                troca.moeda_esperada = deslocar(estado.moeda_personagem);
                return Some(Comando::Comercio(troca));
            }
            if troca.item_esperado.is_some() {
                troca.item_esperado = Some(sentinela());
                return Some(Comando::Comercio(troca));
            }
            let ocupado = SLOTS_COMERCIO
                .iter()
                .copied()
                .find(|slot| estado.itens.contains_key(&chave_slot_comercio(*slot)));
            troca.slot = ocupado?;
            Some(Comando::Comercio(troca))
        }
    }
}

fn gerar_comando(
    rng: &mut Sorteio,
    estado: &Estado,
    com_obsolescencia: bool,
    proximo_item: &mut i16,
) -> Option<(Comando, bool)> {
    for _ in 0..8 {
        let escolha = rng.ate(100);
        let comando = if escolha < 34 {
            gerar_moeda(rng, estado)
        } else if escolha < 67 {
            gerar_item(rng, estado)
        } else {
            gerar_comercio(rng, estado, proximo_item)
        };
        let Some(comando) = comando else {
            continue;
        };
        if com_obsolescencia && rng.chance(45) {
            if let Some(obsoleta) = tornar_obsoleto(rng, estado, comando) {
                return Some((obsoleta, true));
            }
        } else {
            return Some((comando, false));
        }
    }
    None
}

fn aplicar_esperado(mut estado: Estado, comando: &Comando) -> Estado {
    match comando {
        Comando::Moeda(moeda) => {
            estado.moeda_personagem = moeda.moeda_personagem_resultante;
            estado.moeda_bau = moeda.moeda_bau_resultante;
        }
        Comando::Item(movimento) => {
            estado.itens.remove(&chave_local(movimento.origem));
            estado.itens.remove(&chave_local(movimento.destino));
            if let Some(item) = movimento.origem_resultante {
                estado.itens.insert(chave_local(movimento.origem), item);
            }
            if let Some(item) = movimento.destino_resultante {
                estado.itens.insert(chave_local(movimento.destino), item);
            }
        }
        Comando::Comercio(troca) => {
            estado.moeda_personagem = troca.moeda_resultante;
            let chave = chave_slot_comercio(troca.slot);
            match troca.item_resultante {
                Some(item) => {
                    estado.itens.insert(chave, item);
                }
                None => {
                    estado.itens.remove(&chave);
                }
            }
        }
    }
    estado.versao += 1;
    estado
}

fn executar(
    sessao: &SessaoPostgres,
    sessao_id: wyd_core::modelo::id::SessionId,
    cenario: &Cenario,
    comando: &Comando,
) -> Result<(), StoreError> {
    match comando {
        Comando::Moeda(moeda) => {
            sessao.aplicar_moeda_do_bau(sessao_id, cenario.conta(), cenario.personagem(), *moeda)
        }
        Comando::Item(movimento) => sessao.aplicar_item_do_bau(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            movimento.clone(),
        ),
        Comando::Comercio(troca) => sessao.aplicar_comercio(
            sessao_id,
            cenario.conta(),
            cenario.personagem(),
            troca.clone(),
        ),
    }
}

fn conferir_comando(antes: &Estado, depois: &Estado, comando: &Comando, contexto: &str) {
    assert_eq!(
        depois.versao,
        antes.versao + 1,
        "operação aceita incrementa version uma vez ({contexto})"
    );
    match comando {
        Comando::Moeda(_) => assert_eq!(
            depois.moeda_personagem + depois.moeda_bau,
            antes.moeda_personagem + antes.moeda_bau,
            "moeda total conservada ({contexto})"
        ),
        Comando::Item(_) => {
            let mut antes_itens: Vec<i16> = antes.itens.values().map(|item| item.index).collect();
            let mut depois_itens: Vec<i16> = depois.itens.values().map(|item| item.index).collect();
            antes_itens.sort_unstable();
            depois_itens.sort_unstable();
            assert_eq!(antes_itens, depois_itens, "itens conservados ({contexto})");
            let unicos: BTreeSet<i16> = depois.itens.values().map(|item| item.index).collect();
            assert_eq!(
                unicos.len(),
                depois.itens.len(),
                "sem item duplicado ({contexto})"
            );
        }
        Comando::Comercio(troca) => {
            let delta = troca.moeda_resultante - troca.moeda_esperada;
            assert_eq!(
                depois.moeda_personagem - antes.moeda_personagem,
                delta,
                "delta de moeda do comércio ({contexto})"
            );
        }
    }
}

fn conferir_sequencia(
    runtime: &tokio::runtime::Runtime,
    pool: &sqlx::PgPool,
    cenario: &Cenario,
    sessao: &SessaoPostgres,
    sessao_id: wyd_core::modelo::id::SessionId,
    semente: u64,
    com_obsolescencia: bool,
) {
    runtime.block_on(preparar_estado(pool, cenario));
    let mut estado = runtime.block_on(ler_estado(pool, cenario));
    let inicial = estado.clone();
    let mut rng = Sorteio::novo(semente);
    let mut proximo_item = 5000i16;
    let mut aceitos = 0i64;
    let mut conflitos = 0u64;
    let mut delta_comercio = 0i64;
    let mut delta_itens = 0i64;
    for passo in 0..PASSOS {
        let Some((comando, espera_conflito)) =
            gerar_comando(&mut rng, &estado, com_obsolescencia, &mut proximo_item)
        else {
            continue;
        };
        let resultado = executar(sessao, sessao_id, cenario, &comando);
        let depois = runtime.block_on(ler_estado(pool, cenario));
        let contexto = format!("semente={semente:#x} passo={passo} comando={comando:?}");
        if espera_conflito {
            assert_eq!(
                resultado,
                Err(StoreError::VersionConflict),
                "expectativa obsoleta devolve VersionConflict ({contexto})"
            );
            assert_eq!(
                depois, estado,
                "conflito não altera moeda, itens nem version ({contexto})"
            );
            conflitos += 1;
        } else {
            assert_eq!(resultado, Ok(()), "comando válido ({contexto})");
            let esperado = aplicar_esperado(estado.clone(), &comando);
            assert_eq!(depois, esperado, "estado depois do comando ({contexto})");
            conferir_comando(&estado, &depois, &comando, &contexto);
            if let Comando::Comercio(troca) = &comando {
                delta_comercio += troca.moeda_resultante - troca.moeda_esperada;
                delta_itens += if troca.item_resultante.is_some() {
                    1
                } else {
                    -1
                };
            }
            aceitos += 1;
        }
        estado = depois;
    }
    assert_eq!(
        estado.versao,
        inicial.versao + aceitos,
        "version final é a inicial mais um por operação aceita (semente={semente:#x})"
    );
    assert_eq!(
        estado.moeda_personagem + estado.moeda_bau,
        inicial.moeda_personagem + inicial.moeda_bau + delta_comercio,
        "moeda final bate com o delta do comércio (semente={semente:#x})"
    );
    assert_eq!(
        i64::try_from(estado.itens.len()).expect("contagem de itens"),
        i64::try_from(inicial.itens.len()).expect("contagem de itens") + delta_itens,
        "quantidade de itens bate com compras e vendas (semente={semente:#x})"
    );
    let mut vistos = BTreeSet::new();
    for item in estado.itens.values() {
        assert!(
            vistos.insert(item.index),
            "item duplicado no estado final (semente={semente:#x}): {item:?}"
        );
    }
    if com_obsolescencia {
        assert!(
            conflitos > 0,
            "sequência com obsolescência precisa exercitar VersionConflict (semente={semente:#x})"
        );
    } else {
        assert_eq!(
            conflitos, 0,
            "sequência sem obsolescência não pode ter conflito inesperado (semente={semente:#x})"
        );
    }
}

fn rodar_propriedade(com_obsolescencia: bool) {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: propriedade de baú/comércio não executada");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    let sessao = SessaoPostgres::abrir(&url_wyd_game(&base)).expect("sessão como wyd_game");
    let aberta = sessao
        .abrir_sessao(cenario.conta(), 1, 1, 7662)
        .expect("abrir sessão");
    sessao
        .selecionar_personagem(aberta.session_id, cenario.conta(), cenario.personagem())
        .expect("selecionar personagem");
    for semente in SEMENTES {
        conferir_sequencia(
            &runtime,
            &pool,
            &cenario,
            &sessao,
            aberta.session_id,
            semente,
            com_obsolescencia,
        );
    }
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE account_id = $1")
            .bind(cenario.account_id)
            .execute(&pool)
            .await
            .expect("limpar sessão");
    });
    runtime.block_on(limpar(&pool, &cenario));
}

#[test]
fn sequencias_aleatorias_de_bau_e_comercio_conservam_moeda_itens_e_versao() {
    rodar_propriedade(false);
}

#[test]
fn sequencias_aleatorias_com_expectativas_obsoletas_nao_alteram_estado_nem_versao() {
    rodar_propriedade(true);
}
