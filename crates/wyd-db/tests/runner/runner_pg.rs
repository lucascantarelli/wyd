//! Alvo `runner_pg` — a porta `AdaptadorPostgres` real contra PostgreSQL 17 (`CAP-37`).
//!
//! Contrato: `planejamento-0.1.0/wyd-db/src/migrate/spec.md` §13, `proposta-alvo-pgadapter.md`
//! (`Q-ALVO-1` = A1, `Q-ALVO-2` = B1, `Q-ALVO-3` = papel de teste, decididas em 2026-11-25) e
//! `specs/regras/capacidades.md` (`CAP-37`, `RNF-DB-002`).
//!
//! A série real é contígua desde 2026-12-03 (hoje 39 arquivos); o alvo continua aplicando uma
//! **fixture contígua** de quatro arquivos para isolar a porta do conteúdo da série. O que ele prova
//! não depende de qual série roda: ledger real, transação por arquivo, `search_path = ''`, drift e o
//! advisory lock em duas sessões. A série materializada é provada por
//! `tests/sistema/reversibilidade_pg.rs`.
//!
//! O banco vem de `WYD_DB_TEST_URL`, com TCP em loopback e o papel `wyd_migrator` com `LOGIN` — o
//! preflight do runner recusa outro papel. Sem a variável o alvo **falha**, não se ignora.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use wyd_db::migracao::adaptador::fonte_arquivo::FonteArquivo;
use wyd_db::migracao::adaptador::postgres::AdaptadorPostgres;
use wyd_db::migracao::configuracao::{ConfiguracaoMigracao, LOCK_TIMEOUT_DEFAULT};
use wyd_db::migracao::erro::ErroMigracao;
use wyd_db::migracao::porta::Trava;
use wyd_db::migracao::serie::plano::TipoDesvio;
use wyd_db::migracao::serie::versao::Versao;
use wyd_db::migracao::{Alvo, Comando, Relatorio};

/// Os testes compartilham um banco só; a execução paralela embaralharia o `reset`.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn url() -> String {
    std::env::var("WYD_DB_TEST_URL").unwrap_or_else(|_| {
        panic!(
            "WYD_DB_TEST_URL não definida: o alvo `runner_pg` precisa de PostgreSQL 17 em \
             `127.0.0.1` e do papel `wyd_migrator` com LOGIN"
        )
    })
}

async fn pool() -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect(&url())
        .await
        .expect("pool de teste")
}

fn fixture(nome: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("resources")
        .join(nome)
}

fn config(nome: &str) -> ConfiguracaoMigracao {
    ConfiguracaoMigracao::new(url().parse().expect("DSN de teste"), fixture(nome))
}

fn config_em(dir: &Path) -> ConfiguracaoMigracao {
    ConfiguracaoMigracao::new(url().parse().expect("DSN de teste"), dir.to_path_buf())
}

/// Copia a fixture contígua para um diretório descartável, para poder alterá-la.
fn copiar_fixture(destino: &Path) {
    for entrada in std::fs::read_dir(fixture("fixture")).expect("fixture") {
        let caminho = entrada.expect("entrada").path();
        let nome = caminho.file_name().expect("nome do arquivo");
        std::fs::copy(&caminho, destino.join(nome)).expect("cópia da fixture");
    }
}

/// Troca **um** byte do arquivo e confere que só um mudou.
fn alterar_um_byte(caminho: &Path) {
    let original = std::fs::read_to_string(caminho).expect("leitura do arquivo");
    let alterado = original.replacen("total", "totaL", 1);
    assert_ne!(original, alterado, "o arquivo precisa conter `total`");
    assert_eq!(alterado.len(), original.len(), "o tamanho não muda");
    let diferentes = original
        .as_bytes()
        .iter()
        .zip(alterado.as_bytes())
        .filter(|(antes, depois)| antes != depois)
        .count();
    assert_eq!(diferentes, 1, "exatamente um byte diferente");
    std::fs::write(caminho, alterado).expect("gravação do arquivo alterado");
}

async fn apagar() {
    let pool = pool().await;
    sqlx::raw_sql(
        "DROP SCHEMA IF EXISTS fixture CASCADE; \
         DROP TABLE IF EXISTS public.schema_migrations;",
    )
    .execute(&pool)
    .await
    .expect("limpeza do banco de teste");
    pool.close().await;
}

async fn contar_ledger() -> i64 {
    let pool = pool().await;
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM public.schema_migrations")
        .fetch_one(&pool)
        .await
        .expect("contagem do ledger");
    pool.close().await;
    total
}

async fn existe(objeto: &str) -> bool {
    let pool = pool().await;
    let achado: Option<String> = sqlx::query_scalar("SELECT to_regclass($1)::text")
        .bind(objeto)
        .fetch_one(&pool)
        .await
        .expect("to_regclass");
    pool.close().await;
    achado.is_some()
}

/// Um comando do runner num adapter próprio, fechado ao fim — como faz o binário.
async fn rodar(cfg: &ConfiguracaoMigracao, command: Comando) -> Result<Relatorio, ErroMigracao> {
    let adapter = AdaptadorPostgres::from_config(cfg).await.expect("adapter");
    let fonte = FonteArquivo::new(cfg.dir().to_path_buf());
    let resultado = wyd_db::migracao::executar(command, &adapter, &fonte).await;
    adapter.close().await;
    resultado
}

async fn aplicar(cfg: &ConfiguracaoMigracao) -> Result<Relatorio, ErroMigracao> {
    let adapter = AdaptadorPostgres::from_config(cfg).await.expect("adapter");
    let fonte = FonteArquivo::new(cfg.dir().to_path_buf());
    let resultado =
        wyd_db::migracao::executar(Comando::Aplicar { dry_run: false }, &adapter, &fonte).await;
    adapter.close().await;
    resultado
}

#[tokio::test]
async fn apply_grava_ledger_real_e_e_idempotente() {
    let _serial = SERIAL.lock().await;
    apagar().await;
    let cfg = config("fixture");

    let primeiro = aplicar(&cfg).await.expect("primeiro apply");
    assert_eq!(primeiro.applied.len(), 4, "a fixture tem quatro arquivos");
    assert_eq!(contar_ledger().await, 4);

    let pool = pool().await;
    let checksum: String =
        sqlx::query_scalar("SELECT checksum FROM public.schema_migrations WHERE version = 1")
            .fetch_one(&pool)
            .await
            .expect("checksum da versão 1");
    let slug: String =
        sqlx::query_scalar("SELECT slug FROM public.schema_migrations WHERE version = 1")
            .fetch_one(&pool)
            .await
            .expect("slug da versão 1");
    pool.close().await;
    assert_eq!(checksum.len(), 64, "checksum em hexadecimal de 64 dígitos");
    assert_eq!(slug, "fixture_base");

    let segundo = aplicar(&cfg).await.expect("segundo apply");
    assert!(segundo.applied.is_empty(), "nada a reaplicar");
    assert_eq!(segundo.skipped, 4);
    assert_eq!(contar_ledger().await, 4, "reaplicar não duplica ledger");
}

#[tokio::test]
async fn arquivo_que_falha_nao_commita_parcial() {
    let _serial = SERIAL.lock().await;
    apagar().await;
    let cfg = config("fixture_falha");

    let erro = aplicar(&cfg)
        .await
        .expect_err("o segundo arquivo divide por zero");
    assert!(
        matches!(&erro, ErroMigracao::Sql { version, .. } if version.get() == 2),
        "esperava falha na versão 2; veio: {erro}"
    );
    assert_eq!(erro.exit_code(), 5);
    assert!(
        matches!(&erro, ErroMigracao::Sql { slug, .. } if slug.as_str() == "fixture_falha"),
        "o erro precisa nomear o slug; veio: {erro}"
    );
    assert!(
        erro.to_string().contains("0002_fixture_falha"),
        "o Display precisa carregar versão e slug: {erro}"
    );

    assert_eq!(contar_ledger().await, 1, "só a versão 1 commitou");
    assert!(
        !existe("fixture.meio").await,
        "o DDL da versão 2 precisa ter sido desfeito pelo rollback"
    );
    assert!(existe("fixture.base").await, "a versão 1 continua aplicada");
}

#[tokio::test]
async fn drift_de_checksum_reprova_status_e_apply() {
    let _serial = SERIAL.lock().await;
    apagar().await;
    let cfg = config("fixture");
    aplicar(&cfg).await.expect("apply inicial");

    let pool = pool().await;
    sqlx::query("UPDATE public.schema_migrations SET checksum = repeat('0', 64) WHERE version = 2")
        .execute(&pool)
        .await
        .expect("checksum divergente");
    pool.close().await;

    let adapter = AdaptadorPostgres::from_config(&cfg).await.expect("adapter");
    let fonte = FonteArquivo::new(cfg.dir().to_path_buf());
    let erro = wyd_db::migracao::executar(Comando::Situacao { check: true }, &adapter, &fonte)
        .await
        .expect_err("drift precisa reprovar o status");
    match &erro {
        ErroMigracao::Desvio(achados) => {
            assert_eq!(achados.len(), 1, "só a versão 2 divergiu");
            assert_eq!(achados[0].version.get(), 2);
            assert_eq!(achados[0].kind, TipoDesvio::SomaVerificacao);
        }
        outro => panic!("esperava Desvio; veio: {outro}"),
    }
    assert_eq!(erro.exit_code(), 4);

    let erro = wyd_db::migracao::executar(Comando::Aplicar { dry_run: false }, &adapter, &fonte)
        .await
        .expect_err("apply com drift não pode escrever");
    assert!(matches!(erro, ErroMigracao::Desvio(_)));
    adapter.close().await;
    assert_eq!(
        contar_ledger().await,
        4,
        "o apply recusado não alterou o ledger"
    );
}

#[tokio::test]
async fn drift_de_um_byte_no_arquivo_reprova_com_codigo_4() {
    let _serial = SERIAL.lock().await;
    apagar().await;

    let serie = tempfile::tempdir().expect("diretório descartável da série");
    copiar_fixture(serie.path());
    let cfg = config_em(serie.path());
    assert_eq!(aplicar(&cfg).await.expect("apply inicial").applied.len(), 4);

    alterar_um_byte(&serie.path().join("0003_fixture_view.sql"));

    let adapter = AdaptadorPostgres::from_config(&cfg).await.expect("adapter");
    let fonte = FonteArquivo::new(cfg.dir().to_path_buf());
    let erro = wyd_db::migracao::executar(Comando::Situacao { check: true }, &adapter, &fonte)
        .await
        .expect_err("um byte a mais no arquivo aplicado precisa reprovar o status");
    match &erro {
        ErroMigracao::Desvio(achados) => {
            assert_eq!(achados.len(), 1, "só a versão 3 mudou");
            assert_eq!(achados[0].version.get(), 3);
            assert_eq!(achados[0].kind, TipoDesvio::SomaVerificacao);
        }
        outro => panic!("esperava Desvio; veio: {outro}"),
    }
    assert_eq!(erro.exit_code(), 4);

    let erro = wyd_db::migracao::executar(Comando::Aplicar { dry_run: false }, &adapter, &fonte)
        .await
        .expect_err("apply com drift não pode escrever");
    assert!(matches!(erro, ErroMigracao::Desvio(_)));
    adapter.close().await;
    assert_eq!(
        contar_ledger().await,
        4,
        "o apply recusado não alterou o ledger"
    );
}

#[tokio::test]
async fn down_ate_vazio_esquece_o_ledger() {
    let _serial = SERIAL.lock().await;
    apagar().await;
    let cfg = config("fixture");
    aplicar(&cfg).await.expect("apply inicial");

    let adapter = AdaptadorPostgres::from_config(&cfg).await.expect("adapter");
    let fonte = FonteArquivo::new(cfg.dir().to_path_buf());
    let relatorio =
        wyd_db::migracao::executar(Comando::Reverter { to: Alvo::Vazia }, &adapter, &fonte)
            .await
            .expect("down até o vazio");
    adapter.close().await;

    assert_eq!(
        relatorio.applied.len(),
        4,
        "as quatro versões foram desfeitas"
    );
    assert_eq!(
        contar_ledger().await,
        0,
        "o ledger esquece o que foi desfeito"
    );
    assert!(!existe("fixture.item").await, "a tabela sumiu");
    assert!(!existe("fixture.item_contagem").await, "a view sumiu");
    assert!(
        !existe("fixture.ix_fixture_item_nome").await,
        "o índice sumiu"
    );

    let reaplicado = aplicar(&cfg).await.expect("apply seguinte ao reset");
    assert_eq!(
        reaplicado.applied.len(),
        4,
        "o apply seguinte reaplica tudo"
    );
    assert_eq!(
        contar_ledger().await,
        4,
        "o ledger volta a ter quatro linhas"
    );
    assert!(existe("fixture.item").await, "a tabela voltou");
    assert!(existe("fixture.item_contagem").await, "a view voltou");
    assert!(
        existe("fixture.ix_fixture_item_nome").await,
        "o índice voltou"
    );
    let itens: i64 = {
        let pool = pool().await;
        let total = sqlx::query_scalar("SELECT count(*) FROM fixture.item")
            .fetch_one(&pool)
            .await
            .expect("contagem de itens");
        pool.close().await;
        total
    };
    assert_eq!(itens, 2, "o seed da fixture roda de novo, uma vez só");
}

#[tokio::test]
async fn cap37_segunda_execucao_espera_no_advisory_lock() {
    let _serial = SERIAL.lock().await;
    apagar().await;
    let cfg = config("fixture");

    let dono = AdaptadorPostgres::from_config(&cfg)
        .await
        .expect("adapter dono do lock");
    dono.acquire(Duration::from_secs(1))
        .await
        .expect("lock do primeiro processo");

    let espera = AdaptadorPostgres::from_config(&cfg)
        .await
        .expect("adapter concorrente");
    let fonte = FonteArquivo::new(cfg.dir().to_path_buf());
    let inicio = Instant::now();
    let erro = wyd_db::migracao::executar(Comando::Aplicar { dry_run: false }, &espera, &fonte)
        .await
        .expect_err("a segunda execução precisa falhar enquanto o lock está tomado");
    let decorrido = inicio.elapsed();

    assert!(
        matches!(&erro, ErroMigracao::LockBusy { waited } if *waited == LOCK_TIMEOUT_DEFAULT),
        "esperava LockBusy em {:?}; veio: {erro}",
        LOCK_TIMEOUT_DEFAULT
    );
    assert_eq!(erro.exit_code(), 3);
    assert!(
        decorrido < Duration::from_secs(15),
        "a espera de {decorrido:?} não pode pendurar a execução"
    );
    assert!(
        !existe("public.schema_migrations").await,
        "a execução concorrente não pode nem preparar o ledger"
    );

    dono.close().await;
    let relatorio =
        wyd_db::migracao::executar(Comando::Aplicar { dry_run: false }, &espera, &fonte)
            .await
            .expect("liberado o lock, a execução concorrente aplica");
    espera.close().await;
    assert_eq!(relatorio.applied.len(), 4);
    assert!(
        relatorio.lock_wait.is_some(),
        "o resumo do apply precisa carregar o tempo de lock"
    );
    assert_eq!(relatorio.drift_counts().total, 0);
}

/// Nome do teste que reexecuta a si mesmo como segundo processo.
const DOIS_PROCESSOS: &str = "dois_processos_o_segundo_espera_no_lock_e_termina_sem_aplicar";

/// Marca o processo filho: quem a lê executa o `apply` e termina.
const FILHO: &str = "WYD_RUNNER_PG_FILHO";

/// Espera do filho: curta de propósito, para o alvo não pagar os 10 s padrão.
const ESPERA_FILHO: Duration = Duration::from_secs(2);

/// Executa o próprio binário de teste como **outro processo**.
///
/// O filtro é por substring, sem `--exact`: o nome completo do teste carrega o módulo
/// (`runner_pg::…`), e o filtro exato deixava o filho rodar zero teste e sair com código 0.
fn executar_em_outro_processo() -> std::process::Output {
    std::process::Command::new(std::env::current_exe().expect("binário de teste"))
        .args([DOIS_PROCESSOS, "--nocapture", "--test-threads=1"])
        .env(FILHO, "1")
        .output()
        .expect("segundo processo")
}

fn saida(output: &std::process::Output) -> String {
    format!(
        "código={:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// A série que o produto aplica — lida do crate, não uma fixture.
fn serie_real() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations")
}

async fn limpar_serie_real() {
    let pool = pool().await;
    sqlx::raw_sql(
        "DROP SCHEMA IF EXISTS content, game, portal, ops CASCADE; \
         DROP TABLE IF EXISTS public.schema_migrations;",
    )
    .execute(&pool)
    .await
    .expect("limpeza da série real");
    pool.close().await;
}

/// `(linhas do ledger, maior versão lida)` — a versão vem da tabela, não da contagem de arquivos.
async fn ledger() -> (i64, i32) {
    let pool = pool().await;
    let (total, maior): (i64, Option<i32>) =
        sqlx::query_as("SELECT count(*), max(version) FROM public.schema_migrations")
            .fetch_one(&pool)
            .await
            .expect("leitura do ledger");
    pool.close().await;
    (total, maior.unwrap_or(0))
}

/// Versão de conteúdo, ou `None` quando `0001` foi desfeita (a tabela não existe).
async fn content_version() -> Option<i32> {
    let pool = pool().await;
    let tabela: Option<String> =
        sqlx::query_scalar("SELECT to_regclass('content.content_version')::text")
            .fetch_one(&pool)
            .await
            .expect("to_regclass de content_version");
    if tabela.is_none() {
        pool.close().await;
        return None;
    }
    let versao: Option<i32> =
        sqlx::query_scalar("SELECT version FROM content.content_version WHERE id = 1")
            .fetch_optional(&pool)
            .await
            .expect("leitura de content_version")
            .flatten();
    pool.close().await;
    versao
}

/// A série viva, aplicada pelo **runner** num banco vazio: `up` do zero, reaplicação idempotente,
/// reversão para a versão anterior e volta, e `down` até o vazio.
///
/// A versão que o banco declara é lida de `public.schema_migrations`; a asserção é o número da
/// série (`0035`) e não `count(*)` de arquivos. Um arquivo faltando, uma versão errada ou uma
/// reversão que não desfaz o que aplicou reprovam aqui — e este alvo roda no job `coverage-db`.
/// Desde a renumeração de `B3` a série **não** carrega dado: `content_version` vem de
/// `seeds/conteudo.sql`, e o runner só cria estrutura.
#[tokio::test]
async fn serie_viva_aplica_do_zero_declara_versao_e_volta_pela_reversao() {
    let _serial = SERIAL.lock().await;
    limpar_serie_real().await;
    let cfg = config_em(&serie_real());

    let primeiro = aplicar(&cfg).await.expect("apply da série viva");
    assert_eq!(
        primeiro.applied.len(),
        43,
        "a série viva tem 43 arquivos; aplicadas: {:?}",
        primeiro.applied
    );
    assert_eq!(primeiro.pending, 0);
    assert_eq!(ledger().await, (43, 43), "o ledger declara a versão 43");
    assert_eq!(
        content_version().await,
        None,
        "a série não carrega dado: `content_version` é da seed, não do `up`"
    );

    // Idempotência no ponto em que o projeto a exige: arquivo aplicado é pulado, ledger não duplica.
    let segundo = aplicar(&cfg).await.expect("reaplicação da série viva");
    assert!(segundo.applied.is_empty(), "nada a reaplicar");
    assert_eq!(segundo.skipped, 43, "os 43 arquivos são pulados");
    assert_eq!(ledger().await, (43, 43), "reaplicar não duplica o ledger");

    // Reversão para a versão anterior e de volta: `0043` (vínculo Mortal↔Arch) sai e volta.
    // Cada comando usa um adapter próprio: o `AdaptadorPostgres` segura o advisory lock até ser fechado,
    // e o pool do lock tem uma conexão só.
    let voltar = rodar(
        &cfg,
        Comando::Reverter {
            to: Alvo::Versao(Versao::new(42).expect("versão 42")),
        },
    )
    .await
    .expect("down até 42");
    assert_eq!(voltar.applied.len(), 1, "só a 0043 é desfeita");
    assert_eq!(ledger().await, (42, 42), "o ledger para em 42");

    let volta = rodar(&cfg, Comando::Aplicar { dry_run: false })
        .await
        .expect("apply de 0043 de volta");
    assert_eq!(
        volta
            .applied
            .iter()
            .map(|versao| versao.get())
            .collect::<Vec<_>>(),
        vec![43],
        "só a 0043 volta"
    );
    assert_eq!(ledger().await, (43, 43));

    let vazio = rodar(&cfg, Comando::Reverter { to: Alvo::Vazia })
        .await
        .expect("down até o vazio");
    assert_eq!(vazio.applied.len(), 43, "os 43 arquivos são desfeitos");
    assert_eq!(ledger().await, (0, 0), "o ledger esquece a série");
    assert_eq!(
        content_version().await,
        None,
        "o `down` até o vazio remove a tabela de `content_version`"
    );
}

/// DoD da `WYDDB-030`: com o advisory lock tomado por um processo, o outro espera o tempo
/// configurado, devolve código 3 e **não** aplica; depois, o mesmo processo termina sem aplicar.
#[tokio::test]
async fn dois_processos_o_segundo_espera_no_lock_e_termina_sem_aplicar() {
    if std::env::var_os(FILHO).is_some() {
        let cfg = config("fixture")
            .with_lock_timeout(ESPERA_FILHO)
            .expect("timeout do filho dentro da faixa");
        let codigo = match aplicar(&cfg).await {
            Ok(relatorio) => {
                println!("aplicadas={}", relatorio.applied.len());
                0
            }
            Err(erro) => {
                println!("erro={erro}");
                i32::from(erro.exit_code())
            }
        };
        std::process::exit(codigo);
    }

    let _serial = SERIAL.lock().await;
    apagar().await;
    let cfg = config("fixture");

    // Processo 1: já está migrando, com o advisory lock tomado.
    let dono = AdaptadorPostgres::from_config(&cfg)
        .await
        .expect("adapter do dono");
    dono.acquire(ESPERA_FILHO)
        .await
        .expect("lock do processo que aplica");

    // Processo 2: espera e desiste sem aplicar.
    let bloqueado = executar_em_outro_processo();
    assert_eq!(bloqueado.status.code(), Some(3), "{}", saida(&bloqueado));
    assert!(
        !existe("public.schema_migrations").await,
        "o processo que esperou não pode nem preparar o ledger"
    );

    // O processo 1 aplica; ao soltar o lock, o 2 volta e termina sem aplicar.
    dono.close().await;
    assert_eq!(
        aplicar(&cfg)
            .await
            .expect("apply do processo 1")
            .applied
            .len(),
        4
    );
    assert_eq!(contar_ledger().await, 4);

    let depois = executar_em_outro_processo();
    assert_eq!(depois.status.code(), Some(0), "{}", saida(&depois));
    assert!(
        String::from_utf8_lossy(&depois.stdout).contains("aplicadas=0"),
        "o segundo processo não pode reaplicar: {}",
        saida(&depois)
    );
    assert_eq!(contar_ledger().await, 4, "o ledger não ganhou linha nova");
}
