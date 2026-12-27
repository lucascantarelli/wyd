//! Casos do adaptador PostgreSQL do contrato C4 (`CoreRepository`) contra PostgreSQL 17 real.
//!
//! Prova a leitura de conta por login, as duas leituras independentes, a
//! abertura/seleção/liberação por UoW, a atomicidade (tudo ou nada), a
//! idempotência da liberação, o checkpoint de posição e o mapeamento das
//! recusas tipadas sem expor SQLSTATE, linha ou SQL. Cada cenário usa chave única
//! e roda no runtime multi-thread que o `wyd-server` usa.

use std::sync::atomic::{AtomicU64, Ordering};

use sqlx::{PgPool, Row};
use wyd_core::aplicacao::comercio::salvar_comercio_personagem;
use wyd_core::aplicacao::sessao::{
    abrir_sessao, abrir_sessao_com_troca, liberar_sessao, salvar_posicao_e_cidade,
    salvar_posicao_personagem, selecionar_personagem,
};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::ItemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::sessao::{
    CharacterTradeSave, CommitReceipt, Operacao, ReleaseReason, UnitOfWork,
};
use wyd_core::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};
use wyd_db::adaptador::postgres::core_repository::AdaptadorCore;
use wyd_db::pool::Pool;

use crate::pg::pool_sqlx as comum_pool;

const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$c2FsdGQ$Zml4dHVyZQ";
static SEQ: AtomicU64 = AtomicU64::new(0);

fn executar<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime multi-thread de teste")
        .block_on(future)
}

fn tag() -> String {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    let valor = (nanos ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) & 0xffff_ffff_ffff;
    format!("{valor:012x}")
}

fn db_id(valor: u64) -> i64 {
    i64::try_from(valor).expect("id cabe em BIGINT")
}

struct Cenario {
    login: String,
    account_id: i64,
    character_id: i64,
}

impl Cenario {
    fn conta(&self) -> AccountId {
        AccountId::novo(u64::try_from(self.account_id).expect("conta positiva"))
    }

    fn personagem(&self) -> CharacterId {
        CharacterId::novo(u64::try_from(self.character_id).expect("personagem positivo"))
    }
}

async fn garantir_canal(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role)
         VALUES (1, 1, '127.0.0.1', 1000, false, 'normal')
         ON CONFLICT (group_id, channel) DO UPDATE
            SET enabled = true, maintenance = false,
                max_players = GREATEST(game.server_channel.max_players, 1000),
                role = 'normal'",
    )
    .execute(pool)
    .await
    .expect("canal de teste");
}

async fn novo_personagem(pool: &PgPool) -> Cenario {
    let marca = tag();
    let person_id: i64 = sqlx::query_scalar(
        "INSERT INTO portal.person (email, password_hash) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("{marca}@test.local"))
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("criar pessoa");
    let login = format!("r{marca}");
    let account_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.account (person_id, slot, login, password_hash)
         VALUES ($1, 1, $2, $3) RETURNING id",
    )
    .bind(person_id)
    .bind(&login)
    .bind(HASH)
    .fetch_one(pool)
    .await
    .expect("criar conta");
    sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)")
        .bind(account_id)
        .execute(pool)
        .await
        .expect("criar carteira");
    sqlx::query(
        "INSERT INTO content.content_version (id, version) VALUES (1, 1) ON CONFLICT DO NOTHING",
    )
    .execute(pool)
    .await
    .expect("versão de conteúdo");
    let nome = format!("r{marca}");
    let character_id: i64 = sqlx::query_scalar(
        "INSERT INTO game.character (account_id, slot, name, content_version)
         VALUES ($1, 0, $2, 1) RETURNING id",
    )
    .bind(account_id)
    .bind(nome)
    .fetch_one(pool)
    .await
    .expect("criar personagem");
    Cenario {
        login,
        account_id,
        character_id,
    }
}

#[test]
fn leituras_mapeiam_snapshots_e_ausencia_sem_erro() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let c = novo_personagem(&pool).await;
        let repo = AdaptadorCore::de(Pool::de(pool.clone()));

        assert_eq!(repo.conta_por_login(""), Ok(None));
        assert_eq!(repo.conta_por_login("   "), Ok(None));
        assert_eq!(
            repo.conta_por_login(&format!("  {}  ", c.login.to_uppercase())),
            Ok(Some(c.conta()))
        );
        assert_eq!(repo.load_session(SessionId::novo(u64::MAX)), Ok(None));
        assert_eq!(
            repo.load_character(CharacterId::novo(9_999_999_999), c.conta()),
            Ok(None)
        );

        let session_id: i64 = sqlx::query_scalar(
            "INSERT INTO game.session (account_id, group_id, channel, client_version)
             VALUES ($1, 1, 1, 7662) RETURNING id",
        )
        .bind(c.account_id)
        .fetch_one(&pool)
        .await
        .expect("sessão");
        let sid = SessionId::novo(u64::try_from(session_id).expect("sessão positiva"));
        let sessao = repo
            .load_session(sid)
            .expect("leitura de sessão")
            .expect("sessão existe");
        assert_eq!(sessao.account_id, c.conta());
        assert_eq!(sessao.character_id, None);
        assert_eq!(sessao.group_id, 1);
        assert_eq!(sessao.channel, 1);
        assert_eq!(sessao.client_version, 7662);
        assert!(sessao.opened_at_ms > 0);
        assert!(sessao.esta_viva());
        assert_eq!(sessao.released_at_ms, None);
        assert_eq!(sessao.released_reason, None);

        let personagem = repo
            .load_character(c.personagem(), c.conta())
            .expect("leitura de personagem")
            .expect("personagem existe");
        assert_eq!(personagem.character_id, c.personagem());
        assert_eq!(personagem.account_id, c.conta());
        assert_eq!(personagem.deleted_at_ms, None);
        assert_eq!(personagem.content_version, 1);

        let outro = novo_personagem(&pool).await;
        assert_eq!(
            repo.load_character(c.personagem(), outro.conta()),
            Ok(None),
            "personagem de outra conta é ausência"
        );
        sqlx::query("UPDATE game.character SET deleted_at = now() WHERE id = $1")
            .bind(c.character_id)
            .execute(&pool)
            .await
            .expect("excluir personagem");
        assert_eq!(
            repo.load_character(c.personagem(), c.conta()),
            Ok(None),
            "personagem excluído é ausência"
        );

        sqlx::query(
            "UPDATE game.session SET released_at = now(), released_reason = 'disconnect' WHERE id = $1",
        )
        .bind(session_id)
        .execute(&pool)
        .await
        .expect("liberar sessão");
        let liberada = repo
            .load_session(sid)
            .expect("leitura de sessão liberada")
            .expect("sessão existe");
        assert!(liberada.released_at_ms.is_some());
        assert_eq!(liberada.released_reason, Some(ReleaseReason::Disconnect));

        sqlx::query("UPDATE game.account SET status = 'closed', closed_at = now() WHERE id = $1")
            .bind(c.account_id)
            .execute(&pool)
            .await
            .expect("fechar conta");
        assert_eq!(repo.conta_por_login(&c.login), Ok(None));
    });
}

#[test]
fn casos_de_uso_do_core_abrem_selecionam_e_liberam_pelo_adaptador() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let c = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));

        let aberta = abrir_sessao(&mut repo, c.conta(), 1, 1, 7662).expect("abrir sessão");
        assert_eq!(aberta.character_id, None);
        assert_eq!(aberta.released_at_ms, None);
        assert_eq!(
            repo.load_session(aberta.session_id).expect("leitura"),
            Some(aberta.estado_final.clone())
        );

        let selecionada =
            selecionar_personagem(&mut repo, aberta.session_id, c.conta(), c.personagem())
                .expect("selecionar personagem");
        assert_eq!(selecionada.character_id, Some(c.personagem()));
        assert_eq!(selecionada.estado_final.character_id, Some(c.personagem()));
        assert_eq!(
            repo.load_session(aberta.session_id)
                .expect("leitura")
                .expect("sessão")
                .character_id,
            Some(c.personagem())
        );

        let erro = abrir_sessao(&mut repo, c.conta(), 1, 1, 7662).expect_err("segunda viva");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::AlreadyLive)
        );

        let liberada = liberar_sessao(&mut repo, aberta.session_id, ReleaseReason::Disconnect)
            .expect("liberar sessão");
        assert_eq!(liberada.character_id, Some(c.personagem()));
        assert!(liberada.released_at_ms.is_some());
        assert_eq!(
            liberada.estado_final.released_reason,
            Some(ReleaseReason::Disconnect)
        );

        let repetida = liberar_sessao(&mut repo, aberta.session_id, ReleaseReason::Disconnect)
            .expect("liberação idempotente");
        assert_eq!(repetida.released_at_ms, liberada.released_at_ms);
        let erro = liberar_sessao(&mut repo, aberta.session_id, ReleaseReason::Admin)
            .expect_err("outro motivo conflita");
        assert_eq!(erro, StoreError::VersionConflict);
    });
}

#[test]
fn ultima_cidade_round_trip_e_preserva_posicao_e_recall() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let c = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
        let aberta = abrir_sessao(&mut repo, c.conta(), 1, 1, 7662).expect("abrir");
        selecionar_personagem(&mut repo, aberta.session_id, c.conta(), c.personagem())
            .expect("selecionar");

        salvar_posicao_e_cidade(
            &mut repo,
            aberta.session_id,
            c.personagem(),
            Ponto::novo(2086, 2093),
            Some(0),
        )
        .expect("salvar com última cidade");
        let (x, y, rx, ry): (Option<i16>, Option<i16>, Option<i16>, Option<i16>) = sqlx::query_as(
            "SELECT pos_x, pos_y, recall_x, recall_y FROM game.character WHERE id = $1",
        )
        .bind(c.character_id)
        .fetch_one(&pool)
        .await
        .expect("linha do personagem");
        let cidade: Option<i16> =
            sqlx::query_scalar("SELECT last_city FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("última cidade da linha do personagem");
        assert_eq!((x, y), (Some(2086), Some(2093)));
        assert_eq!((rx, ry), (None, None), "recall fica intacto");
        assert_eq!(cidade, Some(0));

        let lista = repo.listar_personagens(c.conta()).expect("listar");
        let resumo = lista
            .iter()
            .find(|p| p.character_id == c.personagem())
            .expect("personagem na lista");
        assert_eq!(resumo.last_city, Some(0));
        assert_eq!((resumo.pos_x, resumo.pos_y), (2086, 2093));

        salvar_posicao_personagem(
            &mut repo,
            aberta.session_id,
            c.personagem(),
            Ponto::novo(2116, 2100),
        )
        .expect("salvar sem cidade");
        let cidade: Option<i16> =
            sqlx::query_scalar("SELECT last_city FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("last_city preservado");
        assert_eq!(cidade, Some(0), "None não apaga a última cidade");

        let erro = salvar_posicao_e_cidade(
            &mut repo,
            aberta.session_id,
            c.personagem(),
            Ponto::novo(1, 1),
            Some(5),
        )
        .expect_err("cidade fora de 0..=4");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::InvalidLastCity)
        );
        let (x, y, cidade): (Option<i16>, Option<i16>, Option<i16>) =
            sqlx::query_as("SELECT pos_x, pos_y, last_city FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("linha preservada");
        assert_eq!((x, y, cidade), (Some(2116), Some(2100), Some(0)));
        let erro_sql = sqlx::query("UPDATE game.character SET last_city = 5 WHERE id = $1")
            .bind(c.character_id)
            .execute(&pool)
            .await
            .expect_err("CHECK recusa última cidade fora de 0..=4");
        assert_eq!(
            erro_sql.as_database_error().and_then(|erro| erro.code()),
            Some(std::borrow::Cow::Borrowed("23514")),
            "ck_character_last_city"
        );
    });
}

#[test]
fn checkpoint_grava_posicao_do_personagem_selecionado() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let c = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
        let aberta = abrir_sessao(&mut repo, c.conta(), 1, 1, 7662).expect("abrir");
        selecionar_personagem(&mut repo, aberta.session_id, c.conta(), c.personagem())
            .expect("selecionar");

        let recibo = salvar_posicao_personagem(
            &mut repo,
            aberta.session_id,
            c.personagem(),
            Ponto::novo(321, 654),
        )
        .expect("salvar posição");
        assert_eq!(recibo.session_id, aberta.session_id);
        assert_eq!(recibo.character_id, Some(c.personagem()));
        let (x, y, versao): (Option<i16>, Option<i16>, i64) =
            sqlx::query_as("SELECT pos_x, pos_y, version FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("linha do personagem");
        assert_eq!((x, y), (Some(321), Some(654)));
        assert_eq!(versao, 1, "posição invalida a versão anterior");
        let cidade: Option<i16> =
            sqlx::query_scalar("SELECT last_city FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("last_city do personagem");
        assert_eq!(cidade, None, "None preserva a coluna atual");

        let erro = salvar_posicao_personagem(
            &mut repo,
            aberta.session_id,
            c.personagem(),
            Ponto::novo(-1, 0),
        )
        .expect_err("posição negativa é recusada");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::InvalidPosition)
        );
        let (x, y): (Option<i16>, Option<i16>) =
            sqlx::query_as("SELECT pos_x, pos_y FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("linha do personagem");
        assert_eq!((x, y), (Some(321), Some(654)));
        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SaveCharacterPosition {
                session_id: aberta.session_id,
                account_id: c.conta(),
                character_id: c.personagem(),
                posicao: Ponto::novo(32_768, 0),
                last_city: None,
            }))
            .expect_err("posição acima de SMALLINT é recusada");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::InvalidPosition)
        );
        sqlx::query("UPDATE game.character SET deleted_at = now() WHERE id = $1")
            .bind(c.character_id)
            .execute(&pool)
            .await
            .expect("excluir personagem");
        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SaveCharacterPosition {
                session_id: aberta.session_id,
                account_id: c.conta(),
                character_id: c.personagem(),
                posicao: Ponto::novo(1, 1),
                last_city: None,
            }))
            .expect_err("personagem excluído é recusado");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::CharacterDeleted)
        );
        liberar_sessao(&mut repo, aberta.session_id, ReleaseReason::Disconnect).expect("liberar");
        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SaveCharacterPosition {
                session_id: aberta.session_id,
                account_id: c.conta(),
                character_id: c.personagem(),
                posicao: Ponto::novo(1, 1),
                last_city: None,
            }))
            .expect_err("sessão liberada recusa posição");
        assert_eq!(erro, StoreError::VersionConflict);
    });
}

#[test]
fn abertura_recusa_canal_invalido_e_conta_inexistente() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let c = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));

        let erro = abrir_sessao(&mut repo, c.conta(), 1, 0, 7662).expect_err("canal zero");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::ChannelNotFound)
        );
        let erro = abrir_sessao(&mut repo, c.conta(), 999, 1, 7662).expect_err("canal inexistente");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::ChannelNotFound)
        );

        let unidade = UnitOfWork::nova(Operacao::OpenSession {
            account_id: AccountId::novo(9_000_000_000_000),
            group_id: 1,
            channel: 1,
            client_version: 7662,
        });
        let erro = repo.commit(unidade).expect_err("conta inexistente");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::Other)
        );
    });
}

#[test]
fn commit_multiop_grava_duas_sessoes_e_observa_estado_final_da_ultima() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let a = novo_personagem(&pool).await;
        let b = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));

        let unidade = UnitOfWork::nova(Operacao::OpenSession {
            account_id: a.conta(),
            group_id: 1,
            channel: 1,
            client_version: 7662,
        })
        .acrescentar(Operacao::OpenSession {
            account_id: b.conta(),
            group_id: 1,
            channel: 1,
            client_version: 7662,
        });
        let recibo = repo.commit(unidade).expect("duas aberturas");
        assert_eq!(recibo.estado_final.account_id, b.conta());
        let vivas: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.session
              WHERE account_id IN ($1, $2) AND released_at IS NULL",
        )
        .bind(a.account_id)
        .bind(b.account_id)
        .fetch_one(&pool)
        .await
        .expect("contagem");
        assert_eq!(vivas, 2);

        let c = novo_personagem(&pool).await;
        let aberta = abrir_sessao(&mut repo, c.conta(), 1, 1, 7662).expect("abrir");
        let sid = aberta.session_id;
        let unidade = UnitOfWork::nova(Operacao::SelectCharacter {
            session_id: sid,
            account_id: c.conta(),
            character_id: c.personagem(),
        })
        .acrescentar(Operacao::ReleaseSession {
            session_id: sid,
            reason: ReleaseReason::Admin,
        });
        let recibo = repo.commit(unidade).expect("selecionar e liberar");
        assert_eq!(recibo.session_id, sid);
        assert_eq!(recibo.character_id, Some(c.personagem()));
        assert_eq!(recibo.estado_final.character_id, Some(c.personagem()));
        assert_eq!(
            recibo.estado_final.released_reason,
            Some(ReleaseReason::Admin)
        );
        assert!(recibo.released_at_ms.is_some());
        assert_eq!(
            repo.load_session(sid).expect("leitura").expect("sessão"),
            recibo.estado_final
        );
    });
}

#[test]
fn commit_desfaz_operacoes_anteriores_quando_a_seguinte_falha() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let a = novo_personagem(&pool).await;
        let b = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));

        abrir_sessao(&mut repo, b.conta(), 1, 1, 7662).expect("abrir sessão de b");
        let unidade = UnitOfWork::nova(Operacao::OpenSession {
            account_id: a.conta(),
            group_id: 1,
            channel: 1,
            client_version: 7662,
        })
        .acrescentar(Operacao::OpenSession {
            account_id: b.conta(),
            group_id: 1,
            channel: 1,
            client_version: 7662,
        });
        let erro = repo
            .commit(unidade)
            .expect_err("segunda já tem sessão viva");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::AlreadyLive)
        );
        let sessoes_de_a: i64 =
            sqlx::query_scalar("SELECT count(*) FROM game.session WHERE account_id = $1")
                .bind(a.account_id)
                .fetch_one(&pool)
                .await
                .expect("contagem");
        assert_eq!(sessoes_de_a, 0, "rollback desfaz a primeira abertura");

        let aberta = abrir_sessao(&mut repo, a.conta(), 1, 1, 7662).expect("abrir sessão de a");
        let unidade = UnitOfWork::nova(Operacao::SelectCharacter {
            session_id: aberta.session_id,
            account_id: a.conta(),
            character_id: a.personagem(),
        })
        .acrescentar(Operacao::SelectCharacter {
            session_id: aberta.session_id,
            account_id: a.conta(),
            character_id: a.personagem(),
        });
        let erro = repo.commit(unidade).expect_err("segunda seleção conflita");
        assert_eq!(erro, StoreError::VersionConflict);
        let lida = repo
            .load_session(aberta.session_id)
            .expect("leitura")
            .expect("sessão");
        assert_eq!(
            lida.character_id, None,
            "rollback desfaz a primeira seleção"
        );
    });
}

#[test]
fn selecao_direta_cobre_recusas_de_estado_e_titularidade() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let a = novo_personagem(&pool).await;
        let b = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
        let aberta = abrir_sessao(&mut repo, a.conta(), 1, 1, 7662).expect("abrir");
        let sid = aberta.session_id;

        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SelectCharacter {
                session_id: SessionId::novo(u64::MAX),
                account_id: a.conta(),
                character_id: a.personagem(),
            }))
            .expect_err("sessão ausente");
        assert_eq!(erro, StoreError::NotFound);

        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SelectCharacter {
                session_id: sid,
                account_id: b.conta(),
                character_id: b.personagem(),
            }))
            .expect_err("conta divergente");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::SessionAccountMismatch)
        );

        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SelectCharacter {
                session_id: sid,
                account_id: a.conta(),
                character_id: b.personagem(),
            }))
            .expect_err("personagem de outra conta");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::CharacterOtherAccount)
        );

        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SelectCharacter {
                session_id: sid,
                account_id: a.conta(),
                character_id: CharacterId::novo(u64::MAX),
            }))
            .expect_err("personagem ausente");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::CharacterNotAvailable)
        );

        let recibo = repo
            .commit(UnitOfWork::nova(Operacao::SelectCharacter {
                session_id: sid,
                account_id: a.conta(),
                character_id: a.personagem(),
            }))
            .expect("seleção válida");
        assert_eq!(recibo.character_id, Some(a.personagem()));

        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SelectCharacter {
                session_id: sid,
                account_id: a.conta(),
                character_id: a.personagem(),
            }))
            .expect_err("já selecionada");
        assert_eq!(erro, StoreError::VersionConflict);

        let excluido = novo_personagem(&pool).await;
        let aberta_excluido =
            abrir_sessao(&mut repo, excluido.conta(), 1, 1, 7662).expect("abrir excluído");
        sqlx::query("UPDATE game.character SET deleted_at = now() WHERE id = $1")
            .bind(excluido.character_id)
            .execute(&pool)
            .await
            .expect("excluir personagem");
        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SelectCharacter {
                session_id: aberta_excluido.session_id,
                account_id: excluido.conta(),
                character_id: excluido.personagem(),
            }))
            .expect_err("personagem excluído");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::CharacterDeleted)
        );

        liberar_sessao(&mut repo, sid, ReleaseReason::Disconnect).expect("liberar");
        let erro = repo
            .commit(UnitOfWork::nova(Operacao::SelectCharacter {
                session_id: sid,
                account_id: a.conta(),
                character_id: a.personagem(),
            }))
            .expect_err("sessão liberada");
        assert_eq!(erro, StoreError::VersionConflict);
    });
}

#[test]
fn liberacao_direta_e_idempotente_e_recusa_motivo_diferente() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let c = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
        let aberta = abrir_sessao(&mut repo, c.conta(), 1, 1, 7662).expect("abrir");
        let sid = aberta.session_id;

        let primeira = repo
            .commit(UnitOfWork::nova(Operacao::ReleaseSession {
                session_id: sid,
                reason: ReleaseReason::Reaper,
            }))
            .expect("primeira liberação");
        assert!(primeira.released_at_ms.is_some());
        assert_eq!(
            primeira.estado_final.released_reason,
            Some(ReleaseReason::Reaper)
        );

        let repetida = repo
            .commit(UnitOfWork::nova(Operacao::ReleaseSession {
                session_id: sid,
                reason: ReleaseReason::Reaper,
            }))
            .expect("repetição idempotente");
        assert_eq!(repetida.released_at_ms, primeira.released_at_ms);
        assert_eq!(repetida.estado_final, primeira.estado_final);

        let erro = repo
            .commit(UnitOfWork::nova(Operacao::ReleaseSession {
                session_id: sid,
                reason: ReleaseReason::Admin,
            }))
            .expect_err("motivo diferente");
        assert_eq!(erro, StoreError::VersionConflict);

        let erro = repo
            .commit(UnitOfWork::nova(Operacao::ReleaseSession {
                session_id: SessionId::novo(u64::MAX),
                reason: ReleaseReason::Admin,
            }))
            .expect_err("sessão ausente");
        assert_eq!(erro, StoreError::NotFound);

        let no_banco: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.session
              WHERE id = $1 AND released_at IS NOT NULL AND released_reason = 'reaper'",
        )
        .bind(db_id(sid.get()))
        .fetch_one(&pool)
        .await
        .expect("contagem");
        assert_eq!(no_banco, 1);
    });
}

#[test]
fn canal_do_grupo_le_configuracao_e_sessoes_vivas() {
    executar(async {
        let pool = comum_pool().await;
        sqlx::query(
            "INSERT INTO game.server_channel (group_id, channel, host, max_players, maintenance, role)
             VALUES (1, 9, '127.0.0.1', 5, false, 'verde')
             ON CONFLICT (group_id, channel) DO UPDATE
                SET enabled = true, maintenance = false, max_players = 5, role = 'verde'",
        )
        .execute(&pool)
        .await
        .expect("canal verde de teste");
        let c = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
        assert_eq!(
            repo.canal_do_grupo(1, 9).expect("canal"),
            Some(wyd_db::adaptador::postgres::core_repository::CanalBanco {
                enabled: true,
                max_players: 5,
                maintenance: false,
                role: String::from("verde"),
                sessoes_vivas: 0,
            })
        );
        let aberta = abrir_sessao(&mut repo, c.conta(), 1, 9, 7662).expect("abrir no canal 9");
        let lido = repo.canal_do_grupo(1, 9).expect("canal").expect("existe");
        assert_eq!(lido.role, "verde");
        assert_eq!(lido.sessoes_vivas, 1);
        assert_eq!(repo.canal_do_grupo(1, 0).expect("canal zero"), None);
        liberar_sessao(&mut repo, aberta.session_id, ReleaseReason::Disconnect).expect("liberar");
        assert_eq!(
            repo.canal_do_grupo(1, 9)
                .expect("canal")
                .expect("existe")
                .sessoes_vivas,
            0
        );
    });
}

async fn token_existe(pool: &PgPool, digest: [u8; 32]) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT count(*) FROM game.channel_handoff WHERE token_digest = $1",
    )
    .bind(digest.as_slice())
    .fetch_one(pool)
    .await
    .expect("consultar consumo do token")
        == 1
}

async fn token_campos(pool: &PgPool, digest: [u8; 32]) -> (i16, i16, i64) {
    let linha = sqlx::query(
        "SELECT group_id, channel, expires_at FROM game.channel_handoff WHERE token_digest = $1",
    )
    .bind(digest.as_slice())
    .fetch_one(pool)
    .await
    .expect("consultar campos do token");
    (
        linha.get("group_id"),
        linha.get("channel"),
        linha.get("expires_at"),
    )
}

async fn sessoes_da_conta(pool: &PgPool, account_id: i64) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM game.session WHERE account_id = $1")
        .bind(account_id)
        .fetch_one(pool)
        .await
        .expect("contar sessões da conta")
}

async fn limpar_handoffs(pool: &PgPool, digests: &[[u8; 32]]) {
    for item in digests {
        sqlx::query("DELETE FROM game.channel_handoff WHERE token_digest = $1")
            .bind(item.as_slice())
            .execute(pool)
            .await
            .expect("limpar token de teste");
    }
}

#[test]
fn abertura_com_handoff_consome_e_abre_na_mesma_transacao() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let c = novo_personagem(&pool).await;
        let outro = novo_personagem(&pool).await;
        let digest = [0x5a; 32];
        let antigo = [0x5c; 32];
        let recente = [0x5d; 32];
        let agora = sqlx::query_scalar::<_, i64>("SELECT EXTRACT(EPOCH FROM now())::bigint")
            .fetch_one(&pool)
            .await
            .expect("agora do banco");
        let expira = agora + 3_600;
        let expira_antigo = agora - 86_400 - 60;
        let expira_recente = agora - 3_600;
        limpar_handoffs(&pool, &[digest, antigo, recente]).await;
        sqlx::query(
            "INSERT INTO game.channel_handoff (token_digest, group_id, channel, expires_at)
             VALUES ($1, 1, 1, $2), ($3, 1, 1, $4)",
        )
        .bind(antigo.as_slice())
        .bind(expira_antigo)
        .bind(recente.as_slice())
        .bind(expira_recente)
        .execute(&pool)
        .await
        .expect("semear tokens expirados");

        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
        let recibo = abrir_sessao_com_troca(&mut repo, c.conta(), 1, 1, 7662, digest, expira)
            .expect("abre sessão consumindo handoff");
        assert_eq!(recibo.estado_final.account_id, c.conta());
        assert_eq!(recibo.estado_final.channel, 1);
        assert!(recibo.estado_final.esta_viva());
        assert_eq!(sessoes_da_conta(&pool, c.account_id).await, 1);
        assert!(token_existe(&pool, digest).await);
        assert_eq!(
            token_campos(&pool, digest).await,
            (1, 1, expira),
            "consumo grava grupo, canal e expiração do token"
        );
        assert!(
            !token_existe(&pool, antigo).await,
            "limpeza remove linha com expiração vencida há mais de 1 dia"
        );
        assert!(
            token_existe(&pool, recente).await,
            "limpeza preserva linha expirada há menos de 1 dia"
        );

        let erro = abrir_sessao_com_troca(&mut repo, c.conta(), 1, 1, 7662, digest, expira)
            .expect_err("replay recusado");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::HandoffAlreadyConsumed)
        );
        assert_eq!(
            sessoes_da_conta(&pool, c.account_id).await,
            1,
            "replay não abre sessão extra"
        );

        let mut outro_processo = AdaptadorCore::de(Pool::de(pool.clone()));
        let erro = abrir_sessao_com_troca(
            &mut outro_processo,
            outro.conta(),
            1,
            1,
            7662,
            digest,
            expira,
        )
        .expect_err("novo adaptador enxerga o consumo durável");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::HandoffAlreadyConsumed)
        );
        assert_eq!(sessoes_da_conta(&pool, outro.account_id).await, 0);

        limpar_handoffs(&pool, &[digest, antigo, recente]).await;
    });
}

#[test]
fn falha_de_abertura_desfaz_o_consumo_do_handoff() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let c = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
        abrir_sessao(&mut repo, c.conta(), 1, 1, 7662).expect("sessão viva da conta");
        let digest = [0x5f; 32];
        let expira = 9_999;
        limpar_handoffs(&pool, &[digest]).await;

        let erro = abrir_sessao_com_troca(&mut repo, c.conta(), 1, 1, 7662, digest, expira)
            .expect_err("conta já viva");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::AlreadyLive)
        );
        assert!(
            !token_existe(&pool, digest).await,
            "AlreadyLive desfaz o consumo na mesma transação"
        );
        assert_eq!(sessoes_da_conta(&pool, c.account_id).await, 1);

        let desabilitado = novo_personagem(&pool).await;
        let cheio = novo_personagem(&pool).await;
        for (canal, enabled, maintenance, max_players, esperado) in [
            (6, false, false, 10, InvariantViolation::ChannelDisabled),
            (7, true, true, 10, InvariantViolation::ChannelMaintenance),
            (8, true, false, 0, InvariantViolation::ChannelFull),
        ] {
            sqlx::query(
                "INSERT INTO game.server_channel (group_id, channel, host, enabled, max_players, maintenance, role)
                 VALUES (1, $1, '127.0.0.1', $4, $2, $3, 'normal')
                 ON CONFLICT (group_id, channel) DO UPDATE
                    SET enabled = $4, maintenance = $3, max_players = $2, role = 'normal'",
            )
            .bind(canal)
            .bind(max_players)
            .bind(maintenance)
            .bind(enabled)
            .execute(&pool)
            .await
            .expect("canal de recusa");
            let digest = [0x60 + canal as u8; 32];
            limpar_handoffs(&pool, &[digest]).await;
            let erro = abrir_sessao_com_troca(
                &mut repo,
                desabilitado.conta(),
                1,
                canal,
                7662,
                digest,
                expira,
            )
            .expect_err("canal deve recusar");
            assert_eq!(
                erro,
                StoreError::InvariantViolation(esperado),
                "canal {canal}"
            );
            assert!(
                !token_existe(&pool, digest).await,
                "canal {canal} desfaz o consumo na mesma transação"
            );
            assert_eq!(sessoes_da_conta(&pool, desabilitado.account_id).await, 0);
            limpar_handoffs(&pool, &[digest]).await;
        }

        sqlx::query(
            "UPDATE game.server_channel SET max_players = 10 WHERE group_id = 1 AND channel = 8",
        )
        .execute(&pool)
        .await
        .expect("liberar capacidade");
        let retry = [0x68; 32];
        limpar_handoffs(&pool, &[retry]).await;
        abrir_sessao_com_troca(&mut repo, cheio.conta(), 1, 8, 7662, retry, expira)
            .expect("retry após falha reutiliza o token");
        assert!(token_existe(&pool, retry).await);
        assert_eq!(sessoes_da_conta(&pool, cheio.account_id).await, 1);

        let uow = novo_personagem(&pool).await;
        let digest_uow = [0x69; 32];
        limpar_handoffs(&pool, &[digest_uow]).await;
        let unidade = UnitOfWork::nova(Operacao::OpenSessionWithHandoff {
            account_id: uow.conta(),
            group_id: 1,
            channel: 1,
            client_version: 7662,
            digest: digest_uow,
            expires_at: expira,
        })
        .acrescentar(Operacao::SelectCharacter {
            session_id: SessionId::novo(u64::MAX),
            account_id: uow.conta(),
            character_id: uow.personagem(),
        });
        let erro = repo.commit(unidade).expect_err("operação seguinte falha");
        assert_eq!(erro, StoreError::NotFound);
        assert!(
            !token_existe(&pool, digest_uow).await,
            "falha depois do consumo dentro da UoW desfaz o handoff"
        );
        assert_eq!(sessoes_da_conta(&pool, uow.account_id).await, 0);

        limpar_handoffs(&pool, &[digest, retry, digest_uow]).await;
    });
}

#[test]
fn consumo_concorrente_do_handoff_so_abre_uma_sessao() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let primeiro = novo_personagem(&pool).await;
        let segundo = novo_personagem(&pool).await;
        let digest = [0x5b; 32];
        let expira = 9_999;
        limpar_handoffs(&pool, &[digest]).await;
        let repo_a = AdaptadorCore::de(Pool::de(pool.clone()));
        let repo_b = AdaptadorCore::de(Pool::de(pool.clone()));
        let conta_a = primeiro.conta();
        let conta_b = segundo.conta();
        let (a, b) = tokio::join!(
            tokio::spawn(async move {
                let mut repo = repo_a;
                abrir_sessao_com_troca(&mut repo, conta_a, 1, 1, 7662, digest, expira)
            }),
            tokio::spawn(async move {
                let mut repo = repo_b;
                abrir_sessao_com_troca(&mut repo, conta_b, 1, 1, 7662, digest, expira)
            }),
        );
        let resultados = [a.expect("tarefa A"), b.expect("tarefa B")];
        assert_eq!(
            resultados.iter().filter(|item| item.is_ok()).count(),
            1,
            "apenas uma abertura vence: {resultados:?}"
        );
        for resultado in resultados {
            if let Err(erro) = resultado {
                assert_eq!(
                    erro,
                    StoreError::InvariantViolation(InvariantViolation::HandoffAlreadyConsumed)
                );
            }
        }
        assert_eq!(
            sessoes_da_conta(&pool, primeiro.account_id).await
                + sessoes_da_conta(&pool, segundo.account_id).await,
            1,
            "apenas uma sessão é aberta para o token"
        );
        assert!(token_existe(&pool, digest).await);
        limpar_handoffs(&pool, &[digest]).await;
    });
}

#[test]
fn abertura_recusa_canal_desabilitado_em_manutencao_e_lotado() {
    executar(async {
        let pool = comum_pool().await;
        let c = novo_personagem(&pool).await;
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
        for (canal, enabled, maintenance, max_players, esperado) in [
            (6, false, false, 10, InvariantViolation::ChannelDisabled),
            (7, true, true, 10, InvariantViolation::ChannelMaintenance),
            (8, true, false, 0, InvariantViolation::ChannelFull),
        ] {
            sqlx::query(
                "INSERT INTO game.server_channel (group_id, channel, host, enabled, max_players, maintenance, role)
                 VALUES (1, $1, '127.0.0.1', $4, $2, $3, 'normal')
                 ON CONFLICT (group_id, channel) DO UPDATE
                    SET enabled = $4, maintenance = $3, max_players = $2, role = 'normal'",
            )
            .bind(canal)
            .bind(max_players)
            .bind(maintenance)
            .bind(enabled)
            .execute(&pool)
            .await
            .expect("canal de recusa");
            let erro =
                abrir_sessao(&mut repo, c.conta(), 1, canal, 7662).expect_err("canal deve recusar");
            assert_eq!(
                erro,
                StoreError::InvariantViolation(esperado),
                "canal {canal}"
            );
        }
    });
}

async fn preparar_sessao_de_comercio(pool: &PgPool) -> (Cenario, SessionId) {
    garantir_canal(pool).await;
    let c = novo_personagem(pool).await;
    sqlx::query("UPDATE game.character SET coin = 500000 WHERE id = $1")
        .bind(c.character_id)
        .execute(pool)
        .await
        .expect("saldo inicial");
    let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
    let aberta = abrir_sessao(&mut repo, c.conta(), 1, 1, 7662).expect("abrir");
    selecionar_personagem(&mut repo, aberta.session_id, c.conta(), c.personagem())
        .expect("selecionar");
    (c, aberta.session_id)
}

fn disputar_comercio(
    pool: &PgPool,
    sessao: SessionId,
    cenario: &Cenario,
    trades: [CharacterTradeSave; 2],
) -> Vec<Result<CommitReceipt, StoreError>> {
    let barreira = std::sync::Arc::new(std::sync::Barrier::new(2));
    let mut tarefas = Vec::new();
    for trade in trades {
        let pool = pool.clone();
        let barreira = std::sync::Arc::clone(&barreira);
        let conta = cenario.conta();
        let personagem = cenario.personagem();
        tarefas.push(std::thread::spawn(move || {
            let mut repo = AdaptadorCore::de(Pool::de(pool));
            barreira.wait();
            salvar_comercio_personagem(&mut repo, sessao, conta, personagem, trade)
        }));
    }
    tarefas
        .into_iter()
        .map(|tarefa| tarefa.join().expect("thread do comércio"))
        .collect()
}

fn assert_um_vencedor<T: std::fmt::Debug>(resultados: &[Result<T, StoreError>], contexto: &str) {
    assert_eq!(
        resultados
            .iter()
            .filter(|resultado| resultado.is_ok())
            .count(),
        1,
        "apenas uma operação com o mesmo saldo vence ({contexto}): {resultados:?}"
    );
    for resultado in resultados {
        if let Err(erro) = resultado {
            assert_eq!(erro, &StoreError::VersionConflict, "{contexto}");
        }
    }
}

#[test]
fn compras_concorrentes_com_o_mesmo_saldo_so_uma_persiste() {
    executar(async {
        let pool = comum_pool().await;
        let (c, sessao) = preparar_sessao_de_comercio(&pool).await;
        let item = ItemResumo {
            index: 591,
            qty: 2,
            ..ItemResumo::VAZIO
        };
        let compra = CharacterTradeSave {
            coin_expected: 500_000,
            coin_after: 375_000,
            slot: 19,
            expected_item: None,
            after_item: Some(item),
        };
        let resultados = disputar_comercio(&pool, sessao, &c, [compra.clone(), compra]);
        assert_um_vencedor(&resultados, "compra");
        let (coin, versao): (i64, i64) =
            sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("personagem");
        assert_eq!(
            (coin, versao),
            (375_000, 1),
            "o conflito não debita duas vezes nem avança a versão"
        );
        let itens: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character_item WHERE character_id = $1 AND slot = 19",
        )
        .bind(c.character_id)
        .fetch_one(&pool)
        .await
        .expect("item comprado");
        assert_eq!(itens, 1, "o item não é duplicado");
    });
}

#[test]
fn compras_em_slots_diferentes_concorrentes_com_o_mesmo_saldo_so_uma_persiste() {
    executar(async {
        let pool = comum_pool().await;
        let (c, sessao) = preparar_sessao_de_comercio(&pool).await;
        let primeiro = ItemResumo {
            index: 591,
            qty: 2,
            ..ItemResumo::VAZIO
        };
        let segundo = ItemResumo {
            index: 1553,
            qty: 1,
            ..ItemResumo::VAZIO
        };
        let compra_18 = CharacterTradeSave {
            coin_expected: 500_000,
            coin_after: 375_000,
            slot: 18,
            expected_item: None,
            after_item: Some(primeiro),
        };
        let compra_19 = CharacterTradeSave {
            coin_expected: 500_000,
            coin_after: 400_000,
            slot: 19,
            expected_item: None,
            after_item: Some(segundo),
        };
        let resultados = disputar_comercio(&pool, sessao, &c, [compra_18, compra_19]);
        assert_um_vencedor(&resultados, "compras em slots diferentes");
        let (coin, versao): (i64, i64) =
            sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("personagem");
        let itens: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 AND slot IN (18, 19) ORDER BY slot",
        )
        .bind(c.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens comprados");
        assert_eq!(versao, 1, "apenas uma compra incrementa a versão");
        let estado_valido =
            (coin == 375_000 && itens == [(18, 591)]) || (coin == 400_000 && itens == [(19, 1553)]);
        assert!(
            estado_valido,
            "o estado final é exatamente o da compra do slot 18 (item 591, slot 19 vazio) ou o da compra do slot 19 (item 1553, slot 18 vazio): ({coin}, {itens:?})"
        );
    });
}

#[test]
fn compra_contra_venda_concorrentes_no_mesmo_saldo_so_uma_persiste() {
    executar(async {
        let pool = comum_pool().await;
        let (c, sessao) = preparar_sessao_de_comercio(&pool).await;
        let item = ItemResumo {
            index: 591,
            qty: 2,
            ..ItemResumo::VAZIO
        };
        sqlx::query(
            "INSERT INTO game.character_item
                    (character_id, slot, item_index, qty)
             VALUES ($1, 19, 591, 2)",
        )
        .bind(c.character_id)
        .execute(&pool)
        .await
        .expect("item para venda");
        let compra = CharacterTradeSave {
            coin_expected: 500_000,
            coin_after: 375_000,
            slot: 18,
            expected_item: None,
            after_item: Some(item),
        };
        let venda = CharacterTradeSave {
            coin_expected: 500_000,
            coin_after: 625_000,
            slot: 19,
            expected_item: Some(item),
            after_item: None,
        };
        let resultados = disputar_comercio(&pool, sessao, &c, [compra, venda]);
        assert_um_vencedor(&resultados, "compra contra venda");
        let (coin, versao): (i64, i64) =
            sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("personagem");
        let itens: Vec<i16> = sqlx::query_scalar(
            "SELECT slot FROM game.character_item
              WHERE character_id = $1 AND slot IN (18, 19) ORDER BY slot",
        )
        .bind(c.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens do comércio");
        assert_eq!(versao, 1, "apenas uma operação incrementa a versão");
        let estado_valido =
            (coin == 375_000 && itens == [18, 19]) || (coin == 625_000 && itens.is_empty());
        assert!(
            estado_valido,
            "o estado final é exatamente o da compra (item no slot 18, venda intacta) ou o da venda (slots 18 e 19 vazios): ({coin}, {itens:?})"
        );
    });
}

#[test]
fn comercio_grava_moeda_e_slot_com_cas_e_desfaz_em_falha() {
    executar(async {
        let pool = comum_pool().await;
        garantir_canal(&pool).await;
        let c = novo_personagem(&pool).await;
        sqlx::query("UPDATE game.character SET coin = 500000 WHERE id = $1")
            .bind(c.character_id)
            .execute(&pool)
            .await
            .expect("saldo inicial");
        let mut repo = AdaptadorCore::de(Pool::de(pool.clone()));
        let aberta = abrir_sessao(&mut repo, c.conta(), 1, 1, 7662).expect("abrir");
        selecionar_personagem(&mut repo, aberta.session_id, c.conta(), c.personagem())
            .expect("selecionar");
        let item = ItemResumo {
            index: 591,
            qty: 2,
            refine: 4,
            ancient: false,
            gem_effect: 0,
            gem_value: 0,
            flags: 0,
        };
        let compra = CharacterTradeSave {
            coin_expected: 500_000,
            coin_after: 375_000,
            slot: 19,
            expected_item: None,
            after_item: Some(item),
        };
        salvar_comercio_personagem(
            &mut repo,
            aberta.session_id,
            c.conta(),
            c.personagem(),
            compra,
        )
        .expect("compra atômica");
        let (coin, versao): (i64, i64) =
            sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("personagem");
        assert_eq!((coin, versao), (375_000, 1));
        let linha: (i32, i32, i16, bool, i16, i16) = sqlx::query_as(
            "SELECT item_index, qty, refine, ancient, gem_effect, gem_value
               FROM game.character_item WHERE character_id = $1 AND slot = 19",
        )
        .bind(c.character_id)
        .fetch_one(&pool)
        .await
        .expect("item comprado");
        assert_eq!(linha, (591, 2, 4, false, 0, 0));

        let stale = CharacterTradeSave {
            coin_expected: 500_000,
            coin_after: 1,
            slot: 20,
            expected_item: None,
            after_item: Some(item),
        };
        let erro = salvar_comercio_personagem(
            &mut repo,
            aberta.session_id,
            c.conta(),
            c.personagem(),
            stale,
        )
        .expect_err("saldo esperado vencido");
        assert_eq!(erro, StoreError::VersionConflict);
        let ocupado = CharacterTradeSave {
            coin_expected: 375_000,
            coin_after: 0,
            slot: 19,
            expected_item: None,
            after_item: Some(item),
        };
        let erro = salvar_comercio_personagem(
            &mut repo,
            aberta.session_id,
            c.conta(),
            c.personagem(),
            ocupado,
        )
        .expect_err("slot ocupado diverge do esperado vazio");
        assert_eq!(erro, StoreError::VersionConflict);
        let venda = CharacterTradeSave {
            coin_expected: 375_000,
            coin_after: 390_625,
            slot: 19,
            expected_item: Some(item),
            after_item: None,
        };
        salvar_comercio_personagem(
            &mut repo,
            aberta.session_id,
            c.conta(),
            c.personagem(),
            venda,
        )
        .expect("venda atômica");
        let (coin, versao): (i64, i64) =
            sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("personagem após venda");
        assert_eq!((coin, versao), (390_625, 2));
        let itens: i64 =
            sqlx::query_scalar("SELECT count(*) FROM game.character_item WHERE character_id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("contagem de itens");
        assert_eq!(itens, 0);

        let invalida = UnitOfWork::nova(Operacao::SaveCharacterTrade {
            session_id: aberta.session_id,
            account_id: c.conta(),
            character_id: c.personagem(),
            trade: CharacterTradeSave {
                coin_expected: 390_625,
                coin_after: 100,
                slot: 20,
                expected_item: None,
                after_item: Some(ItemResumo { qty: 0, ..item }),
            },
        });
        let erro = repo
            .commit(invalida)
            .expect_err("item inválido desfaz tudo");
        assert_eq!(
            erro,
            StoreError::InvariantViolation(InvariantViolation::Other)
        );
        let (coin, versao): (i64, i64) =
            sqlx::query_as("SELECT coin, version FROM game.character WHERE id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("personagem após rollback");
        assert_eq!(
            (coin, versao),
            (390_625, 2),
            "rollback preserva saldo e versão"
        );
        let itens: i64 =
            sqlx::query_scalar("SELECT count(*) FROM game.character_item WHERE character_id = $1")
                .bind(c.character_id)
                .fetch_one(&pool)
                .await
                .expect("contagem após rollback");
        assert_eq!(itens, 0);
    });
}
