//! Conexão, pool e transações do `wyd-admin` (contrato C4, página `banco.md`).
//!
//! O processo usa **um pool por processo** e uma transação por mutação. A
//! transação roda em `READ COMMITTED`, com `statement_timeout` de 2 s,
//! `lock_timeout` de 1,5 s e deadline de 2 s no processo. O papel de runtime é
//! `wyd_admin`; o preflight recusa subir com qualquer outro `current_user`.
//!
//! A partir da W4 o SQL de todos os agregados mora em `wyd-db`
//! (`porta/<agregado>.rs`); este módulo guarda só a conexão, a checagem de papel
//! e a tradução das portas para o envelope do contrato. O módulo de cada
//! agregado é uma delegação fina, sem consulta própria.

use crate::dominio::moderacao::acao::CorpoModeracao;
use crate::dominio::moderacao::acao::RespostaModeracao;
use crate::dominio::moderacao::ErroModeracao;
use std::fmt;
use std::time::Duration;
use wyd_db::pool::{ConfiguracaoPool, Pool};

mod canal;
mod carteira;
mod conta;
mod conteudo;
mod controle;
mod economia;
mod mercado;
mod porta;
mod porta_leitura;
mod portal_cms;
mod portal_comum;
mod portal_mercado;
mod portal_painel;
mod portal_pessoa;
mod resultado;
mod sessao_portal;
pub use canal::{PedidoCanal, ResultadoCanal};
pub use carteira::{PedidoAjuste, ResultadoAjuste};
pub use conta::{PedidoConta, ResultadoConta};
pub use controle::{PedidoBroadcast, PedidoKick, ResultadoBroadcast, ResultadoKick};
pub use economia::{PedidoImposto, PedidoPreco, ResultadoImposto, ResultadoPreco};
pub use mercado::{
    PedidoCancelamento, PedidoCustodia, PedidoDevolucao, PedidoEntrega, PedidoMovimento,
    ResultadoCustodia, ResultadoMovimento,
};
pub use resultado::ResultadoAcao;
pub use sessao_portal::{SessaoLida, SessaoListada};

/// Deadline da transação no processo.
pub const PRAZO_TRANSACAO: Duration = Duration::from_secs(2);
/// Deadline de aquisição de conexão do pool.
pub const PRAZO_AQUISICAO: Duration = Duration::from_secs(30);
/// Conexões máximas do pool por processo.
pub const MAX_CONEXOES: u32 = 10;
/// Tempo ocioso antes de o pool fechar uma conexão.
pub const OCIOSIDADE_MAX: Duration = Duration::from_secs(600);
/// Vida máxima de uma conexão do pool.
pub const VIDA_MAX: Duration = Duration::from_secs(1800);
/// Prazo total de kick/broadcast: 2 s de transação mais 1,5 s de ack do controle.
pub const PRAZO_CONTROLE_TOTAL: Duration = Duration::from_millis(3500);

/// Erro de conexão ou consulta do pool.
#[derive(Debug)]
pub enum ErroBanco {
    /// O pool não conseguiu abrir conexão (reservado; hoje não usado em produção).
    Conexao(String),
    /// `current_user` não é o papel de runtime esperado.
    PapelInesperado(String),
    /// O `wyd-db` não conseguiu abrir o pool.
    Criacao(wyd_db::erro::ErroRepositorio),
    /// A consulta de idempotência falhou.
    Consulta(String),
}

impl fmt::Display for ErroBanco {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroBanco::Conexao(erro) => write!(f, "falha de conexao: {erro}"),
            ErroBanco::Criacao(erro) => write!(f, "falha de conexao: {erro}"),
            ErroBanco::Consulta(erro) => write!(f, "falha de consulta: {erro}"),
            ErroBanco::PapelInesperado(papel) => {
                write!(f, "papel inesperado: {papel} (esperado wyd_admin)")
            }
        }
    }
}

impl std::error::Error for ErroBanco {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroBanco::Conexao(_) => None,
            ErroBanco::Criacao(erro) => Some(erro),
            ErroBanco::PapelInesperado(_) | ErroBanco::Consulta(_) => None,
        }
    }
}

/// Pedido de moderação já validado na forma e pronto para a transação.
#[derive(Debug, Clone)]
pub struct PedidoModeracao {
    /// Conta alvo do caminho.
    pub conta_id: i64,
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoModeracao,
}

/// Resultado de uma moderação persistida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoModeracao {
    /// A ação executou e foi auditada.
    Executada(RespostaModeracao),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}

/// Estado de uma ação consultada por `GET /actions/{key}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoAcao {
    /// Ação concluída, com status e corpo gravados.
    Concluida {
        /// Status HTTP original.
        status: u16,
        /// Corpo original.
        corpo: String,
    },
    /// Ação registrada como falha.
    Falha,
}

/// Pool e transações do `wyd-admin`.
#[derive(Debug, Clone)]
pub struct Banco {
    pool: Pool,
}

impl Banco {
    /// Abre o pool com os defaults documentados e confere `current_user`.
    ///
    /// Defaults: 10 conexões, aquisição em até 30 s, ociosidade de 10 min e
    /// vida máxima de 30 min. O teto HTTP é separado: 32 conexões simultâneas.
    pub async fn conectar(dsn: &str) -> Result<Self, ErroBanco> {
        let config = ConfiguracaoPool {
            max_conexoes: MAX_CONEXOES,
            prazo_aquisicao: PRAZO_AQUISICAO,
            ociosidade_max: OCIOSIDADE_MAX,
            vida_max: VIDA_MAX,
        };
        let pool = Pool::criar(dsn, &config)
            .await
            .map_err(ErroBanco::Criacao)?;
        Self::de_pool(pool).await
    }

    /// Usa um pool já aberto (opaco do `wyd-db`) e confere `current_user`.
    pub async fn com_pool(pool: Pool) -> Result<Self, ErroBanco> {
        Self::de_pool(pool).await
    }

    /// Usa o pool opaco do `wyd-db` e confere `current_user`.
    async fn de_pool(pool: Pool) -> Result<Self, ErroBanco> {
        let banco = Self { pool };
        banco.verificar_papel().await?;
        Ok(banco)
    }

    /// Pool subjacente (opaco do `wyd-db`; consulta e testes usam `.inner()`).
    pub fn pool(&self) -> &Pool {
        &self.pool
    }

    /// Recusa qualquer `current_user` diferente de `wyd_admin`.
    pub async fn verificar_papel(&self) -> Result<(), ErroBanco> {
        let atual = self
            .pool
            .usuario_atual()
            .await
            .map_err(|e| ErroBanco::Consulta(e.to_string()))?;
        if atual != "wyd_admin" {
            return Err(ErroBanco::PapelInesperado(atual));
        }
        Ok(())
    }

    /// `/ready`: faz um `SELECT` real em até 2 s e devolve `false` se o pool ou o banco falhar.
    pub async fn pronto(&self) -> bool {
        matches!(
            tokio::time::timeout(
                PRAZO_TRANSACAO,
                wyd_db::porta::idempotencia::pronto(self.pool().inner()),
            )
            .await,
            Ok(true)
        )
    }

    /// Executa a moderação com idempotência, auditoria e rollback.
    ///
    /// A linha de `ops.idempotency_record` é reservada com `SAVEPOINT`; o replay
    /// de uma ação concluída não reexecuta nada. Erros de infraestrutura
    /// desfazem a transação inteira. `55P03` na chave vira
    /// [`ErroModeracao::IdempotenciaEmExecucao`].
    pub async fn moderar(
        &self,
        pedido: &PedidoModeracao,
    ) -> Result<ResultadoModeracao, ErroModeracao> {
        match tokio::time::timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::moderacao::moderar(
                self.pool().inner(),
                pedido.conta_id,
                pedido.staff_person_id,
                pedido.corpo.blocked,
                pedido.corpo.reason.clone(),
                pedido.corpo.expected_blocked,
                &pedido.trace_id,
                &pedido.chave,
                &pedido.corpo_json,
            ),
        )
        .await
        {
            Ok(Ok(wyd_db::porta::moderacao::ResultadoModeracaoDb::Executada(c))) => {
                Ok(ResultadoModeracao::Executada(RespostaModeracao {
                    account_id: c.account_id,
                    blocked: c.blocked,
                    blocked_at: c.blocked_at,
                    audit_id: c.audit_id as u64,
                }))
            }
            Ok(Ok(wyd_db::porta::moderacao::ResultadoModeracaoDb::Replay { status, corpo })) => {
                Ok(ResultadoModeracao::Replay { status, corpo })
            }
            Ok(Err(e)) => Err(map_erro_moderacao(e)),
            Err(_) => Err(ErroModeracao::ErroInterno),
        }
    }

    /// Consulta uma ação concluída ou falha por `(caller, key)`.
    ///
    /// A rota do contrato não carrega método/rota-modelo; a consulta usa o
    /// chamador fixo `portal` e a chave, pegando a linha mais recente. A
    /// ambiguidade entre rotas está registrada como ponto aberto na página.
    pub async fn consultar_acao(&self, chave: &str) -> Result<Option<EstadoAcao>, ErroBanco> {
        let estado = tokio::time::timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::idempotencia::consultar_acao(self.pool().inner(), chave),
        )
        .await
        .map_err(|_| ErroBanco::Consulta("tempo limite de 2 s esgotado".to_string()))?
        .map_err(|erro| ErroBanco::Consulta(format!("{erro:?}")))?;
        Ok(estado.map(|estado| match estado {
            wyd_db::porta::idempotencia::EstadoAcaoDb::Concluida { status, corpo } => {
                EstadoAcao::Concluida { status, corpo }
            }
            wyd_db::porta::idempotencia::EstadoAcaoDb::Falha => EstadoAcao::Falha,
        }))
    }
}

fn map_erro_moderacao(e: wyd_db::porta::moderacao::ErroModeracaoDb) -> ErroModeracao {
    use wyd_db::porta::moderacao::ErroModeracaoDb as D;
    match e {
        D::BancoIndisponivel => ErroModeracao::BancoIndisponivel,
        D::ContaNaoEncontrada => ErroModeracao::ContaNaoEncontrada,
        D::EstadoDivergente => ErroModeracao::EstadoDivergente,
        D::MotivoInvalido => ErroModeracao::MotivoInvalido,
        D::StaffInvalido => ErroModeracao::StaffInvalido,
        D::IdempotenciaReusada => ErroModeracao::IdempotenciaReusada,
        D::IdempotenciaEmExecucao => ErroModeracao::IdempotenciaEmExecucao,
        D::ErroInterno => ErroModeracao::ErroInterno,
    }
}
