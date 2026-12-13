//! Alvo `unidade_migrate` — comportamento da camada pura do runner, sem banco.
//!
//! O alvo `lib` não entra no recorte do job `coverage-db`: os módulos
//! `#[cfg(test)]` do `src` não são compilados quando a biblioteca é ligada a um
//! alvo de integração. Por isso os mesmos contratos são exercitados aqui, pela
//! API pública, e não só pelos testes internos de cada módulo.
//!
//! Escopo: `Versao`, `Slug`, `SomaVerificacao`, `Sql`, `parse`, `ConjuntoMigracoes`, `Dsn`,
//! `ConfiguracaoMigracao`, os mapas de código de saída e as mensagens de `ErroMigracao`
//! e `ErroProvisionamento`. O runner com portas e o PostgreSQL ficam em `runner_pg`,
//! `provision_pg` e nos alvos de sistema.

use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

use wyd_db::dsn::{Dsn, DsnError};
use wyd_db::migracao::adaptador::fonte_arquivo::FonteArquivo;
use wyd_db::migracao::configuracao::{ConfiguracaoMigracao, LOCK_TIMEOUT_MAX, LOCK_TIMEOUT_MIN};
use wyd_db::migracao::erro::{ConfigError, ConnectError, ErroMigracao};
use wyd_db::migracao::porta::{ErroFonte, ErroHistorico, ErroSql, Fonte};
use wyd_db::migracao::serie::arquivo::NameReason;
use wyd_db::migracao::serie::{
    parse, ConjuntoMigracoes, ErroConjunto, FileError, Slug, SlugError, SomaVerificacao,
    SomaVerificacaoError, Sql, SqlTextError, Versao, VersaoError,
};
use wyd_db::provisionamento::{ErroConfiguracaoProvisionamento, ErroProvisionamento};

fn versao(valor: u32) -> Versao {
    Versao::new(valor).expect("versão não nula")
}

#[test]
fn versao_recusa_zero_e_texto_que_nao_e_inteiro() {
    assert_eq!(Versao::new(0), Err(VersaoError::Zero));
    assert_eq!(
        Versao::new(0).expect_err("zero").to_string(),
        "versão zero não existe"
    );
    for texto in ["", "-1", " 7", "abc", "1e3"] {
        assert_eq!(
            texto.parse::<Versao>(),
            Err(VersaoError::NotANumber),
            "{texto:?}"
        );
    }
    assert_eq!("1234567890".parse::<Versao>(), Err(VersaoError::TooLarge));
    assert_eq!(
        VersaoError::NotANumber.to_string(),
        "versão precisa ser um inteiro positivo"
    );
    assert_eq!(VersaoError::TooLarge.to_string(), "versão maior que u32");
}

#[test]
fn versao_ordena_numericamente_e_imprime_com_quatro_digitos() {
    assert_eq!("0007".parse::<Versao>().expect("versão").get(), 7);
    assert_eq!(Versao::from_str("42").expect("versão").to_string(), "0042");
    assert!(versao(9) < versao(10));
    assert!(versao(200) > versao(199));
}

#[test]
fn slug_recusa_cada_regra_e_explica_qual_falhou() {
    assert_eq!(Slug::new(""), Err(SlugError::Empty));
    assert_eq!(
        Slug::new(&"a".repeat(61)),
        Err(SlugError::TooLong { len: 61, max: 60 })
    );
    assert_eq!(Slug::new("1game"), Err(SlugError::LeadingDigit));
    assert_eq!(
        Slug::new("Game"),
        Err(SlugError::InvalidChar { ch: 'G', index: 0 })
    );
    assert_eq!(
        Slug::new("_game"),
        Err(SlugError::InvalidChar { ch: '_', index: 0 })
    );
    assert_eq!(
        Slug::new("game-session"),
        Err(SlugError::InvalidChar { ch: '-', index: 4 })
    );
    assert_eq!(
        Slug::new("game__session"),
        Err(SlugError::DoubleUnderscore { index: 4 })
    );
    assert_eq!(Slug::new("game_"), Err(SlugError::TrailingUnderscore));
    assert_eq!(
        Slug::new("ação"),
        Err(SlugError::InvalidChar { ch: 'ç', index: 1 })
    );

    assert_eq!(SlugError::Empty.to_string(), "slug vazio");
    assert_eq!(
        SlugError::TooLong { len: 61, max: 60 }.to_string(),
        "slug com 61 caracteres; máximo 60"
    );
    assert_eq!(
        SlugError::LeadingDigit.to_string(),
        "slug não pode começar por dígito"
    );
    assert_eq!(
        SlugError::DoubleUnderscore { index: 4 }.to_string(),
        "underscore duplicado na posição 4"
    );
    assert_eq!(
        SlugError::TrailingUnderscore.to_string(),
        "slug não pode terminar em underscore"
    );
    assert_eq!(
        Slug::new("ação").expect_err("acento").to_string(),
        "caractere inválido 'ç' na posição 1"
    );
}

#[test]
fn slug_aceita_nome_de_tabela_e_os_limites() {
    for raw in ["ops", "server_channel", "character_learned_skill"] {
        let slug = Slug::new(raw).expect("slug");
        assert_eq!(slug.as_str(), raw);
        assert_eq!(slug.to_string(), raw);
        assert_eq!(slug.as_ref(), raw);
        assert_eq!(raw.parse::<Slug>().expect("fromstr"), slug);
    }
    let limite = "a".repeat(60);
    assert_eq!(Slug::new(&limite).expect("60").as_str(), limite);
}

#[test]
fn checksum_normaliza_crlf_e_ignora_um_newline_final() {
    assert_eq!(SomaVerificacao::of(b"a\r\n"), SomaVerificacao::of(b"a\n"));
    assert_eq!(SomaVerificacao::of(b"a\n"), SomaVerificacao::of(b"a"));
    assert_ne!(SomaVerificacao::of(b"a\n\n"), SomaVerificacao::of(b"a\n"));
    assert_ne!(SomaVerificacao::of(b"a\r"), SomaVerificacao::of(b"a"));
    assert_ne!(SomaVerificacao::of(b"a"), SomaVerificacao::of(b"b"));

    let vazio = SomaVerificacao::of(b"");
    assert_eq!(vazio.to_string().len(), 64);
    assert_eq!(vazio.as_bytes().len(), 32);
    assert_eq!(vazio.as_ref().len(), 32);
    let debug = format!("{vazio:?}");
    assert!(debug.starts_with("SomaVerificacao("), "{debug}");
    assert!(debug.len() > "SomaVerificacao(".len() + 8, "{debug}");
}

#[test]
fn checksum_parse_so_aceita_hexadecimal_minusculo_de_64() {
    let original = SomaVerificacao::of(b"x");
    let texto = original.to_string();
    assert_eq!(
        texto.parse::<SomaVerificacao>().expect("roundtrip"),
        original
    );
    assert_eq!(
        "ab".parse::<SomaVerificacao>(),
        Err(SomaVerificacaoError::Length { found: 2 })
    );
    assert_eq!(
        format!("{}A", &texto[..63]).parse::<SomaVerificacao>(),
        Err(SomaVerificacaoError::NotLowercaseHex { index: 63 })
    );
    assert_eq!(
        format!("{}z", &texto[..63]).parse::<SomaVerificacao>(),
        Err(SomaVerificacaoError::NotHex { index: 63 })
    );

    assert_eq!(
        SomaVerificacaoError::Length { found: 2 }.to_string(),
        "checksum com 2 caracteres; esperado 64"
    );
    assert_eq!(
        SomaVerificacaoError::NotLowercaseHex { index: 63 }.to_string(),
        "checksum com maiúscula na posição 63"
    );
    assert_eq!(
        SomaVerificacaoError::NotHex { index: 63 }.to_string(),
        "checksum com caractere não hexadecimal na posição 63"
    );
}

#[test]
fn sql_recusa_vazio_controle_de_transacao_e_comentario_aberto() {
    for vazio in ["", "   ", "-- nada", "/* nada */"] {
        assert_eq!(vazio.parse::<Sql>(), Err(SqlTextError::Empty), "{vazio:?}");
    }
    for (texto, palavra) in [
        ("COMMIT;", "COMMIT"),
        ("begin;", "BEGIN"),
        ("ROLLBACK;", "ROLLBACK"),
        ("savepoint s1;", "SAVEPOINT"),
        ("SELECT 1; begin;", "BEGIN"),
    ] {
        assert_eq!(
            texto.parse::<Sql>(),
            Err(SqlTextError::TransactionControl { keyword: palavra }),
            "{texto}"
        );
    }
    assert_eq!(
        "SELECT 1; /* aberto".parse::<Sql>(),
        Err(SqlTextError::UnterminatedBlockComment)
    );
    assert_eq!(
        "SELECT 1 /* -- migrate:up */;".parse::<Sql>(),
        Err(SqlTextError::MarkerInSql)
    );
}

#[test]
fn sql_aceita_plpgsql_literais_e_comentarios() {
    for aceito in [
        "CREATE TABLE x (id INT);",
        "CREATE FUNCTION f() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RETURN NEW; END; $$;",
        "DO $$ BEGIN COMMIT; END $$;",
        "SET LOCAL search_path = '';",
        "INSERT INTO x VALUES ('COMMIT', 'it''s');",
        "SELECT 1; -- migrate:up",
        "$$ -- migrate:up $$",
        "CREATE TABLE beginning (id INT);",
        "SELECT $1;",
        "SELECT 1; /* aninhado /* fundo */ fim */",
    ] {
        assert!(aceito.parse::<Sql>().is_ok(), "{aceito}");
    }
    let sql: Sql = "SELECT 1;".parse().expect("sql");
    assert_eq!(sql.as_ref(), "SELECT 1;");
    assert_eq!(sql.to_string(), "SELECT 1;");
    assert_eq!(SqlTextError::Empty.to_string(), "trecho SQL vazio");
    assert_eq!(
        SqlTextError::MarkerInSql.to_string(),
        "marcador `-- migrate:` dentro do SQL"
    );
    assert_eq!(
        SqlTextError::TransactionControl { keyword: "COMMIT" }.to_string(),
        "controle de transação `COMMIT` dentro do arquivo"
    );
    assert_eq!(
        SqlTextError::UnterminatedBlockComment.to_string(),
        "comentário de bloco não fechado"
    );
}

const OK: &str =
    "-- header\n\n-- migrate:up\nCREATE TABLE x (id INT);\n-- migrate:down\nDROP TABLE x;\n";

#[test]
fn parser_de_arquivo_aceita_as_duas_formas_de_nome() {
    let atual = parse("0001_bootstrap", OK).expect("migration");
    assert_eq!(atual.version.get(), 1);
    assert_eq!(atual.slug.as_str(), "bootstrap");
    assert_eq!(atual.up.as_ref(), "CREATE TABLE x (id INT);\n");
    assert_eq!(atual.down.as_ref(), "DROP TABLE x;\n");

    let legado = parse("0001-bootstrap", OK).expect("separador legado");
    assert_eq!(legado.version.get(), 1);

    let crlf = parse(
        "0001_x",
        "-- migrate:up\r\nSELECT 1;\r\n-- migrate:down\r\nSELECT 2;\r\n",
    )
    .expect("crlf");
    assert_eq!(crlf.up.as_ref(), "SELECT 1;\r\n");
}

#[test]
fn parser_recusa_nome_fora_do_padrao() {
    for (stem, esperado) in [
        ("0001", NameReason::NoSeparator),
        ("1_bootstrap", NameReason::BadVersaoDigits),
        ("00001_bootstrap", NameReason::BadVersaoDigits),
        ("abcd_bootstrap", NameReason::BadVersaoDigits),
        ("0001_", NameReason::MissingSlug),
    ] {
        assert_eq!(
            parse(stem, OK),
            Err(FileError::BadName {
                stem: stem.to_owned(),
                reason: esperado,
            }),
            "{stem}"
        );
    }
    assert_eq!(
        parse("0000_x", OK),
        Err(FileError::BadVersao(VersaoError::Zero))
    );
    assert!(matches!(
        parse("0001_Game", OK),
        Err(FileError::BadSlug(SlugError::InvalidChar { ch: 'G', .. }))
    ));
}

#[test]
fn parser_recusa_marcadores_e_corpos_invalidos() {
    let casos: Vec<(&str, FileError)> = vec![
        ("-- header\n", FileError::MissingUp),
        ("-- migrate:up\nSELECT 1;\n", FileError::MissingDown),
        (
            "-- migrate:down\nDROP TABLE x;\n",
            FileError::MarkerOutOfOrder,
        ),
        (
            "-- migrate:up\nSELECT 1;\n-- migrate:down\nSELECT 2;\n-- migrate:up\nSELECT 3;\n",
            FileError::DuplicateMarker {
                marker: "-- migrate:up",
            },
        ),
        (
            "-- migrate:up\nSELECT 1;\n-- migrate:down\nSELECT 2;\n-- migrate:down\nSELECT 3;\n",
            FileError::DuplicateMarker {
                marker: "-- migrate:down",
            },
        ),
        (
            "  -- migrate:up\nSELECT 1;\n-- migrate:down\nSELECT 2;\n",
            FileError::MarkerNotAlone { line: 1 },
        ),
        (
            "-- migrate:up\nSELECT 1;\n-- migrate:down extra\nSELECT 2;\n",
            FileError::MarkerNotAlone { line: 3 },
        ),
        (
            "SELECT 1;\n-- migrate:up\nSELECT 1;\n-- migrate:down\nSELECT 2;\n",
            FileError::HeaderNotComment { line: 1 },
        ),
        (
            "-- migrate:up\n\n-- migrate:down\nSELECT 1;\n",
            FileError::EmptySql { part: "up" },
        ),
        (
            "-- migrate:up\nSELECT 1;\n-- migrate:down\n\n",
            FileError::EmptySql { part: "down" },
        ),
        (
            "-- migrate:up\nCOMMIT;\n-- migrate:down\nSELECT 1;\n",
            FileError::Sql {
                part: "up",
                source: SqlTextError::TransactionControl { keyword: "COMMIT" },
            },
        ),
        (
            "-- migrate:up\nSELECT 1;\n-- migrate:down\nCOMMIT;\n",
            FileError::Sql {
                part: "down",
                source: SqlTextError::TransactionControl { keyword: "COMMIT" },
            },
        ),
    ];
    for (conteudo, esperado) in casos {
        assert_eq!(parse("0001_x", conteudo), Err(esperado), "{conteudo:?}");
    }
}

#[test]
fn mensagens_do_parser_identificam_o_arquivo_e_a_linha() {
    let casos: Vec<(FileError, &[&str])> = vec![
        (
            FileError::BadName {
                stem: "0001".to_owned(),
                reason: NameReason::NoSeparator,
            },
            &["0001", "NoSeparator"],
        ),
        (FileError::MissingUp, &["-- migrate:up"]),
        (FileError::MissingDown, &["-- migrate:down"]),
        (FileError::MarkerOutOfOrder, &["fora de ordem"]),
        (
            FileError::DuplicateMarker {
                marker: "-- migrate:down",
            },
            &["duplicado", "-- migrate:down"],
        ),
        (FileError::MarkerNotAlone { line: 7 }, &["sozinho", "7"]),
        (
            FileError::HeaderNotComment { line: 2 },
            &["antes do `up`", "2"],
        ),
        (FileError::EmptySql { part: "down" }, &["`down`", "vazio"]),
        (
            FileError::Sql {
                part: "up",
                source: SqlTextError::Empty,
            },
            &["`up`", "vazio"],
        ),
        (
            FileError::BadVersao(VersaoError::Zero),
            &["versão inválida"],
        ),
        (
            FileError::BadSlug(SlugError::TrailingUnderscore),
            &["slug inválido"],
        ),
    ];
    for (erro, trechos) in casos {
        let texto = erro.to_string();
        for trecho in trechos {
            assert!(texto.contains(trecho), "{texto:?} não contém {trecho:?}");
        }
    }
}

#[test]
fn serie_recusa_vazio_buraco_duplicata_e_arquivo_invalido() {
    assert_eq!(
        ConjuntoMigracoes::build(vec![]).map(|_| ()),
        Err(ErroConjunto::Empty)
    );
    assert_eq!(
        ConjuntoMigracoes::build(vec![("0002_second".to_owned(), OK.to_owned())]).map(|_| ()),
        Err(ErroConjunto::NotContiguous {
            expected: 1,
            found: 2
        })
    );
    assert_eq!(
        ConjuntoMigracoes::build(vec![
            ("0001_first".to_owned(), OK.to_owned()),
            ("0003_third".to_owned(), OK.to_owned()),
        ])
        .map(|_| ()),
        Err(ErroConjunto::NotContiguous {
            expected: 2,
            found: 3
        })
    );
    assert!(matches!(
        ConjuntoMigracoes::build(vec![
            ("0001_same".to_owned(), OK.to_owned()),
            ("0001_other".to_owned(), OK.to_owned()),
        ]),
        Err(ErroConjunto::DuplicateVersao { version: 1, .. })
    ));
    assert_eq!(
        ConjuntoMigracoes::build(vec![
            ("0001_same".to_owned(), OK.to_owned()),
            ("0002_same".to_owned(), OK.to_owned()),
        ])
        .map(|_| ()),
        Err(ErroConjunto::DuplicateSlug {
            slug: "same".to_owned(),
            versions: (1, 2),
        })
    );
    assert_eq!(
        ConjuntoMigracoes::build(vec![("0001_bad".to_owned(), "-- nada".to_owned())]).map(|_| ()),
        Err(ErroConjunto::File {
            file_name: "0001_bad.sql".to_owned(),
            source: FileError::MissingUp,
        })
    );
}

#[test]
fn serie_ordena_indexa_e_descreve_cada_erro() {
    let serie = ConjuntoMigracoes::build(vec![
        ("0003_tres".to_owned(), OK.to_owned()),
        ("0001_um".to_owned(), OK.to_owned()),
        ("0002_dois".to_owned(), OK.to_owned()),
    ])
    .expect("série");
    assert_eq!(serie.len(), 3);
    assert!(!serie.is_empty());
    assert_eq!(serie.last(), Some(versao(3)));
    assert_eq!(
        serie.versions().map(Versao::get).collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    assert_eq!(serie.iter().count(), 3);
    assert!(serie.get(versao(2)).is_some());
    assert!(serie.get(versao(9)).is_none());

    for (erro, trecho) in [
        (ErroConjunto::Empty, "série de migrations vazia"),
        (
            ErroConjunto::NotContiguous {
                expected: 2,
                found: 4,
            },
            "série não contígua: esperava 2, encontrou 4",
        ),
        (
            ErroConjunto::DuplicateVersao {
                version: 1,
                first: "0001_a.sql".to_owned(),
                second: "0001_b.sql".to_owned(),
            },
            "versão 1 duplicada em 0001_a.sql e 0001_b.sql",
        ),
        (
            ErroConjunto::DuplicateSlug {
                slug: "same".to_owned(),
                versions: (1, 2),
            },
            "slug same duplicado nas versões 1 e 2",
        ),
        (
            ErroConjunto::File {
                file_name: "0001_bad.sql".to_owned(),
                source: FileError::MissingDown,
            },
            "arquivo 0001_bad.sql: falta `-- migrate:down`",
        ),
    ] {
        assert_eq!(erro.to_string(), trecho);
    }
}

#[test]
fn dsn_aceita_os_dois_esquemas_e_nunca_imprime_o_valor() {
    for raw in [
        "postgres://u:segredo@h:5432/db",
        "postgresql://u@h/db",
        "postgres://",
    ] {
        let dsn: Dsn = raw.parse().expect("dsn");
        assert_eq!(dsn.as_str(), raw);
        assert_eq!(format!("{dsn}"), "Dsn(<redacted>)");
        assert_eq!(format!("{dsn:?}"), "Dsn(<redacted>)");
    }
    assert_eq!("".parse::<Dsn>().map(|_| ()), Err(DsnError::Empty));
    assert_eq!("   ".parse::<Dsn>().map(|_| ()), Err(DsnError::Empty));
    assert_eq!(
        "mysql://u@h/db".parse::<Dsn>().map(|_| ()),
        Err(DsnError::Scheme)
    );
    assert_eq!(DsnError::Empty.to_string(), "DSN vazia");
    assert_eq!(
        DsnError::Scheme.to_string(),
        "esquema não aceito: use postgres:// ou postgresql://"
    );
}

#[test]
fn config_preserva_o_padrao_e_recusa_timeout_fora_da_faixa() {
    let base = ConfiguracaoMigracao::new(
        "postgres://u:segredo@h:5432/db".parse().expect("dsn"),
        PathBuf::from("migrations"),
    );
    assert_eq!(base.lock_timeout(), Duration::from_secs(10));
    assert_eq!(base.dir(), std::path::Path::new("migrations"));
    assert_eq!(base.dsn().as_str(), "postgres://u:segredo@h:5432/db");
    assert!(!base.allow_superuser());
    assert!(base.clone().with_allow_superuser(true).allow_superuser());

    for aceito in [LOCK_TIMEOUT_MIN, LOCK_TIMEOUT_MAX, Duration::from_secs(30)] {
        assert_eq!(
            base.clone()
                .with_lock_timeout(aceito)
                .expect("faixa")
                .lock_timeout(),
            aceito
        );
    }
    for recusado in [Duration::from_millis(999), Duration::from_secs(601)] {
        assert_eq!(
            base.clone().with_lock_timeout(recusado).expect_err("faixa"),
            ConfigError::TimeoutOutOfRange { given: recusado }
        );
    }

    let debug = format!("{base:?}");
    assert!(debug.contains("Dsn(<redacted>)"), "{debug}");
    assert!(debug.contains("allow_superuser: false"), "{debug}");
    assert!(!debug.contains("segredo"), "{debug}");
}

#[test]
fn mapa_de_codigos_e_mensagens_do_erro_do_runner() {
    let erros = erros_do_runner();
    let codigos = [2, 2, 2, 2, 2, 2, 4, 3, 4, 2, 5];
    let trechos = [
        "configuração: variável de ambiente ausente: WYD_DB_URL_MIGRATOR",
        "lock_timeout fora da faixa",
        "conexão: não conectou",
        "série: diretório da série não existe",
        "esperado wyd_migrator, encontrado postgres",
        "esperado PostgreSQL 17, encontrado 160009",
        "série inválida: série de migrations vazia",
        "outro processo está migrando",
        "drift entre disco e ledger",
        "ledger: falha ao consultar o ledger: sem ledger",
        "arquivo 0003_tres: 42P01: relation does not exist (posição 12)",
    ];
    assert_eq!(erros.len(), codigos.len());
    assert_eq!(erros.len(), trechos.len());
    for ((erro, codigo), trecho) in erros.iter().zip(codigos).zip(trechos) {
        assert_eq!(erro.exit_code(), codigo, "{erro:?}");
        let texto = erro.to_string();
        assert!(texto.contains(trecho), "{texto:?} não contém {trecho:?}");
        assert!(!texto.contains("segredo"), "vazou a senha: {texto}");
    }

    for erro in &erros_sem_causa() {
        assert!(
            std::error::Error::source(erro).is_none(),
            "{erro:?} não deveria ter causa"
        );
    }
    for indice in [0_usize, 1, 2, 3, 6, 9, 10] {
        assert!(
            std::error::Error::source(&erros[indice]).is_some(),
            "{:?} deveria ter causa",
            erros[indice]
        );
    }
}

/// Um erro de cada variante, na ordem de `codigos`/`trechos`.
fn erros_do_runner() -> Vec<ErroMigracao> {
    vec![
        ErroMigracao::Config(ConfigError::MissingEnv {
            name: "WYD_DB_URL_MIGRATOR",
        }),
        ErroMigracao::Config(ConfigError::TimeoutOutOfRange {
            given: Duration::ZERO,
        }),
        ErroMigracao::Connect(ConnectError::driver_message(
            "não conectou em postgres://u:segredo@h/db",
        )),
        ErroMigracao::Fonte(ErroFonte::Missing {
            path: PathBuf::from("/migrations"),
        }),
        ErroMigracao::WrongRole {
            found: "postgres".to_owned(),
            expected: "wyd_migrator",
        },
        ErroMigracao::WrongServer {
            found: "160009".to_owned(),
            expected: 17,
        },
        ErroMigracao::SetInvalid(ErroConjunto::Empty),
        ErroMigracao::LockBusy {
            waited: Duration::from_millis(500),
        },
        ErroMigracao::Desvio(Vec::new()),
        ErroMigracao::Historico(ErroHistorico::Query {
            detail: "sem ledger".to_owned(),
        }),
        ErroMigracao::Sql {
            version: versao(3),
            slug: Slug::new("tres").expect("slug"),
            source: ErroSql::Position {
                sqlstate: Some("42P01".to_owned()),
                message: "relation does not exist".to_owned(),
                position: Some(12),
            },
        },
    ]
}

/// Variantes que não carregam causa na cadeia de `source`.
fn erros_sem_causa() -> [ErroMigracao; 4] {
    [
        ErroMigracao::WrongRole {
            found: "postgres".to_owned(),
            expected: "wyd_migrator",
        },
        ErroMigracao::WrongServer {
            found: "160009".to_owned(),
            expected: 17,
        },
        ErroMigracao::LockBusy {
            waited: Duration::ZERO,
        },
        ErroMigracao::Desvio(Vec::new()),
    ]
}
#[test]
fn conversoes_para_o_erro_do_runner_preservam_a_variante() {
    let casos = [
        ErroMigracao::from(ConfigError::MissingEnv { name: "X" }),
        ErroMigracao::from(ConnectError::Refused {
            detail: "recusada".to_owned(),
        }),
        ErroMigracao::from(ErroFonte::NotADirectory {
            path: PathBuf::from("/x"),
        }),
        ErroMigracao::from(ErroConjunto::Empty),
        ErroMigracao::from(ErroHistorico::Shape {
            detail: "forma".to_owned(),
        }),
    ];
    let rotulos = [
        "configuração",
        "conexão",
        "série",
        "série inválida",
        "ledger",
    ];
    for (erro, rotulo) in casos.iter().zip(rotulos) {
        assert!(erro.to_string().starts_with(rotulo), "{erro}");
    }
}

#[test]
fn redacao_da_dsn_cobre_aspas_e_varias_ocorrencias() {
    let casos = [
        (
            "falhou em postgres://u:a@h/db e depois em postgresql://u:b@h/db",
            2,
        ),
        ("cita 'postgres://u:a@h/db' entre aspas", 1),
        ("termina em postgres://u:a@h/db", 1),
        ("sem dsn nenhuma", 0),
    ];
    for (mensagem, ocorrencias) in casos {
        let erro = ConnectError::driver_message(mensagem);
        let display = erro.to_string();
        let debug = format!("{erro:?}");
        assert_eq!(
            display.matches("[dsn redigida]").count(),
            ocorrencias,
            "{display}"
        );
        assert_eq!(
            debug.matches("[dsn redigida]").count(),
            ocorrencias,
            "{debug}"
        );
        for saida in [display, debug] {
            assert!(!saida.contains("postgres://"), "{saida}");
            assert!(!saida.contains("postgresql://"), "{saida}");
        }
    }
}

#[test]
fn sql_error_imprime_codigo_mensagem_e_posicao_quando_existem() {
    let casos = [
        (
            ErroSql::Server {
                sqlstate: Some("23505".to_owned()),
                message: "duplicado".to_owned(),
            },
            "23505: duplicado",
        ),
        (
            ErroSql::Server {
                sqlstate: None,
                message: "sem código".to_owned(),
            },
            "sem código",
        ),
        (
            ErroSql::Position {
                sqlstate: None,
                message: "posicional".to_owned(),
                position: None,
            },
            "posicional",
        ),
        (
            ErroSql::Position {
                sqlstate: Some("42601".to_owned()),
                message: "sintaxe".to_owned(),
                position: Some(7),
            },
            "42601: sintaxe (posição 7)",
        ),
    ];
    for (erro, esperado) in casos {
        assert_eq!(erro.to_string(), esperado);
        assert!(std::error::Error::source(&erro).is_none());
    }
}

#[test]
fn erro_do_provisionamento_tem_codigo_e_nao_repete_a_dsn() {
    let config = ErroProvisionamento::Config(ErroConfiguracaoProvisionamento::MissingEnv {
        name: "WYD_PROVISION_DSN",
    });
    assert_eq!(config.exit_code(), 2);
    assert!(config.to_string().contains("WYD_PROVISION_DSN"));

    let catalogo =
        ErroProvisionamento::Catalogo(wyd_db::provisionamento::porta::ErroCatalogo::Query {
            detail: "sem catálogo".to_owned(),
        });
    assert_eq!(catalogo.exit_code(), 2);
    assert_eq!(
        catalogo.to_string(),
        "catálogo: falha ao ler pg_roles: sem catálogo"
    );

    let script =
        ErroProvisionamento::Aplicador(wyd_db::provisionamento::porta::ErroAplicador::Query {
            detail: "permissão negada".to_owned(),
            position: Some(3),
        });
    assert_eq!(script.exit_code(), 2);
    assert!(script.to_string().contains("permissão negada"));

    let drift = ErroProvisionamento::Desvio(Vec::new());
    assert_eq!(drift.exit_code(), 4);

    for (raw, esperado) in [
        ("", "vazia"),
        ("   ", "vazia"),
        ("mysql://u:p@h/db", "esquema não aceito"),
        ("postgres://u:segredo@h/db", "formato não reconhecido"),
    ] {
        let erro = ErroConfiguracaoProvisionamento::invalid_dsn(raw);
        let texto = format!("{erro} {erro:?}");
        assert!(texto.contains(esperado), "{texto}");
        assert!(!texto.contains("segredo"), "{texto}");
        assert!(!texto.contains("mysql://"), "{texto}");
    }
}

#[tokio::test]
async fn fonte_de_disco_le_so_sql_na_ordem_do_nome() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("0002_b.sql"), "SELECT 2;").expect("sql");
    std::fs::write(dir.path().join("0001_a.sql"), "SELECT 1;").expect("sql");
    std::fs::write(dir.path().join("README.md"), "fora").expect("md");
    std::fs::write(dir.path().join("0003_c.SQL"), "SELECT 3;").expect("maiúscula");
    std::fs::create_dir(dir.path().join("sub")).expect("sub");
    std::fs::write(dir.path().join("sub/0004_d.sql"), "SELECT 4;").expect("subsql");

    let arquivos = FonteArquivo::new(dir.path().to_path_buf())
        .load()
        .await
        .expect("load");
    let nomes: Vec<_> = arquivos
        .iter()
        .map(|arquivo| arquivo.path.file_name().expect("nome").to_owned())
        .collect();
    assert_eq!(
        nomes,
        vec![
            std::ffi::OsString::from("0001_a.sql"),
            std::ffi::OsString::from("0002_b.sql"),
        ]
    );
    assert_eq!(arquivos[0].content, "SELECT 1;");
}

#[tokio::test]
async fn fonte_de_disco_recusa_diretorio_ausente_arquivo_e_conteudo_nao_utf8() {
    let dir = tempfile::tempdir().expect("tempdir");
    assert!(matches!(
        FonteArquivo::new(dir.path().join("nao-existe"))
            .load()
            .await,
        Err(ErroFonte::Missing { .. })
    ));

    let arquivo = dir.path().join("arquivo");
    std::fs::write(&arquivo, "x").expect("arquivo");
    assert!(matches!(
        FonteArquivo::new(arquivo).load().await,
        Err(ErroFonte::NotADirectory { .. })
    ));

    let invalido = dir.path().join("0001_x.sql");
    std::fs::write(&invalido, [0xff_u8]).expect("bytes");
    assert!(matches!(
        FonteArquivo::new(dir.path().to_path_buf()).load().await,
        Err(ErroFonte::Read { detail, .. }) if detail == "não é UTF-8"
    ));

    let vazio = tempfile::tempdir().expect("tempdir");
    assert!(FonteArquivo::new(vazio.path().to_path_buf())
        .load()
        .await
        .expect("vazio")
        .is_empty());
}

#[test]
fn erros_de_ambiente_do_disco_imprimem_o_caminho() {
    let missing = ErroFonte::Missing {
        path: PathBuf::from("/migrations"),
    };
    assert_eq!(
        missing.to_string(),
        "diretório da série não existe: /migrations"
    );
    let not_dir = ErroFonte::NotADirectory {
        path: PathBuf::from("/x.sql"),
    };
    assert!(not_dir.to_string().contains("/x.sql"));
    let read = ErroFonte::Read {
        path: PathBuf::from("/x.sql"),
        detail: "permissão".to_owned(),
    };
    assert!(read.to_string().contains("permissão"));
}
