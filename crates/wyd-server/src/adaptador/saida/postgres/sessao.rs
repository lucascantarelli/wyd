//! Sessão/personagem persistidos do login CPSock via contrato C4 do `wyd-db`.
//!
//! O SQL, a transação e o mapeamento de constraint continuam no `wyd-db` (`AdaptadorCore`); o
//! servidor só encadeia os casos de uso do `wyd-core` e cumpre a porta
//! [`RepositorioSessao`]. A conexão de produção usa `WYD_DB_URL_GAME` (`wyd_game`).

use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tokio::runtime::Runtime;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sessao::{CharacterSnapshot, ReleaseReason, SessionSnapshot};
use wyd_core::porta::core_repository::{CoreRepository, InvariantViolation, StoreError};
use wyd_db::adaptador::postgres::core_repository::AdaptadorCore;
use wyd_db::pool::Pool;

mod ambiente;
mod personagem;
pub use ambiente::url_do_ambiente;

use crate::dominio::canal_regras::{ConfiguracaoDoCanal, EstadoDoCanal, PapelDoCanal};
use crate::dominio::conversa::AtributosDeChat;
use crate::dominio::personagem::NovoPersonagem;
use crate::porta::repositorio_sessao::RepositorioSessao;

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

    /// Verdadeiro quando o banco configurado responde a `SELECT 1` em até 1 s.
    ///
    /// Não registra DSN nem erro do driver; devolve só o estado para a sonda `/ready`.
    #[must_use]
    pub fn banco_alcancavel(&self) -> bool {
        match &self.runtime {
            Some(runtime) => runtime.block_on(banco_responde(&self.pool)),
            None => match tokio::runtime::Handle::try_current() {
                Ok(handle)
                    if matches!(
                        handle.runtime_flavor(),
                        tokio::runtime::RuntimeFlavor::MultiThread
                    ) =>
                {
                    tokio::task::block_in_place(|| handle.block_on(banco_responde(&self.pool)))
                }
                _ => false,
            },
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

async fn banco_responde(pool: &PgPool) -> bool {
    tokio::time::timeout(
        Duration::from_secs(1),
        sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(pool),
    )
    .await
    .is_ok_and(|resultado| resultado.is_ok())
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

    fn criar_personagem(
        &self,
        conta: AccountId,
        novo: NovoPersonagem,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        let banco = personagem::banco_de(&novo);
        self.em_contexto(|| self.core().criar_personagem(conta, &banco))
    }

    fn excluir_personagem(
        &self,
        conta: AccountId,
        slot: i16,
        nome: &str,
    ) -> Result<Vec<PersonagemResumo>, StoreError> {
        self.em_contexto(|| self.core().excluir_personagem(conta, slot, nome))
    }

    fn abrir_sessao_com_troca(
        &self,
        conta: AccountId,
        grupo: i16,
        canal: i16,
        versao_cliente: i32,
        digest: [u8; 32],
        expira_em: i64,
    ) -> Result<SessionSnapshot, StoreError> {
        self.em_contexto(|| {
            let mut repositorio = self.core();
            wyd_core::aplicacao::sessao::abrir_sessao_com_troca(
                &mut repositorio,
                conta,
                grupo,
                canal,
                versao_cliente,
                digest,
                expira_em,
            )
            .map(|recibo| recibo.estado_final)
        })
    }

    fn atributos_de_chat(
        &self,
        personagem: CharacterId,
        conta: AccountId,
    ) -> Result<AtributosDeChat, StoreError> {
        let lidos = self.em_contexto(|| self.core().atributos_de_chat(personagem, conta))?;
        let padrao = AtributosDeChat::padrao();
        Ok(lidos.map_or(padrao, |banco| AtributosDeChat {
            party: None,
            guilda: banco.guilda.and_then(|id| u64::try_from(id).ok()),
            staff: banco.staff,
        }))
    }

    fn estado_do_canal(&self, grupo: i16, canal: i16) -> Result<Option<EstadoDoCanal>, StoreError> {
        self.em_contexto(|| {
            let Some(linha) = self.core().canal_do_grupo(grupo, canal)? else {
                return Ok(None);
            };
            let papel = PapelDoCanal::de_texto(&linha.role)
                .ok_or(StoreError::InvariantViolation(InvariantViolation::Other))?;
            let sessoes_vivas = u32::try_from(linha.sessoes_vivas)
                .map_err(|_| StoreError::InvariantViolation(InvariantViolation::Other))?;
            Ok(Some(EstadoDoCanal {
                configuracao: ConfiguracaoDoCanal {
                    enabled: linha.enabled,
                    max_players: linha.max_players,
                    maintenance: linha.maintenance,
                    papel,
                },
                sessoes_vivas,
            }))
        })
    }
}

#[cfg(test)]
mod testes;
