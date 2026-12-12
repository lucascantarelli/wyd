//! Persistência do ajuste de carteira (ADM-05, C4 §4.2, `acoes.md` §2).
//!
//! A operação inteira roda em uma transação `READ COMMITTED` de 2 s: trava a
//! linha de `game.account_wallet`, confere `expected_coin`, atualiza o saldo,
//! insere **uma** linha em `game.account_ledger` com `balance_after` e grava
//! `ops.audit_log` com o mesmo `trace_id`. A chave de idempotência é reservada
//! e fechada nessa mesma transação, como em qualquer ação do contrato C4.
//!
//! A partir da W4 o SQL mora em `wyd_db::porta::carteira`; este módulo só valida
//! a forma, monta o pedido e traduz o resultado.

use super::{Banco, PRAZO_TRANSACAO};
use crate::dominio::carteira::ajuste::CorpoAjuste;
use crate::dominio::carteira::ajuste::RespostaAjuste;
use crate::dominio::carteira::ErroCarteira;
use tokio::time::timeout;

/// Pedido de ajuste já validado na forma e pronto para a transação.
#[derive(Debug, Clone)]
pub struct PedidoAjuste {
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
    pub corpo: CorpoAjuste,
}

/// Resultado de um ajuste de carteira.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoAjuste {
    /// A ação executou e foi auditada.
    Executada(RespostaAjuste),
    /// A chave já estava concluída; devolve o corpo gravado.
    Replay {
        /// Status HTTP gravado.
        status: u16,
        /// Corpo gravado.
        corpo: String,
    },
}

impl Banco {
    /// Executa o ajuste com idempotência, ledger, auditoria e rollback.
    ///
    /// O corpo é validado antes de abrir a transação: JSON inválido, `delta`
    /// zero ou motivo fora de 1–64 não tocam o banco. Erros de infraestrutura
    /// desfazem a transação inteira; `55P03` na chave vira
    /// [`ErroCarteira::IdempotenciaEmExecucao`].
    pub async fn ajustar_carteira(
        &self,
        pedido: &PedidoAjuste,
    ) -> Result<ResultadoAjuste, ErroCarteira> {
        pedido.corpo.validar()?;
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::carteira::ajustar_carteira(
                self.pool().inner(),
                pedido.conta_id,
                pedido.staff_person_id,
                pedido.corpo.delta,
                &pedido.corpo.reason,
                pedido.corpo.expected_coin,
                &pedido.trace_id,
                &pedido.chave,
                &pedido.corpo_json,
            ),
        )
        .await
        {
            Ok(Ok(wyd_db::porta::carteira::ResultadoCarteiraDb::Executada(c))) => {
                Ok(ResultadoAjuste::Executada(RespostaAjuste {
                    account_id: c.account_id,
                    coin: c.coin,
                    ledger_id: c.ledger_id,
                    audit_id: c.audit_id,
                }))
            }
            Ok(Ok(wyd_db::porta::carteira::ResultadoCarteiraDb::Replay { status, corpo })) => {
                Ok(ResultadoAjuste::Replay { status, corpo })
            }
            Ok(Err(e)) => Err(map_erro_carteira(e)),
            Err(_) => Err(ErroCarteira::ErroInterno),
        }
    }
}

fn map_erro_carteira(e: wyd_db::porta::carteira::ErroCarteiraDb) -> ErroCarteira {
    match e {
        wyd_db::porta::carteira::ErroCarteiraDb::BancoIndisponivel => {
            ErroCarteira::BancoIndisponivel
        }
        wyd_db::porta::carteira::ErroCarteiraDb::CarteiraNaoEncontrada => {
            ErroCarteira::CarteiraNaoEncontrada
        }
        wyd_db::porta::carteira::ErroCarteiraDb::EstadoDivergente => ErroCarteira::EstadoDivergente,
        wyd_db::porta::carteira::ErroCarteiraDb::RegraViolacao => ErroCarteira::RegraViolacao,
        wyd_db::porta::carteira::ErroCarteiraDb::IdempotenciaReusada => {
            ErroCarteira::IdempotenciaReusada
        }
        wyd_db::porta::carteira::ErroCarteiraDb::IdempotenciaEmExecucao => {
            ErroCarteira::IdempotenciaEmExecucao
        }
        wyd_db::porta::carteira::ErroCarteiraDb::ErroInterno => ErroCarteira::ErroInterno,
    }
}
