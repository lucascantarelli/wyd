#![cfg(feature = "pg")]

//! Integração das rotas públicas de leitura do gateway (`G1`) contra PostgreSQL 17.
//!
//! Exige `WYD_ADMIN_TEST_URL` (superusuário, prepara fixtures) e `WYD_DB_URL_ADMIN` (runtime
//! `wyd_admin`). A série de migrations é aplicada externamente; a `0039` é o que dá ao `wyd_admin`
//! o `SELECT` em `portal` e `content`.
//!
//! A prova cobre o que o portal depende agora: as onze rotas respondem o contrato (`200 {"data": …}`),
//! o erro é o do C4 (`400`/`404`/`500`/`503`/`504` com `error.code`), o banco é o relógio das datas e
//! o papel de leitura **não** ganhou escrita em `portal`.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::sync::Mutex;
use wyd_admin::adaptadores::entrada::http::autenticacao::ConfigAuth;
use wyd_admin::adaptadores::entrada::http::despacho::avaliar_com_banco;
use wyd_admin::adaptadores::entrada::http::resposta::Resposta;
use wyd_admin::bootstrap::banco::Banco;
use wyd_admin::dominio::papel::Papel;

static SERIAL: Mutex<()> = Mutex::const_new(());
const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ";

fn url_setup() -> String {
    std::env::var("WYD_ADMIN_TEST_URL")
        .expect("WYD_ADMIN_TEST_URL (superusuario) precisa estar definida para o alvo pg")
}

fn url_runtime() -> String {
    std::env::var("WYD_DB_URL_ADMIN")
        .expect("WYD_DB_URL_ADMIN (wyd_admin) precisa estar definida para o alvo pg")
}

fn config() -> ConfigAuth {
    ConfigAuth::com_token("admin-token", Papel::Admin)
}

fn pedir(caminho: &str) -> String {
    format!("GET {caminho} HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: t1\r\n")
}

struct Cenario {
    setup: PgPool,
    banco: Banco,
    personagem: i64,
}

fn corpo_json(resposta: &Resposta) -> serde_json::Value {
    serde_json::from_str(&resposta.corpo).expect("corpo JSON")
}

async fn chamar(banco: &Banco, caminho: &str) -> Resposta {
    avaliar_com_banco(&pedir(caminho), banco, &config()).await
}

/// Conteúdo publicado, um de cada tipo, mais um personagem equipado.
async fn preparar() -> Cenario {
    let setup = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url_setup())
        .await
        .expect("conectar como superusuario");
    sqlx::query(
        "TRUNCATE game.character_item, game.character_skill, game.character, game.account,
                  portal.news, portal.guide, portal.launcher_release, portal.person,
                  content.teleport_route, content.map_definition, content.skill_catalog,
                  content.item_catalog, content.content_version
         RESTART IDENTITY CASCADE",
    )
    .execute(&setup)
    .await
    .expect("limpar fixtures");
    sqlx::query(
        "INSERT INTO content.content_version (id, version) VALUES (1, 7)
         ON CONFLICT (id) DO UPDATE SET version = 7",
    )
    .execute(&setup)
    .await
    .expect("criar content_version");

    let autor: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash)
         VALUES ('autor@test.local', $1) RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar autor");

    sqlx::query(
        "INSERT INTO portal.news (slug, title, summary, body_md, status, pinned, published_at,
                                  author_person_id)
         VALUES ('aviso-publicado', 'Aviso publicado', 'resumo', 'corpo', 'published', false,
                 now() - interval '1 hour', $1),
                ('aviso-fixado', 'Aviso fixado', '', 'corpo', 'published', true,
                 now() - interval '2 hours', $1),
                ('aviso-rascunho', 'Aviso rascunho', '', 'corpo', 'draft', false, NULL, $1)",
    )
    .bind(autor)
    .execute(&setup)
    .await
    .expect("criar notícias");

    sqlx::query(
        "INSERT INTO portal.guide (slug, category, title, body_md, status, published_at,
                                   author_person_id)
         VALUES ('guia-inicial', 'geral', 'Guia inicial', 'corpo', 'published',
                 now() - interval '1 hour', $1),
                ('guia-rascunho', 'geral', 'Guia rascunho', 'corpo', 'draft', NULL, $1)",
    )
    .bind(autor)
    .execute(&setup)
    .await
    .expect("criar guias");

    sqlx::query(
        "INSERT INTO portal.launcher_release (version, channel, manifest_url, manifest_sha256,
                                              notes_md, status, released_at, published_by_person_id)
         VALUES ('1.0.0', 'stable', 'https://exemplo.test/manifest.json', repeat('a', 64),
                 'notas', 'published', now() - interval '1 hour', $1)",
    )
    .bind(autor)
    .execute(&setup)
    .await
    .expect("criar release");

    sqlx::query(
        "INSERT INTO content.item_catalog (item_index, name, grade, effect_names)
         VALUES (9001, 'Espada de Teste', 2, '{}')",
    )
    .execute(&setup)
    .await
    .expect("criar item");

    sqlx::query(
        "INSERT INTO content.skill_catalog (skill_index, name) VALUES (5, 'Golpe de Teste')",
    )
    .execute(&setup)
    .await
    .expect("criar skill");

    sqlx::query(
        "INSERT INTO content.map_definition (map_id, name) VALUES (1, 'Mapa de Teste'),
                (2, 'Mapa Destino')",
    )
    .execute(&setup)
    .await
    .expect("criar mapas");
    sqlx::query(
        "INSERT INTO content.teleport_route (from_map_id, from_x, from_y, to_map_id, to_x, to_y)
         VALUES (1, 10, 20, 2, 30, 40)",
    )
    .execute(&setup)
    .await
    .expect("criar teleporte");

    let conta: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, 'heroi-teste', $2) RETURNING id",
    )
    .bind(autor)
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("criar conta");
    let personagem: i64 = sqlx::query_scalar(
        // `game.character.content_version` é FK para `content.content_version.id`, que é sempre `1`
        // (`ck_content_version_linha_unica`); o número da versão mora na coluna `version`.
        "INSERT INTO game.character (account_id, slot, name, class, level, exp, content_version)
         VALUES ($1, 1, 'Heroi de Teste', 1, 7, 1234, 1) RETURNING id",
    )
    .bind(conta)
    .fetch_one(&setup)
    .await
    .expect("criar personagem");
    sqlx::query(
        "INSERT INTO game.character_item (character_id, slot, item_index, qty, refine)
         VALUES ($1, 1, 9001, 1, 3)",
    )
    .bind(personagem)
    .execute(&setup)
    .await
    .expect("equipar item");
    sqlx::query(
        "INSERT INTO game.character_skill (character_id, skill_index, mastery) VALUES ($1, 5, 4)",
    )
    .bind(personagem)
    .execute(&setup)
    .await
    .expect("aprender skill");

    let banco = Banco::conectar(&url_runtime())
        .await
        .expect("conectar como wyd_admin");
    Cenario {
        setup,
        banco,
        personagem,
    }
}

#[tokio::test]
async fn conteudo_publico_responde_o_contrato() {
    let _guarda = SERIAL.lock().await;
    let cenario = preparar().await;
    let banco = &cenario.banco;

    let stats = chamar(banco, "/stats").await;
    assert_eq!(stats.status, 200, "{}", stats.corpo);
    let dados = &corpo_json(&stats)["data"];
    assert_eq!(dados["characters"], 1);
    assert_eq!(dados["accounts"], 1);
    assert!(
        dados["measured_at"]
            .as_str()
            .is_some_and(|iso| iso.ends_with('Z')),
        "measured_at vem do banco em RFC 3339: {dados}"
    );

    let noticias = chamar(banco, "/news?limit=5").await;
    assert_eq!(noticias.status, 200, "{}", noticias.corpo);
    let lista = corpo_json(&noticias)["data"].clone();
    let lista = lista.as_array().expect("lista de notícias");
    assert_eq!(lista.len(), 2, "rascunho não aparece: {}", noticias.corpo);
    assert_eq!(lista[0]["slug"], "aviso-fixado", "fixada primeiro");
    assert!(lista[0]["published_at"]
        .as_str()
        .is_some_and(|iso| iso.ends_with('Z')));

    let noticia = chamar(banco, "/news/aviso-publicado").await;
    assert_eq!(noticia.status, 200, "{}", noticia.corpo);
    assert_eq!(corpo_json(&noticia)["data"]["title"], "Aviso publicado");

    let ranking = chamar(banco, "/ranking?limit=50").await;
    assert_eq!(ranking.status, 200, "{}", ranking.corpo);
    let linhas = corpo_json(&ranking)["data"].clone();
    assert_eq!(linhas[0]["name"], "Heroi de Teste");
    assert_eq!(linhas[0]["level"], 7);
    assert_eq!(linhas[0]["exp"], "1234");
    assert!(linhas[0]["guild_name"].is_null());

    let launcher = chamar(banco, "/launcher").await;
    assert_eq!(launcher.status, 200, "{}", launcher.corpo);
    assert_eq!(corpo_json(&launcher)["data"]["version"], "1.0.0");
    assert_eq!(
        corpo_json(&launcher)["data"]["manifest_sha256"]
            .as_str()
            .map(str::len),
        Some(64)
    );

    let guias = chamar(banco, "/guides?category=geral").await;
    assert_eq!(guias.status, 200, "{}", guias.corpo);
    assert_eq!(corpo_json(&guias)["data"].as_array().map(Vec::len), Some(1));
    let guia = chamar(banco, "/guides/guia-inicial").await;
    assert_eq!(guia.status, 200, "{}", guia.corpo);
    assert_eq!(corpo_json(&guia)["data"]["category"], "geral");

    let item = chamar(banco, "/items/9001").await;
    assert_eq!(item.status, 200, "{}", item.corpo);
    let ficha = corpo_json(&item)["data"].clone();
    assert_eq!(ficha["name"], "Espada de Teste");
    assert_eq!(ficha["grade"], 2);
    assert!(ficha["effect_labels"].as_array().is_some_and(Vec::is_empty));

    let mapas = chamar(banco, "/maps").await;
    assert_eq!(mapas.status, 200, "{}", mapas.corpo);
    let mapas = corpo_json(&mapas)["data"].clone();
    assert_eq!(mapas.as_array().map(Vec::len), Some(2));
    assert_eq!(mapas[0]["teleports"][0]["to_map_id"], 2);
    assert_eq!(mapas[0]["teleports"][0]["id"], "1");

    let busca = chamar(banco, "/search?q=Espada").await;
    assert_eq!(busca.status, 200, "{}", busca.corpo);
    let achados = corpo_json(&busca)["data"].clone();
    assert_eq!(achados["items"][0]["item_index"], 9001);
    // O mapa é procurado pelo próprio nome: "Espada" está só no item.
    assert!(achados["maps"].as_array().is_some_and(Vec::is_empty));
    assert!(achados["guides"].as_array().is_some_and(Vec::is_empty));

    let mapa = chamar(banco, "/search?q=Destino").await;
    assert_eq!(mapa.status, 200, "{}", mapa.corpo);
    assert_eq!(corpo_json(&mapa)["data"]["maps"][0]["map_id"], 2);

    let curta = chamar(banco, "/search?q=e").await;
    assert_eq!(curta.status, 200);
    assert_eq!(
        corpo_json(&curta)["data"]["items"].as_array().map(Vec::len),
        Some(0),
        "termo curto devolve lista vazia, não erro"
    );

    let curinga = chamar(banco, "/search?q=%25").await;
    assert_eq!(curinga.status, 200);
    assert_eq!(
        corpo_json(&curinga)["data"]["items"]
            .as_array()
            .map(Vec::len),
        Some(0),
        "`%` do usuário procura o caractere, não qualquer item"
    );

    let armaria = chamar(banco, &format!("/characters/{}/armory", cenario.personagem)).await;
    assert_eq!(armaria.status, 200, "{}", armaria.corpo);
    let perfil = corpo_json(&armaria)["data"].clone();
    assert_eq!(perfil["character"]["name"], "Heroi de Teste");
    assert_eq!(perfil["character"]["content_version"], 1);
    assert!(perfil["character"].get("account_id").is_none());
    assert!(perfil["character"].get("coin").is_none());
    assert_eq!(perfil["equipment"][0]["item_index"], 9001);
    assert_eq!(perfil["equipment"][0]["name"], "Espada de Teste");
    assert_eq!(perfil["skills"][0]["name"], "Golpe de Teste");
    assert_eq!(perfil["skills"][0]["mastery"], 4);
}

#[tokio::test]
async fn conteudo_recusa_ausente_e_parametro_fora_da_faixa() {
    let _guarda = SERIAL.lock().await;
    let cenario = preparar().await;
    let banco = &cenario.banco;

    for caminho in [
        "/news/nao-existe",
        "/guides/nao-existe",
        "/items/123",
        "/characters/999999/armory",
    ] {
        let resposta = chamar(banco, caminho).await;
        assert_eq!(resposta.status, 404, "{caminho}: {}", resposta.corpo);
        assert_eq!(corpo_json(&resposta)["error"]["code"], "ADM_NOT_FOUND");
    }

    let rascunho = chamar(banco, "/guides/guia-rascunho").await;
    assert_eq!(rascunho.status, 404, "rascunho não é público");

    for caminho in ["/news?limit=0", "/ranking?limit=101"] {
        let resposta = chamar(banco, caminho).await;
        assert_eq!(resposta.status, 400, "{caminho}: {}", resposta.corpo);
        assert_eq!(corpo_json(&resposta)["error"]["code"], "ADM_INVALID_BODY");
    }

    sqlx::query("DELETE FROM portal.launcher_release")
        .execute(&cenario.setup)
        .await
        .expect("limpar release");
    let sem_release = chamar(banco, "/launcher").await;
    assert_eq!(sem_release.status, 200);
    assert!(corpo_json(&sem_release)["data"].is_null());
}

#[tokio::test]
async fn conteudo_exige_token_de_servico_e_trace() {
    let _guarda = SERIAL.lock().await;
    let cenario = preparar().await;

    let sem_token = avaliar_com_banco(
        "GET /stats HTTP/1.1\r\nX-Trace-Id: t1\r\n",
        &cenario.banco,
        &config(),
    )
    .await;
    assert_eq!(sem_token.status, 401);
    assert_eq!(corpo_json(&sem_token)["error"]["code"], "ADM_UNAUTHORIZED");

    let sem_trace = avaliar_com_banco(
        "GET /stats HTTP/1.1\r\nAuthorization: Bearer admin-token\r\n",
        &cenario.banco,
        &config(),
    )
    .await;
    assert_eq!(sem_trace.status, 400);

    let desconhecido = avaliar_com_banco(
        &pedir("/stats"),
        &cenario.banco,
        &ConfigAuth::com_token("membro", Papel::Member),
    )
    .await;
    assert_eq!(desconhecido.status, 401, "token desconhecido não autentica");
}

#[tokio::test]
async fn conteudo_nao_exige_idempotencia_e_metodo_errado_e_405() {
    let _guarda = SERIAL.lock().await;
    let cenario = preparar().await;

    let resposta = chamar(&cenario.banco, "/stats").await;
    assert_eq!(resposta.status, 200, "leitura não reserva chave");

    let post = avaliar_com_banco(
        "POST /news HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: t1\r\n",
        &cenario.banco,
        &config(),
    )
    .await;
    assert_eq!(post.status, 405);
}

#[tokio::test]
async fn papel_de_leitura_le_portal_e_nao_escreve() {
    let _guarda = SERIAL.lock().await;
    let cenario = preparar().await;

    let uso: bool =
        sqlx::query_scalar("SELECT has_schema_privilege('wyd_admin', 'portal', 'USAGE')")
            .fetch_one(&cenario.setup)
            .await
            .expect("consultar privilégio");
    assert!(uso, "0039 concede USAGE em portal ao wyd_admin");

    // A `0036` deu escrita em `portal.news` ao gateway (`G2`). A regra de taxa continua só de
    // leitura: é ela que separa o papel de leitura do papel de escrita.
    let insercao = sqlx::query("INSERT INTO portal.market_fee_rule (fee_bps) VALUES (100)")
        .execute(
            &mut *cenario
                .banco
                .pool()
                .inner()
                .acquire()
                .await
                .expect("conexão do runtime"),
        )
        .await;
    let erro = insercao.expect_err("wyd_admin não escreve na regra de taxa");
    assert_eq!(
        erro.as_database_error()
            .and_then(|erro| erro.code())
            .as_deref(),
        Some("42501"),
        "esperado permission denied: {erro}"
    );
}

#[tokio::test]
async fn falha_de_consulta_e_500_e_nao_banco_fora_do_ar() {
    let _guarda = SERIAL.lock().await;
    let cenario = preparar().await;

    sqlx::query("REVOKE SELECT ON portal.news FROM wyd_admin")
        .execute(&cenario.setup)
        .await
        .expect("revogar SELECT de fixture");
    let resposta = chamar(&cenario.banco, "/news").await;
    sqlx::query("GRANT SELECT ON portal.news TO wyd_admin")
        .execute(&cenario.setup)
        .await
        .expect("devolver SELECT de fixture");

    assert_eq!(resposta.status, 500, "{}", resposta.corpo);
    assert_eq!(
        corpo_json(&resposta)["error"]["code"],
        "ADM_INTERNAL",
        "privilégio ausente é defeito de consulta, não indisponibilidade"
    );
}
