//! Casos do adaptador PostgreSQL do contrato C4 (`CoreRepository`) contra PostgreSQL 17 real.
//!
//! Prova a leitura de conta por login, as duas leituras independentes, a
//! abertura/seleção/liberação por UoW, a atomicidade (tudo ou nada), a
//! idempotência da liberação, o checkpoint de posição e o mapeamento das
//! recusas tipadas sem expor SQLSTATE, linha ou SQL. Cada cenário usa chave única
//! e roda no runtime multi-thread que o `wyd-server` usa.

use std::sync::atomic::{AtomicU64, Ordering};

use sqlx::PgPool;
use wyd_core::aplicacao::sessao::{
    abrir_sessao, liberar_sessao, salvar_posicao_personagem, selecionar_personagem,
};
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::posicao::Ponto;
use wyd_core::modelo::sessao::{Operacao, ReleaseReason, UnitOfWork};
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
         VALUES (1, 1, '127.0.0.1', 10, false, 'normal') ON CONFLICT DO NOTHING",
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
