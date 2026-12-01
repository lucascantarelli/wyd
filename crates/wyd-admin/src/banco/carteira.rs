//! Persistência do ajuste de carteira (ADM-05, C4 §4.2, `acoes.md` §2).
//!
//! A operação inteira roda em uma transação `READ COMMITTED` de 2 s: trava a
//! linha de `game.account_wallet`, confere `expected_coin`, atualiza o saldo,
//! insere **uma** linha em `game.account_ledger` com `balance_after` e grava
//! `ops.audit_log` com o mesmo `trace_id`. A chave de idempotência é reservada
//! e fechada nessa mesma transação, como em qualquer ação do contrato C4.

use super::{
    codigo_sql, concluir_idempotencia, falhar_idempotencia, iniciar_idempotencia, Banco, InicioSql,
    CHAMADOR, PRAZO_TRANSACAO, ROTA_CARTEIRA,
};
use crate::acoes::carteira::{calcular_novo_saldo, CorpoAjuste, ErroCarteira, RespostaAjuste};
use crate::idempotencia::ContextoIdempotencia;
use sqlx::{Postgres, Transaction};
use tokio::time::timeout;

const ACAO_CARTEIRA: &str = "admin.wallet.adjust";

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
        match timeout(PRAZO_TRANSACAO, self.ajustar_carteira_interno(pedido)).await {
            Ok(resultado) => resultado,
            Err(_) => Err(ErroCarteira::ErroInterno),
        }
    }

    async fn ajustar_carteira_interno(
        &self,
        pedido: &PedidoAjuste,
    ) -> Result<ResultadoAjuste, ErroCarteira> {
        let mut tx = self.abrir_transacao_carteira().await?;
        let ctx = contexto_carteira(pedido);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroCarteira::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoAjuste::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        match persistir_ajuste(&mut tx, pedido).await {
            Ok(resposta) => {
                let corpo = resposta.para_json();
                if let Err(erro) = concluir_idempotencia(
                    &mut tx,
                    &ctx,
                    200,
                    &corpo,
                    Some(resposta.audit_id as u64),
                )
                .await
                {
                    let _ = tx.rollback().await;
                    return Err(ErroCarteira::from(erro));
                }
                tx.commit().await.map_err(|_| ErroCarteira::ErroInterno)?;
                Ok(ResultadoAjuste::Executada(resposta))
            }
            Err(erro)
                if matches!(
                    erro,
                    ErroCarteira::CarteiraNaoEncontrada
                        | ErroCarteira::EstadoDivergente
                        | ErroCarteira::RegraViolacao
                ) =>
            {
                falhar_idempotencia(&mut tx, &ctx)
                    .await
                    .map_err(ErroCarteira::from)?;
                tx.commit().await.map_err(|_| ErroCarteira::ErroInterno)?;
                Err(erro)
            }
            Err(erro) => {
                let _ = tx.rollback().await;
                Err(erro)
            }
        }
    }

    async fn abrir_transacao_carteira(&self) -> Result<Transaction<'_, Postgres>, ErroCarteira> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|_| ErroCarteira::BancoIndisponivel)?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroCarteira::ErroInterno)?;
        sqlx::query("SET LOCAL statement_timeout = '2s'")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroCarteira::ErroInterno)?;
        // Mesmo motivo do módulo `banco`: 1,5 s deixa o `55P03` da chave
        // chegar antes do deadline de 2 s e virar 409, não 500.
        sqlx::query("SET LOCAL lock_timeout = '1500ms'")
            .execute(&mut *tx)
            .await
            .map_err(|_| ErroCarteira::ErroInterno)?;
        Ok(tx)
    }
}

fn contexto_carteira(pedido: &PedidoAjuste) -> ContextoIdempotencia {
    ContextoIdempotencia::novo(
        CHAMADOR,
        "POST",
        ROTA_CARTEIRA,
        pedido.chave.clone(),
        &pedido.corpo_json,
    )
}

async fn persistir_ajuste(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoAjuste,
) -> Result<RespostaAjuste, ErroCarteira> {
    let atual: Option<i64> =
        sqlx::query_scalar("SELECT coin FROM game.account_wallet WHERE account_id = $1 FOR UPDATE")
            .bind(pedido.conta_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|erro| erro_sql_carteira(&erro))?;

    let atual = atual.ok_or(ErroCarteira::CarteiraNaoEncontrada)?;
    if atual != pedido.corpo.expected_coin {
        return Err(ErroCarteira::EstadoDivergente);
    }
    let novo = calcular_novo_saldo(atual, pedido.corpo.delta)?;

    let atualizadas = sqlx::query("UPDATE game.account_wallet SET coin = $2 WHERE account_id = $1")
        .bind(pedido.conta_id)
        .bind(novo)
        .execute(&mut **tx)
        .await
        .map_err(|erro| erro_sql_carteira(&erro))?
        .rows_affected();
    if atualizadas != 1 {
        return Err(ErroCarteira::CarteiraNaoEncontrada);
    }

    let ledger_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO game.account_ledger (account_id, delta, balance_after, reason)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(pedido.conta_id)
    .bind(pedido.corpo.delta)
    .bind(novo)
    .bind(&pedido.corpo.reason)
    .fetch_one(&mut **tx)
    .await
    .map_err(|erro| erro_sql_carteira(&erro))?;

    let detalhe = serde_json::json!({
        "before": { "coin": atual },
        "after": { "coin": novo },
        "delta": pedido.corpo.delta,
        "ledger_id": ledger_id,
        "trace_id": pedido.trace_id,
    })
    .to_string();
    let audit_id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('person', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(pedido.staff_person_id)
    .bind(ACAO_CARTEIRA)
    .bind(format!("account:{}", pedido.conta_id))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(|erro| erro_sql_carteira(&erro))?;

    Ok(RespostaAjuste {
        account_id: pedido.conta_id,
        coin: novo,
        ledger_id,
        audit_id,
    })
}

fn erro_sql_carteira(erro: &sqlx::Error) -> ErroCarteira {
    match codigo_sql(erro).as_deref() {
        Some("42501") | Some("08000") | Some("08003") | Some("08006") | Some("08001")
        | Some("57P01") => ErroCarteira::BancoIndisponivel,
        Some("23503") => ErroCarteira::CarteiraNaoEncontrada,
        Some("23514") => ErroCarteira::RegraViolacao,
        _ => ErroCarteira::ErroInterno,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contexto_usa_rota_modelo_e_chamador_do_contrato() {
        let pedido = PedidoAjuste {
            conta_id: 1,
            staff_person_id: 2,
            trace_id: "t".into(),
            chave: "chave-carteira-0001".into(),
            corpo_json: r#"{"delta":-1,"reason":"x","expected_coin":1}"#.into(),
            corpo: CorpoAjuste {
                delta: -1,
                reason: "x".into(),
                expected_coin: 1,
            },
        };
        let ctx = contexto_carteira(&pedido);
        assert_eq!(ctx.chamador, CHAMADOR);
        assert_eq!(ctx.metodo, "POST");
        assert_eq!(ctx.rota, ROTA_CARTEIRA);
        assert_eq!(ctx.chave, "chave-carteira-0001");
    }
}
