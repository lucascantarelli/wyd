#![cfg(feature = "pg")]

//! Integração do gateway do portal (`G2`/`G4`/`G5`) contra PostgreSQL.
//!
//! Exige `WYD_ADMIN_TEST_URL` (superusuário, prepara fixtures) e `WYD_DB_URL_ADMIN` (runtime
//! `wyd_admin`). Prova que conta, CMS, painel, mercado e credencial rodam com os `GRANT`s da
//! `0036` — o portal não abre mais pool nem transação para esses objetos.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::sync::Mutex;
use wyd_admin::adaptadores::entrada::http::autenticacao::ConfigAuth;
use wyd_admin::adaptadores::entrada::http::despacho::avaliar_com_banco;
use wyd_admin::bootstrap::banco::Banco;
use wyd_admin::dominio::papel::Papel;

static SERIAL: Mutex<()> = Mutex::const_new(());

const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdA==$Zml4dHVyZQ";
const TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TOKEN_RESET: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const TOKEN_TENTATIVA: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

fn url_setup() -> String {
    std::env::var("WYD_ADMIN_TEST_URL")
        .expect("WYD_ADMIN_TEST_URL (superusuario) precisa estar definida para o alvo pg")
}

fn url_runtime() -> String {
    std::env::var("WYD_DB_URL_ADMIN")
        .expect("WYD_DB_URL_ADMIN (wyd_admin) precisa estar definida para o alvo pg")
}

async fn limpar(setup: &PgPool) {
    sqlx::query(
        "TRUNCATE portal.market_review, portal.market_dispute, portal.market_notification,
                  portal.market_reputation, portal.market_transaction, portal.market_bid,
                  portal.market_listing, portal.market_ledger, portal.market_wallet,
                  portal.person_authenticator, portal.person_token, portal.person_consent,
                  portal.person_profile, portal.person_session,
                  portal.guide, portal.news, portal.launcher_release,
                  ops.login_attempt, ops.audit_log, ops.idempotency_record,
                  game.market_escrow, game.character_item, game.character, game.account,
                  portal.person
         RESTART IDENTITY CASCADE",
    )
    .execute(setup)
    .await
    .expect("limpar fixtures");
}

async fn preparar() -> (PgPool, Banco) {
    let setup = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url_setup())
        .await
        .expect("conectar como superusuario");
    limpar(&setup).await;
    let banco = Banco::conectar(&url_runtime())
        .await
        .expect("conectar como wyd_admin");
    (setup, banco)
}

fn requisicao(metodo: &str, caminho: &str, corpo: &str) -> String {
    format!(
        "{metodo} {caminho} HTTP/1.1\r\nAuthorization: Bearer admin-token\r\nX-Trace-Id: trace-portal\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

fn config() -> ConfigAuth {
    ConfigAuth::com_token("admin-token", Papel::Admin)
}

async fn pedir(
    banco: &Banco,
    metodo: &str,
    caminho: &str,
    corpo: &str,
) -> wyd_admin::adaptadores::entrada::http::resposta::Resposta {
    avaliar_com_banco(&requisicao(metodo, caminho, corpo), banco, &config()).await
}

fn campo(corpo: &str, chave: &str) -> String {
    let valor: serde_json::Value = serde_json::from_str(corpo).expect("json");
    let achado = valor
        .get("data")
        .and_then(|dados| dados.get(chave))
        .or_else(|| valor.get(chave));
    match achado {
        Some(serde_json::Value::String(texto)) => texto.clone(),
        Some(outro) => outro.to_string(),
        None => panic!("campo {chave} ausente em {corpo}"),
    }
}

#[tokio::test]
async fn conta_credencial_e_login_pelo_gateway() {
    let _guarda = SERIAL.lock().await;
    let (setup, banco) = preparar().await;

    let corpo = format!(
        r#"{{"email":"conta@test.local","password_hash":"{HASH}","display_name":"Jogador","terms_version":"2026-12-03","token_hash":"{TOKEN}","expires_at":"2099-01-01T00:00:00.000Z"}}"#
    );
    let criada = pedir(&banco, "POST", "/portal-persons", &corpo).await;
    assert_eq!(criada.status, 201, "{}", criada.corpo);
    let pessoa: i64 = campo(&criada.corpo, "person_id").parse().expect("id");

    let por_email = pedir(
        &banco,
        "GET",
        "/portal-persons/by-email?email=conta@test.local",
        "",
    )
    .await;
    assert_eq!(por_email.status, 200, "{}", por_email.corpo);
    assert!(por_email.corpo.contains(HASH), "{}", por_email.corpo);

    let falha = pedir(
        &banco,
        "POST",
        &format!("/portal-persons/{pessoa}/login-failed"),
        r#"{"limite":5,"minutos":15}"#,
    )
    .await;
    assert_eq!(falha.status, 200, "{}", falha.corpo);
    let contador: i16 =
        sqlx::query_scalar("SELECT failed_login_count FROM portal.person WHERE id = $1")
            .bind(pessoa)
            .fetch_one(&setup)
            .await
            .expect("contador");
    assert_eq!(contador, 1);

    let aceito = pedir(
        &banco,
        "POST",
        &format!("/portal-persons/{pessoa}/login-accepted"),
        "",
    )
    .await;
    assert_eq!(aceito.status, 200, "{}", aceito.corpo);
    let zerado: i16 =
        sqlx::query_scalar("SELECT failed_login_count FROM portal.person WHERE id = $1")
            .bind(pessoa)
            .fetch_one(&setup)
            .await
            .expect("contador");
    assert_eq!(zerado, 0);

    let tentativa = pedir(
        &banco,
        "POST",
        "/portal-login-attempts",
        &format!(r#"{{"identifier_hash":"{TOKEN_TENTATIVA}","ip":"127.0.0.1","result":"ok"}}"#),
    )
    .await;
    assert_eq!(tentativa.status, 202, "{}", tentativa.corpo);
    let tentativas: i64 = sqlx::query_scalar("SELECT count(*) FROM ops.login_attempt")
        .fetch_one(&setup)
        .await
        .expect("tentativas");
    assert_eq!(tentativas, 1);

    let verificado = pedir(
        &banco,
        "POST",
        "/portal-email-verifications",
        &format!(r#"{{"token_hash":"{TOKEN}"}}"#),
    )
    .await;
    assert_eq!(verificado.status, 200, "{}", verificado.corpo);
    assert!(verificado.corpo.contains("true"), "{}", verificado.corpo);
    let status: String = sqlx::query_scalar("SELECT status::text FROM portal.person WHERE id = $1")
        .bind(pessoa)
        .fetch_one(&setup)
        .await
        .expect("status");
    assert_eq!(status, "active");

    let consentimentos = pedir(
        &banco,
        "GET",
        &format!("/portal-persons/{pessoa}/consents"),
        "",
    )
    .await;
    assert_eq!(consentimentos.status, 200, "{}", consentimentos.corpo);

    let novo = pedir(
        &banco,
        "POST",
        &format!("/portal-persons/{pessoa}/consents"),
        r#"{"kind":"terms","version":"2026-12-04"}"#,
    )
    .await;
    assert_eq!(novo.status, 200, "{}", novo.corpo);
    assert!(novo.corpo.contains("true"), "{}", novo.corpo);

    let sem_conta = pedir(
        &banco,
        "GET",
        &format!("/portal-persons/{pessoa}/account"),
        "",
    )
    .await;
    assert_eq!(sem_conta.status, 409, "{}", sem_conta.corpo);

    let contas = pedir(
        &banco,
        "GET",
        &format!("/portal-persons/{pessoa}/accounts"),
        "",
    )
    .await;
    assert_eq!(contas.status, 200, "{}", contas.corpo);

    let sem_mfa = pedir(
        &banco,
        "GET",
        &format!("/portal-persons/{pessoa}/authenticator"),
        "",
    )
    .await;
    assert_eq!(sem_mfa.status, 404, "{}", sem_mfa.corpo);

    sqlx::query(
        "INSERT INTO portal.person_authenticator
           (person_id, kind, secret_encrypted, confirmed_at)
         VALUES ($1, 'totp', decode(repeat('61', 32), 'hex'), now())",
    )
    .bind(pessoa)
    .execute(&setup)
    .await
    .expect("autenticador");
    let mfa = pedir(
        &banco,
        "GET",
        &format!("/portal-persons/{pessoa}/authenticator"),
        "",
    )
    .await;
    assert_eq!(mfa.status, 200, "{}", mfa.corpo);
    let autenticador: i64 = campo(&mfa.corpo, "id").parse().expect("id do autenticador");
    let passo = pedir(
        &banco,
        "PUT",
        &format!("/portal-persons/{pessoa}/authenticator/step"),
        &format!(r#"{{"authenticator_id":{autenticador},"step":42}}"#),
    )
    .await;
    assert_eq!(passo.status, 200, "{}", passo.corpo);

    let pedido = pedir(
        &banco,
        "POST",
        "/portal-password-resets",
        &format!(
            r#"{{"email":"conta@test.local","token_hash":"{TOKEN_RESET}","expires_at":"2099-01-01T00:00:00.000Z"}}"#
        ),
    )
    .await;
    assert_eq!(pedido.status, 200, "{}", pedido.corpo);
    assert!(pedido.corpo.contains("true"), "{}", pedido.corpo);

    let consumido = pedir(
        &banco,
        "POST",
        "/portal-password-resets/consume",
        &format!(r#"{{"token_hash":"{TOKEN_RESET}","password_hash":"{HASH}"}}"#),
    )
    .await;
    assert_eq!(consumido.status, 200, "{}", consumido.corpo);
    assert!(consumido.corpo.contains("true"), "{}", consumido.corpo);
}

#[tokio::test]
async fn cms_painel_e_canais_pelo_gateway() {
    let _guarda = SERIAL.lock().await;
    let (setup, banco) = preparar().await;

    let pessoa: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash, status)
         VALUES ('staff@test.local', $1, 'active') RETURNING id",
    )
    .bind(HASH)
    .fetch_one(&setup)
    .await
    .expect("staff");
    sqlx::query(
        "INSERT INTO portal.news (slug, title, body_md, author_person_id, status)
         VALUES ('aviso-teste', 'Aviso', 'corpo', $1, 'draft')",
    )
    .bind(pessoa)
    .execute(&setup)
    .await
    .expect("notícia");
    sqlx::query(
        "INSERT INTO portal.guide (slug, title, body_md, author_person_id, status)
         VALUES ('guia-teste', 'Guia', 'corpo', $1, 'draft')",
    )
    .bind(pessoa)
    .execute(&setup)
    .await
    .expect("guia");

    let noticias = pedir(&banco, "GET", "/portal-news", "").await;
    assert_eq!(noticias.status, 200, "{}", noticias.corpo);
    assert!(noticias.corpo.contains("aviso-teste"), "{}", noticias.corpo);

    let publicada = pedir(&banco, "PATCH", "/portal-news/1", r#"{"publish":true}"#).await;
    assert_eq!(publicada.status, 200, "{}", publicada.corpo);
    assert!(publicada.corpo.contains("published"), "{}", publicada.corpo);

    let guias = pedir(&banco, "GET", "/portal-guides", "").await;
    assert_eq!(guias.status, 200, "{}", guias.corpo);

    let guia = pedir(&banco, "PATCH", "/portal-guides/1", r#"{"publish":true}"#).await;
    assert_eq!(guia.status, 200, "{}", guia.corpo);

    let releases = pedir(&banco, "GET", "/portal-releases", "").await;
    assert_eq!(releases.status, 200, "{}", releases.corpo);

    let release = pedir(
        &banco,
        "POST",
        "/portal-releases",
        &format!(
            r#"{{"channel":"stable","version":"1.2.3","manifest_url":"https://cdn.wyd.dev/launcher.json","manifest_sha256":"{}","notes_md":"notas","person_id":{pessoa}}}"#,
            "a".repeat(64)
        ),
    )
    .await;
    assert_eq!(release.status, 201, "{}", release.corpo);

    for caminho in [
        "/portal-channels",
        "/portal-audit?limit=5",
        "/portal-config-revisions?limit=5",
        "/portal-accounts",
        "/portal-characters",
        "/portal-economy",
        "/portal-dashboard",
    ] {
        let resposta = pedir(&banco, "GET", caminho, "").await;
        assert_eq!(resposta.status, 200, "{caminho}: {}", resposta.corpo);
    }
}

#[tokio::test]
async fn mercado_anuncia_compra_avalia_e_disputa() {
    let _guarda = SERIAL.lock().await;
    let (setup, banco) = preparar().await;

    sqlx::query(
        "INSERT INTO content.content_version (id, version) VALUES (1, 1)
         ON CONFLICT (id) DO NOTHING",
    )
    .execute(&setup)
    .await
    .expect("content_version");
    let item: i32 = sqlx::query_scalar("SELECT item_index FROM content.item_catalog LIMIT 1")
        .fetch_one(&setup)
        .await
        .expect("item do catálogo (a seed precisa estar aplicada)");

    let mut contas = Vec::new();
    for (indice, login) in [(1, "vendedor"), (2, "comprador")] {
        let pessoa: i64 = sqlx::query_scalar(
            "INSERT INTO portal.person (email, password_hash, status)
             VALUES ($1, $2, 'active') RETURNING id",
        )
        .bind(format!("{login}@test.local"))
        .bind(HASH)
        .fetch_one(&setup)
        .await
        .expect("pessoa");
        let conta: i64 = sqlx::query_scalar(
            "INSERT INTO game.account (person_id, slot, login, password_hash)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(pessoa)
        .bind(indice)
        .bind(login)
        .bind(HASH)
        .fetch_one(&setup)
        .await
        .expect("conta");
        let personagem: i64 = sqlx::query_scalar(
            "INSERT INTO game.character (account_id, slot, name, content_version)
             VALUES ($1, 1, $2, 1) RETURNING id",
        )
        .bind(conta)
        .bind(format!("Heroi-{indice}"))
        .fetch_one(&setup)
        .await
        .expect("personagem");
        sqlx::query("INSERT INTO portal.market_wallet (account_id, balance) VALUES ($1, 10000)")
            .bind(conta)
            .execute(&setup)
            .await
            .expect("carteira");
        contas.push((conta, personagem));
    }
    let (vendedor, personagem_vendedor) = contas[0];
    let (comprador, personagem_comprador) = contas[1];
    sqlx::query(
        "INSERT INTO game.character_item (character_id, slot, item_index, qty)
         VALUES ($1, 12, $2, 1)",
    )
    .bind(personagem_vendedor)
    .bind(item)
    .execute(&setup)
    .await
    .expect("item na mochila");

    let anuncio = pedir(
        &banco,
        "POST",
        "/portal-market/listings",
        &format!(
            r#"{{"account_id":{vendedor},"character_id":{personagem_vendedor},"slot":12,"qty":1,"price":100,"kind":"venda","idempotency_key":"anuncio-de-teste-01"}}"#
        ),
    )
    .await;
    assert_eq!(anuncio.status, 201, "{}", anuncio.corpo);
    let anuncio_id: i64 = campo(&anuncio.corpo, "id").parse().expect("id do anúncio");

    let lista = pedir(&banco, "GET", "/portal-market/listings", "").await;
    assert_eq!(lista.status, 200, "{}", lista.corpo);
    assert!(lista.corpo.contains("venda"), "{}", lista.corpo);

    let ficha = pedir(
        &banco,
        "GET",
        &format!("/portal-market/listings/{anuncio_id}"),
        "",
    )
    .await;
    assert_eq!(ficha.status, 200, "{}", ficha.corpo);

    for caminho in [
        format!("/portal-market/accounts/{vendedor}/listings"),
        format!("/portal-market/accounts/{vendedor}/wallet"),
        format!("/portal-market/accounts/{vendedor}/ledger"),
        format!("/portal-market/accounts/{vendedor}/reputation"),
        format!("/portal-market/accounts/{vendedor}/notifications"),
        format!("/portal-market/accounts/{vendedor}/disputes"),
        "/portal-market/disputes".to_string(),
    ] {
        let resposta = pedir(&banco, "GET", &caminho, "").await;
        assert_eq!(resposta.status, 200, "{caminho}: {}", resposta.corpo);
    }

    let compra = pedir(
        &banco,
        "POST",
        &format!("/portal-market/listings/{anuncio_id}/purchase"),
        &format!(
            r#"{{"account_id":{comprador},"character_id":{personagem_comprador},"idempotency_key":"compra-de-teste-01"}}"#
        ),
    )
    .await;
    assert_eq!(compra.status, 201, "{}", compra.corpo);
    let transacao: i64 = campo(&compra.corpo, "transaction_id")
        .parse()
        .expect("transação");

    let avaliacao = pedir(
        &banco,
        "POST",
        &format!("/portal-market/transactions/{transacao}/reviews"),
        &format!(r#"{{"account_id":{comprador},"rating":5,"comment":"tudo certo"}}"#),
    )
    .await;
    assert_eq!(avaliacao.status, 201, "{}", avaliacao.corpo);
    let avaliacao_id: i64 = campo(&avaliacao.corpo, "id").parse().expect("avaliação");

    let oculta = pedir(
        &banco,
        "PATCH",
        &format!("/portal-market/reviews/{avaliacao_id}"),
        r#"{"hidden":true}"#,
    )
    .await;
    assert_eq!(oculta.status, 200, "{}", oculta.corpo);

    let disputa = pedir(
        &banco,
        "POST",
        &format!("/portal-market/transactions/{transacao}/disputes"),
        &format!(
            r#"{{"account_id":{comprador},"reason_code":"divergente","description":"item divergente do anúncio"}}"#
        ),
    )
    .await;
    assert_eq!(disputa.status, 201, "{}", disputa.corpo);
    let disputa_id: i64 = campo(&disputa.corpo, "id").parse().expect("disputa");

    let decidida = pedir(
        &banco,
        "POST",
        &format!("/portal-market/disputes/{disputa_id}/decision"),
        r#"{"person_id":1,"resolution":"resolvida_vendedor"}"#,
    )
    .await;
    assert_eq!(decidida.status, 200, "{}", decidida.corpo);

    let vencidos = pedir(&banco, "POST", "/portal-market/close-expired", "").await;
    assert_eq!(vencidos.status, 200, "{}", vencidos.corpo);

    let lidas = pedir(
        &banco,
        "POST",
        &format!("/portal-market/accounts/{comprador}/notifications/read"),
        "",
    )
    .await;
    assert_eq!(lidas.status, 200, "{}", lidas.corpo);
}

#[tokio::test]
async fn corpo_fora_do_contrato_e_400_sem_escrita() {
    let _guarda = SERIAL.lock().await;
    let (_setup, banco) = preparar().await;

    let resposta = pedir(&banco, "POST", "/portal-persons", r#"{"email":"x"}"#).await;
    assert_eq!(resposta.status, 400, "{}", resposta.corpo);

    let anuncio = pedir(
        &banco,
        "POST",
        "/portal-market/listings",
        r#"{"account_id":1,"character_id":1,"slot":0,"qty":1,"price":0,"kind":"troca","idempotency_key":"curta"}"#,
    )
    .await;
    assert_eq!(anuncio.status, 400, "{}", anuncio.corpo);
}
