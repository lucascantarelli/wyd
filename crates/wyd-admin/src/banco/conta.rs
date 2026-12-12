//! Transação de provisionamento de conta de jogo (`POST /accounts`, `RF-POR-004`).
//!
//! A conta e a carteira nascem na mesma transação, com o mesmo `Idempotency-Key` e uma linha de
//! `ops.audit_log`. O `SELECT pg_advisory_xact_lock` serializa a criação por pessoa, de modo que
//! duas chamadas concorrentes não furem o teto de cinco contas nem disputem a mesma vaga.
//!
//! A partir da W4 o SQL mora em `wyd_db::porta::conta`; este módulo só monta o pedido e traduz
//! o resultado para o contrato C4.

use super::{Banco, PRAZO_TRANSACAO};
use crate::dominio::conta::cadastro::CorpoConta;
use crate::dominio::conta::cadastro::RespostaConta;
use crate::dominio::conta::ErroConta;
use tokio::time::timeout;

/// Pedido de provisionamento já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoConta {
    /// Pessoa dona da conta nova.
    pub person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoConta,
}

/// Resultado de um provisionamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoConta {
    /// A conta e a carteira foram gravadas e auditadas.
    Executada(RespostaConta),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}

impl Banco {
    /// Cria a conta e a carteira com idempotência, trava por pessoa e auditoria.
    ///
    /// Delegado ao `wyd-db` (W4): o SQL mora em `wyd_db::porta::conta`.
    pub async fn criar_conta(&self, pedido: &PedidoConta) -> Result<ResultadoConta, ErroConta> {
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::conta::criar_conta(
                self.pool().inner(),
                pedido.person_id,
                &pedido.corpo.login,
                &pedido.corpo.password_hash,
                &pedido.corpo.pin_hash,
                &pedido.chave,
                &pedido.corpo_json,
            ),
        )
        .await
        {
            Ok(Ok(wyd_db::porta::conta::ResultadoContaDb::Executada(c))) => {
                Ok(ResultadoConta::Executada(RespostaConta {
                    id: c.id,
                    slot: c.slot,
                    coin: c.coin,
                    audit_id: c.audit_id,
                }))
            }
            Ok(Ok(wyd_db::porta::conta::ResultadoContaDb::Replay { status, corpo })) => {
                Ok(ResultadoConta::Replay { status, corpo })
            }
            Ok(Err(erro)) => Err(map_erro_conta(erro)),
            Err(_) => Err(ErroConta::ErroInterno),
        }
    }
}

fn map_erro_conta(erro: wyd_db::porta::conta::ErroContaDb) -> ErroConta {
    match erro {
        wyd_db::porta::conta::ErroContaDb::BancoIndisponivel => ErroConta::BancoIndisponivel,
        wyd_db::porta::conta::ErroContaDb::SemVaga => ErroConta::SemVaga,
        wyd_db::porta::conta::ErroContaDb::LoginEmUso => ErroConta::LoginEmUso,
        wyd_db::porta::conta::ErroContaDb::PessoaNaoEncontrada => ErroConta::PessoaNaoEncontrada,
        wyd_db::porta::conta::ErroContaDb::RegraViolacao => ErroConta::RegraViolacao,
        wyd_db::porta::conta::ErroContaDb::IdempotenciaReusada => ErroConta::IdempotenciaReusada,
        wyd_db::porta::conta::ErroContaDb::IdempotenciaEmExecucao => {
            ErroConta::IdempotenciaEmExecucao
        }
        wyd_db::porta::conta::ErroContaDb::ErroInterno => ErroConta::ErroInterno,
    }
}
