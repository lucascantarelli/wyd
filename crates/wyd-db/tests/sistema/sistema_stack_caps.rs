//! Alvo `sistema_stack_caps` — CAP-22 e CAP-23, mais a conferência da matriz.
//!
//! Este alvo prova a **suíte**: DSN nomeada, nenhum marcador de pulo no caminho de aceite, nenhum
//! binário lendo `DATABASE_URL` e a matriz `CAP-nn` ligada a alvos e cenários. O último cenário é uma
//! pilha real (login → personagem → save → grant → dreno) contra PostgreSQL 17, para que a conferência
//! não seja só leitura de texto.
//!
//! A matriz é de `planejamento-0.1.0/wyd-db/specs/regras/capacidades.md`; os alvos, de
//! `planejamento-0.1.0/wyd-db/specs/index.md` §2.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use crate::pg::{dsn_sqlx, pool_sqlx};
use wyd_db::adaptador::postgres::concessao as grants_sql;
use wyd_db::aplicacao::salvar_personagem::{
    self as save, CharacterFields, CharacterSave, ScoresFields, ShortSkillFields, SpecialFields,
    StatusFields,
};
use wyd_db::dominio::concessao::PedidoConcessao;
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

fn tag() -> String {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos()) as u64;
    let valor = (nanos ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) & 0xffff_ffff_ffff;
    format!("{valor:012x}")
}

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("raiz do repositório")
}

fn matriz() -> String {
    std::fs::read_to_string(raiz().join("planejamento-0.1.0/wyd-db/specs/regras/capacidades.md"))
        .expect("ler a matriz de capacidades")
}

fn indice() -> String {
    std::fs::read_to_string(raiz().join("planejamento-0.1.0/wyd-db/specs/index.md"))
        .expect("ler o índice de testes")
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Linha {
    cap: String,
    cenario: String,
    alvo: String,
}

/// Lê as linhas `CAP-nn` da matriz. Linha com cenário ou alvo vazio é defeito, não omissão.
fn ler_matriz(texto: &str) -> Result<Vec<Linha>, String> {
    let mut linhas = Vec::new();
    for linha in texto.lines() {
        if !linha.trim_start().starts_with("| `CAP-") {
            continue;
        }
        let celulas: Vec<&str> = linha
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if celulas.len() < 5 {
            continue;
        }
        let cap = celulas[0].trim_matches('`').to_string();
        if cap.parse::<u8>().is_err() && !cap.starts_with("CAP-") {
            continue;
        }
        if !cap.starts_with("CAP-") || !cap[4..].chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let cenario = celulas[2].trim_matches('`').trim().to_string();
        let alvo = celulas
            .last()
            .and_then(|celula| celula.rsplit('·').next())
            .map(|parte| parte.trim().trim_matches('`').trim())
            .unwrap_or_default()
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .trim_matches('`')
            .to_string();
        if cenario.is_empty() {
            return Err(format!("{cap}: cenário vazio"));
        }
        if alvo.is_empty() {
            return Err(format!("{cap}: alvo vazio"));
        }
        linhas.push(Linha { cap, cenario, alvo });
    }
    Ok(linhas)
}

fn alvos_do_indice(texto: &str) -> Vec<String> {
    let mut alvos = Vec::new();
    let mut dentro = false;
    for linha in texto.lines() {
        if linha.starts_with("| Alvo (`Cargo.toml`)") {
            dentro = true;
            continue;
        }
        if !dentro {
            continue;
        }
        if !linha.trim_start().starts_with('|') {
            break;
        }
        let primeira = linha
            .trim()
            .trim_matches('|')
            .split('|')
            .next()
            .unwrap_or("");
        let nome = primeira.trim().trim_matches('`');
        if !nome.is_empty() && nome != "Alvo (`Cargo.toml`)" && !nome.starts_with("---") {
            alvos.push(nome.to_string());
        }
    }
    alvos
}

fn fontes_de_teste() -> Vec<(PathBuf, String)> {
    let mut fontes = Vec::new();
    for pasta in ["sistema", "contrato"] {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join(pasta);
        let Ok(entradas) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            if caminho.extension().and_then(|e| e.to_str()) == Some("rs") {
                if let Ok(texto) = std::fs::read_to_string(&caminho) {
                    fontes.push((caminho, texto));
                }
            }
        }
    }
    fontes
}

#[test]
fn matriz_tem_cenario_e_alvo_para_cada_capacidade() {
    let linhas = ler_matriz(&matriz()).expect("matriz legível");
    assert_eq!(linhas.len(), 39, "a matriz declara 39 capacidades");
    let alvos = alvos_do_indice(&indice());
    let mut vistos = std::collections::HashSet::new();
    for linha in &linhas {
        assert!(
            vistos.insert(linha.cap.clone()),
            "capacidade repetida: {}",
            linha.cap
        );
        assert!(
            alvos.contains(&linha.alvo),
            "{}: alvo `{}` não está em tests/index.md §2",
            linha.cap,
            linha.alvo
        );
        println!("{} {} -> {} ok", linha.cap, linha.cenario, linha.alvo);
    }
}

#[test]
fn capacidade_sem_cenario_reprova() {
    let texto = "| `CAP-99` | sem cenário |  | `RNF-DB-003` | `alvos/x.md` · `sistema_pg` |";
    let erro = ler_matriz(texto).expect_err("linha sem cenário deve reprovar");
    assert!(
        erro.contains("CAP-99"),
        "o erro nomeia a capacidade: {erro}"
    );
}

#[test]
fn anti_skip_no_caminho_de_aceite() {
    let agulha_ignore = concat!("#[ig", "nore]");
    let agulha_skip = concat!("SK", "IP");
    let mut achados = Vec::new();
    for (caminho, texto) in fontes_de_teste() {
        for (numero, linha) in texto.lines().enumerate() {
            if linha.contains(agulha_ignore) || linha.contains(agulha_skip) {
                achados.push(format!(
                    "{}:{}: {}",
                    caminho.display(),
                    numero + 1,
                    linha.trim()
                ));
            }
        }
    }
    assert!(
        achados.is_empty(),
        "skip no caminho de aceite:\n{}",
        achados.join("\n")
    );
}

#[test]
fn dsn_ausente_falha_nomeando_a_variavel() {
    let _guard = SERIAL.lock().unwrap_or_else(|erro| erro.into_inner());
    let dsn = std::env::var("WYD_DB_TEST_DSN").ok();
    let url = std::env::var("WYD_DB_TEST_URL").ok();
    std::env::remove_var("WYD_DB_TEST_DSN");
    std::env::remove_var("WYD_DB_TEST_URL");

    let resultado = std::panic::catch_unwind(dsn_sqlx);
    if let Some(valor) = dsn {
        std::env::set_var("WYD_DB_TEST_DSN", valor);
    }
    if let Some(valor) = url {
        std::env::set_var("WYD_DB_TEST_URL", valor);
    }

    let erro = resultado.expect_err("sem DSN o alvo deve falhar, não pular");
    let mensagem = erro
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| erro.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default();
    assert!(
        mensagem.contains("WYD_DB_TEST_DSN"),
        "a falha nomeia a variável: {mensagem}"
    );
}

#[test]
fn nenhum_binario_le_database_url() {
    let agulha = concat!("DATABASE_", "URL");
    let mut achados = Vec::new();
    let mut pilha = vec![PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(dir) = pilha.pop() {
        let Ok(entradas) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            if caminho.is_dir() {
                pilha.push(caminho);
            } else if caminho.extension().and_then(|e| e.to_str()) == Some("rs") {
                if let Ok(texto) = std::fs::read_to_string(&caminho) {
                    for (numero, linha) in texto.lines().enumerate() {
                        if linha.contains(agulha) {
                            achados.push(format!(
                                "{}:{}: {}",
                                caminho.display(),
                                numero + 1,
                                linha.trim()
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(
        achados.is_empty(),
        "`DATABASE_URL` lida no crate:\n{}",
        achados.join("\n")
    );
}

/// CAP-22 e a pilha do C4: login, personagem, save, grant e dreno contra banco real.
#[test]
fn stack_login_personagem_save_grant_dreno() {
    executar(async {
        let pool = pool_sqlx().await;
        let marca = tag();
        let (account_id, character_id) = semear_conta(&pool, &marca).await;
        abrir_sessao(&pool, account_id, character_id).await;

        let lido = characters::carregar(&pool, character_id, account_id)
            .await
            .expect("ler personagem")
            .expect("personagem existe");
        println!("pilha: personagem lido na versão {} ok", lido.version);

        let save = save_de_teste(character_id, account_id, lido.version);
        let recibo = save::save_batch(&Pool::de(pool.clone()), &save)
            .await
            .expect("save em lote");
        println!("pilha: save em lote gravou a versão {} ok", recibo.version);
        assert_eq!(recibo.version, lido.version + 1);

        aplica_grant_e_drena(&pool, character_id, &marca).await;
    });
}

/// Pessoa, conta, carteira, canal, versão de conteúdo e personagem com as linhas 1:1.
async fn semear_conta(pool: &sqlx::PgPool, marca: &str) -> (i64, i64) {
    let person_id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("{marca}@test.local"))
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("pessoa");
    let account_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
             VALUES ($1, 1, $2, $3) RETURNING id",
    )
    .bind(person_id)
    .bind(format!("c{marca}"))
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("conta");
    sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)")
        .bind(account_id)
        .execute(pool)
        .await
        .expect("carteira");
    sqlx::query("INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role) VALUES (0, 1, '127.0.0.1', 100, false, 'normal') ON CONFLICT DO NOTHING")
            .execute(pool)
            .await
            .expect("canal");
    sqlx::query(
        "INSERT INTO content.content_version (id, version) VALUES (1, 1) ON CONFLICT DO NOTHING",
    )
    .execute(pool)
    .await
    .expect("versão de conteúdo");
    let character_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.character (account_id, slot, name, content_version)
             VALUES ($1, 0, $2, 1) RETURNING id",
    )
    .bind(account_id)
    .bind(format!("c{marca}"))
    .fetch_one(pool)
    .await
    .expect("personagem");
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
            .expect("linha 1:1");
    }

    (account_id, character_id)
}

/// Abre a sessão do personagem e confere que ela lê de volta.
async fn abrir_sessao(pool: &sqlx::PgPool, account_id: i64, character_id: i64) -> i64 {
    let session_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.session (account_id, character_id, group_id, channel, client_version)
             VALUES ($1, $2, 0, 1, 1) RETURNING id",
    )
    .bind(account_id)
    .bind(character_id)
    .fetch_one(pool)
    .await
    .expect("sessão");
    let sessao = sessions::carregar(pool, session_id)
        .await
        .expect("ler sessão")
        .expect("sessão existe");
    println!("pilha: sessão da conta carregada ok");
    assert_eq!(sessao.account_id, account_id);

    session_id
}

/// Save em lote com os campos mínimos que o schema aceita.
fn save_de_teste(character_id: i64, account_id: i64, expected_version: i64) -> CharacterSave {
    CharacterSave {
        character_id,
        account_id,
        expected_version,
        character: CharacterFields {
            level: 2,
            exp: 10,
            coin: 5,
            magic: 1,
            learned_skill_mask: 0,
            score_bonus: 0,
            special_bonus: 0,
            skill_bonus: 0,
            critical: 0,
            save_mana: 0,
        },
        position: Some((10, 20)),
        status: StatusFields {
            hp: 10,
            mp: 10,
            hp_max: 10,
            mp_max: 10,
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

/// Grant de item na fila e dreno: o item aparece uma vez na mochila.
async fn aplica_grant_e_drena(pool: &sqlx::PgPool, character_id: i64, marca: &str) {
    let chave = format!("00000000-0000-4000-8000-{marca}");
    let grant = PedidoConcessao::item(chave.clone(), character_id, 1101, 1);
    let aplicado = grants_sql::aplicar(pool, &grant).await.expect("grant");
    println!("pilha: grant na fila (replay={}) ok", aplicado.replayed);
    let dreno = delivery::drenar(pool, 10).await.expect("dreno");
    println!(
        "pilha: dreno applied={} failed={} ok",
        dreno.applied, dreno.failed
    );
    assert_eq!(dreno.failed, 0);

    let itens: i64 =
        sqlx::query_scalar("SELECT count(*) FROM game.character_item WHERE character_id = $1")
            .bind(character_id)
            .fetch_one(pool)
            .await
            .expect("contar itens");
    assert_eq!(itens, 1, "o grant virou item depois do dreno");
    println!("pilha: item entregue e visível ok");
}
