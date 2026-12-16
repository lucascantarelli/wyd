//! Sessão/personagem persistidos do login CPSock via contrato C4 do `wyd-db`.
//!
//! O SQL, a transação e o mapeamento de constraint continuam no `wyd-db` (`AdaptadorCore`); o
//! servidor só encadeia os casos de uso do `wyd-core` e cumpre a porta
//! [`RepositorioSessao`]. A conexão de produção usa `WYD_DB_URL_GAME` (`wyd_game`).

use std::env;
use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::runtime::Runtime;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::{CoreRepository, StoreError};
use wyd_db::adaptador::postgres::core_repository::AdaptadorCore;
use wyd_db::pool::Pool;

use super::entrega::DSN_ENV;
use crate::porta::repositorio_sessao::RepositorioSessao;

/// DSN do papel `wyd_game` para sessão/personagem; vazia ou ausente desliga a persistência.
#[must_use]
pub fn url_do_ambiente() -> Option<String> {
    let url = env::var(DSN_ENV).ok()?;
    let url = url.trim();
    (!url.is_empty()).then(|| url.to_owned())
}

/// Adaptador PostgreSQL de sessão/personagem do canal.
pub struct SessaoPostgres {
    pool: PgPool,
    runtime: Option<Runtime>,
}

impl SessaoPostgres {
    /// Abre o pool assíncrono (usado por testes e por quem já tem runtime).
    ///
    /// # Errors
    ///
    /// Devolve o erro do driver quando a conexão não abre.
    pub async fn conectar(url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .acquire_timeout(Duration::from_secs(3))
            .connect(url)
            .await?;
        Ok(Self {
            pool,
            runtime: None,
        })
    }

    /// Monta o pool preguiçoso e mantém um runtime próprio para o login síncrono do CPSock.
    ///
    /// Não abre TCP no boot: banco indisponível deixa o listener de login de pé e cada login
    /// falha na primeira consulta, virando `StoreError::Unavailable` na porta. O erro aqui é só
    /// de runtime ou URL inválida, sempre sem DSN.
    ///
    /// # Errors
    ///
    /// Devolve uma linha de erro sem DSN quando o runtime não nasce ou a URL não monta o pool.
    pub fn abrir(url: &str) -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .map_err(|erro| format!("runtime de sessão: {erro}"))?;
        let _entrada = runtime.enter();
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .acquire_timeout(Duration::from_secs(3))
            .connect_lazy(url)
            .map_err(|_| String::from("conexão de sessão: URL inválida"))?;
        Ok(Self {
            pool,
            runtime: Some(runtime),
        })
    }

    /// Monta o adaptador sobre um pool já aberto (molde dos testes reais).
    #[must_use]
    pub fn de(pool: PgPool) -> Self {
        Self {
            pool,
            runtime: None,
        }
    }

    pub(super) fn core(&self) -> AdaptadorCore {
        AdaptadorCore::de(Pool::de(self.pool.clone()))
    }

    pub(super) fn em_contexto<T>(&self, operacao: impl FnOnce() -> T) -> T {
        match &self.runtime {
            Some(runtime) => runtime.block_on(async move { operacao() }),
            None => operacao(),
        }
    }
}

impl RepositorioSessao for SessaoPostgres {
    fn conta_por_login(&self, login: &str) -> Result<Option<AccountId>, StoreError> {
        self.em_contexto(|| self.core().conta_por_login(login))
    }

    fn abrir_sessao(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
    ) -> Result<SessionSnapshot, StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::sessao::abrir_sessao(
                &mut repositorio,
                conta,
                grupo,
                canal,
                versao_cliente,
            )
            .map(|recibo| recibo.estado_final)
        })
    }

    fn selecionar_personagem(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<(), StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::sessao::selecionar_personagem(
                &mut repositorio,
                sessao,
                conta,
                personagem,
            )
            .map(|_| ())
        })
    }

    fn liberar_sessao(&self, sessao: SessionId, motivo: ReleaseReason) -> Result<(), StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::sessao::liberar_sessao(&mut repositorio, sessao, motivo)
                .map(|_| ())
        })
    }

    fn carregar_sessao(&self, sessao: SessionId) -> Result<Option<SessionSnapshot>, StoreError> {
        self.em_contexto(|| self.core().load_session(sessao))
    }

    fn carregar_personagem(
        &self,
        personagem: CharacterId,
        conta: AccountId,
    ) -> Result<Option<CharacterSnapshot>, StoreError> {
        self.em_contexto(|| self.core().load_character(personagem, conta))
    }

    fn listar_personagens(&self, conta: AccountId) -> Result<Vec<PersonagemResumo>, StoreError> {
        self.em_contexto(|| self.core().listar_personagens(conta))
    }
}

#[cfg(test)]
mod testes {
    use std::time::Duration;

    use super::*;

    fn sem_servidor() -> SessaoPostgres {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("runtime");
        let pool = runtime.block_on(async {
            PgPoolOptions::new()
                .max_connections(1)
                .acquire_timeout(Duration::from_millis(100))
                .connect_lazy("postgres://127.0.0.1:1/wyd")
                .expect("pool")
        });
        SessaoPostgres {
            pool,
            runtime: Some(runtime),
        }
    }

    #[tokio::test]
    async fn conectar_sem_servidor_devolve_erro() {
        assert!(SessaoPostgres::conectar("postgres://127.0.0.1:1/wyd")
            .await
            .is_err());
    }

    #[test]
    fn abrir_sem_servidor_falha_na_primeira_consulta() {
        let adaptador = SessaoPostgres::abrir("postgres://127.0.0.1:1/wyd")
            .expect("pool preguiçoso não exige servidor no boot");
        let indisponivel = |erro: StoreError| {
            assert!(matches!(erro, StoreError::Unavailable { .. }), "{erro:?}");
        };
        indisponivel(adaptador.conta_por_login("teste01").expect_err("conta"));
        let curto = sem_servidor();
        indisponivel(
            curto
                .abrir_sessao(AccountId::novo(1), 1, 1, 7662)
                .expect_err("abertura"),
        );
        indisponivel(
            curto
                .selecionar_personagem(SessionId::novo(1), AccountId::novo(1), CharacterId::novo(1))
                .expect_err("seleção"),
        );
        indisponivel(
            curto
                .liberar_sessao(SessionId::novo(1), ReleaseReason::Disconnect)
                .expect_err("liberação"),
        );
        indisponivel(
            curto
                .carregar_sessao(SessionId::novo(1))
                .expect_err("leitura de sessão"),
        );
        indisponivel(
            curto
                .carregar_personagem(CharacterId::novo(1), AccountId::novo(1))
                .expect_err("leitura de personagem"),
        );
        indisponivel(
            curto
                .listar_personagens(AccountId::novo(1))
                .expect_err("listagem de personagens"),
        );
    }

    #[test]
    fn abrir_com_url_invalida_devolve_erro_sem_vazar_dsn() {
        let erro = SessaoPostgres::abrir("postgres://usuario:segredo@[::1/wyd")
            .err()
            .expect("URL inválida falha no boot");
        assert!(erro.contains("URL inválida"), "{erro}");
        assert!(!erro.contains("segredo"), "{erro}");
    }
}
