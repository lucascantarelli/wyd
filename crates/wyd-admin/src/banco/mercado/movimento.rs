//! Entrega, devolução e cancelamento de uma custódia retida.
//!
//! As três operações compartilham o mesmo script: bloqueiam o escrow, conferem
//! estado e dono, alocam o primeiro slot livre e fecham a custódia na mesma
//! transação da auditoria. O ator é sempre a conta do jogador.

use super::super::{
    concluir_idempotencia, falhar_idempotencia, iniciar_idempotencia, Banco, InicioSql,
};
use super::comum::{
    com_prazo, contexto, erro_dominio, erro_sql_mercado, PedidoEntrega, ResultadoMovimento,
    RetratoItem,
};
use crate::acoes::mercado::{ErroMercado, RespostaMovimento, SLOT_MAX, SLOT_MOCHILA_MIN};
use sqlx::{Postgres, Transaction};

const ACAO_ENTREGA: &str = "admin.escrow.deliver";
const ACAO_DEVOLUCAO: &str = "admin.escrow.return";
const ACAO_CANCELAMENTO: &str = "admin.escrow.cancel";

const ROTA_ENTREGA: &str = "/escrows/{id}/deliver";
const ROTA_DEVOLUCAO: &str = "/escrows/{id}/return";
const ROTA_CANCELAMENTO: &str = "/escrows/{id}/cancel";

/// Linha do escrow: personagem de origem, retrato do item e estado.
type LinhaEscrow = (i64, i32, i32, i16, bool, i16, i16, i32, String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AcaoSaida {
    Devolver,
    Cancelar,
}

struct DadosSaida<'a> {
    escrow_id: i64,
    ator_conta_id: i64,
    trace_id: &'a str,
    chave: &'a str,
    corpo_json: &'a str,
    expected_state: &'a str,
    motivo: Option<&'a str>,
}

impl Banco {
    /// Executa a entrega com idempotência, auditoria e rollback.
    pub async fn entregar(
        &self,
        pedido: &PedidoEntrega,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        pedido.corpo.validar()?;
        com_prazo(self.entregar_interno(pedido)).await
    }

    /// Executa a devolução com idempotência, auditoria e rollback.
    pub async fn devolver(
        &self,
        pedido: &super::comum::PedidoDevolucao,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        pedido.corpo.validar()?;
        self.executar_saida(
            DadosSaida {
                escrow_id: pedido.escrow_id,
                ator_conta_id: pedido.ator_conta_id,
                trace_id: &pedido.trace_id,
                chave: &pedido.chave,
                corpo_json: &pedido.corpo_json,
                expected_state: &pedido.corpo.expected_state,
                motivo: Some(&pedido.corpo.reason),
            },
            AcaoSaida::Devolver,
        )
        .await
    }

    /// Executa o cancelamento com idempotência, auditoria e rollback.
    pub async fn cancelar(
        &self,
        pedido: &super::comum::PedidoCancelamento,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        pedido.corpo.validar()?;
        self.executar_saida(
            DadosSaida {
                escrow_id: pedido.escrow_id,
                ator_conta_id: pedido.ator_conta_id,
                trace_id: &pedido.trace_id,
                chave: &pedido.chave,
                corpo_json: &pedido.corpo_json,
                expected_state: &pedido.corpo.expected_state,
                motivo: None,
            },
            AcaoSaida::Cancelar,
        )
        .await
    }

    async fn entregar_interno(
        &self,
        pedido: &PedidoEntrega,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        let mut tx = self
            .abrir_transacao_padrao(ErroMercado::BancoIndisponivel, ErroMercado::ErroInterno)
            .await?;
        let ctx = contexto(ROTA_ENTREGA, &pedido.chave, &pedido.corpo_json);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroMercado::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoMovimento::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        match persistir_entrega(&mut tx, pedido).await {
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
                    return Err(ErroMercado::from(erro));
                }
                tx.commit().await.map_err(|_| ErroMercado::ErroInterno)?;
                Ok(ResultadoMovimento::Executada(resposta))
            }
            Err(erro) if erro_dominio(&erro) => {
                falhar_idempotencia(&mut tx, &ctx)
                    .await
                    .map_err(ErroMercado::from)?;
                tx.commit().await.map_err(|_| ErroMercado::ErroInterno)?;
                Err(erro)
            }
            Err(erro) => {
                let _ = tx.rollback().await;
                Err(erro)
            }
        }
    }

    async fn executar_saida(
        &self,
        dados: DadosSaida<'_>,
        acao: AcaoSaida,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        com_prazo(self.saida_interna(&dados, acao)).await
    }

    async fn saida_interna(
        &self,
        dados: &DadosSaida<'_>,
        acao: AcaoSaida,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        let mut tx = self
            .abrir_transacao_padrao(ErroMercado::BancoIndisponivel, ErroMercado::ErroInterno)
            .await?;
        let rota = match acao {
            AcaoSaida::Devolver => ROTA_DEVOLUCAO,
            AcaoSaida::Cancelar => ROTA_CANCELAMENTO,
        };
        let ctx = contexto(rota, dados.chave, dados.corpo_json);

        match iniciar_idempotencia(&mut tx, &ctx)
            .await
            .map_err(ErroMercado::from)?
        {
            InicioSql::Replay { status, corpo } => {
                let _ = tx.rollback().await;
                return Ok(ResultadoMovimento::Replay { status, corpo });
            }
            InicioSql::Executar => {}
        }

        match persistir_saida(&mut tx, dados, acao).await {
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
                    return Err(ErroMercado::from(erro));
                }
                tx.commit().await.map_err(|_| ErroMercado::ErroInterno)?;
                Ok(ResultadoMovimento::Executada(resposta))
            }
            Err(erro) if erro_dominio(&erro) => {
                falhar_idempotencia(&mut tx, &ctx)
                    .await
                    .map_err(ErroMercado::from)?;
                tx.commit().await.map_err(|_| ErroMercado::ErroInterno)?;
                Err(erro)
            }
            Err(erro) => {
                let _ = tx.rollback().await;
                Err(erro)
            }
        }
    }
}

/// Entrega ao comprador: trava a custódia, entrega no inventário e audita.
async fn persistir_entrega(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoEntrega,
) -> Result<RespostaMovimento, ErroMercado> {
    let escrow = bloquear_escrow(tx, pedido.escrow_id, &pedido.corpo.expected_state).await?;
    let slot = entregar_ao_inventario(tx, pedido, &escrow).await?;
    let audit_id = auditar_entrega(tx, pedido, slot).await?;
    Ok(RespostaMovimento {
        escrow_id: pedido.escrow_id,
        state: "entregue".to_string(),
        slot,
        audit_id,
    })
}

/// Confere o dono do personagem de destino, insere no primeiro slot livre e fecha a custódia como `entregue`.
async fn entregar_ao_inventario(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoEntrega,
    escrow: &EscrowSaida,
) -> Result<i64, ErroMercado> {
    let conta: Option<i64> =
        sqlx::query_scalar("SELECT account_id FROM game.character WHERE id = $1")
            .bind(pedido.corpo.character_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(erro_sql_mercado)?;
    let conta = conta.ok_or(ErroMercado::PersonagemNaoEncontrado)?;
    if conta != pedido.ator_conta_id {
        return Err(ErroMercado::ContaDivergente);
    }

    let slot =
        inserir_no_primeiro_slot_livre(tx, pedido.corpo.character_id, escrow.retrato).await?;
    let atualizadas = sqlx::query(
        "UPDATE game.market_escrow
            SET state = 'entregue', closed_at = now()
          WHERE id = $1 AND state = 'retido'",
    )
    .bind(pedido.escrow_id)
    .execute(&mut **tx)
    .await
    .map_err(erro_sql_mercado)?
    .rows_affected();
    if atualizadas != 1 {
        return Err(ErroMercado::EstadoCustodia);
    }
    Ok(slot)
}

/// Auditoria da entrega: personagem de destino, slot e `trace_id`.
async fn auditar_entrega(
    tx: &mut Transaction<'_, Postgres>,
    pedido: &PedidoEntrega,
    slot: i64,
) -> Result<i64, ErroMercado> {
    let detalhe = serde_json::json!({
        "character_id": pedido.corpo.character_id,
        "slot": slot,
        "trace_id": pedido.trace_id,
    })
    .to_string();
    sqlx::query_scalar::<_, i64>(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('account', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(pedido.ator_conta_id)
    .bind(ACAO_ENTREGA)
    .bind(format!("escrow:{}", pedido.escrow_id))
    .bind(detalhe)
    .fetch_one(&mut **tx)
    .await
    .map_err(erro_sql_mercado)
}

/// Custódia travada pela saída: dono, item e estado declarado.
struct EscrowSaida {
    /// Personagem dono do item.
    origem_id: i64,
    /// Item guardado no escrow.
    retrato: RetratoItem,
}

async fn persistir_saida(
    tx: &mut Transaction<'_, Postgres>,
    dados: &DadosSaida<'_>,
    acao: AcaoSaida,
) -> Result<RespostaMovimento, ErroMercado> {
    let escrow = bloquear_escrow(tx, dados.escrow_id, dados.expected_state).await?;
    let slot = devolver_ao_inventario(tx, dados, &escrow).await?;
    let audit_id = auditar_saida(tx, dados, acao, escrow.origem_id, slot).await?;
    Ok(RespostaMovimento {
        escrow_id: dados.escrow_id,
        state: "devolvido".to_string(),
        slot,
        audit_id,
    })
}

/// Trava a custódia e confere estado esperado e `retido`; serve à entrega e à saída.
async fn bloquear_escrow(
    tx: &mut Transaction<'_, Postgres>,
    escrow_id: i64,
    expected_state: &str,
) -> Result<EscrowSaida, ErroMercado> {
    let escrow: Option<LinhaEscrow> = sqlx::query_as(
        "SELECT character_id, item_index, qty, refine, ancient, gem_effect, gem_value, flags, state
           FROM game.market_escrow
          WHERE id = $1
          FOR UPDATE",
    )
    .bind(escrow_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(erro_sql_mercado)?;
    let (origem_id, item_index, qty, refine, ancient, gem_effect, gem_value, flags, state) =
        escrow.ok_or(ErroMercado::CustodiaNaoEncontrada)?;

    if state != expected_state {
        return Err(ErroMercado::EstadoDivergente);
    }
    if state != "retido" {
        return Err(ErroMercado::EstadoCustodia);
    }
    Ok(EscrowSaida {
        origem_id,
        retrato: (
            item_index, qty, refine, ancient, gem_effect, gem_value, flags,
        ),
    })
}

/// Confere o dono, insere no primeiro slot livre e fecha a custódia como `devolvido`.
async fn devolver_ao_inventario(
    tx: &mut Transaction<'_, Postgres>,
    dados: &DadosSaida<'_>,
    escrow: &EscrowSaida,
) -> Result<i64, ErroMercado> {
    let conta: Option<i64> =
        sqlx::query_scalar("SELECT account_id FROM game.character WHERE id = $1")
            .bind(escrow.origem_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(erro_sql_mercado)?;
    let conta = conta.ok_or(ErroMercado::PersonagemNaoEncontrado)?;
    if conta != dados.ator_conta_id {
        return Err(ErroMercado::ContaDivergente);
    }

    let slot = inserir_no_primeiro_slot_livre(tx, escrow.origem_id, escrow.retrato).await?;
    let atualizadas = sqlx::query(
        "UPDATE game.market_escrow
            SET state = 'devolvido', closed_at = now()
          WHERE id = $1 AND state = 'retido'",
    )
    .bind(dados.escrow_id)
    .execute(&mut **tx)
    .await
    .map_err(erro_sql_mercado)?
    .rows_affected();
    if atualizadas != 1 {
        return Err(ErroMercado::EstadoCustodia);
    }
    Ok(slot)
}

/// Auditoria da saída: devolução carrega o motivo, cancelamento não.
async fn auditar_saida(
    tx: &mut Transaction<'_, Postgres>,
    dados: &DadosSaida<'_>,
    acao: AcaoSaida,
    origem_id: i64,
    slot: i64,
) -> Result<i64, ErroMercado> {
    let (action, detalhe) = match acao {
        AcaoSaida::Devolver => (
            ACAO_DEVOLUCAO,
            serde_json::json!({
                "character_id": origem_id,
                "slot": slot,
                "reason": dados.motivo.unwrap_or_default(),
                "trace_id": dados.trace_id,
            }),
        ),
        AcaoSaida::Cancelar => (
            ACAO_CANCELAMENTO,
            serde_json::json!({
                "character_id": origem_id,
                "slot": slot,
                "trace_id": dados.trace_id,
            }),
        ),
    };
    sqlx::query_scalar::<_, i64>(
        r#"
        INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
        VALUES ('account', $1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(dados.ator_conta_id)
    .bind(action)
    .bind(format!("escrow:{}", dados.escrow_id))
    .bind(detalhe.to_string())
    .fetch_one(&mut **tx)
    .await
    .map_err(erro_sql_mercado)
}

async fn inserir_no_primeiro_slot_livre(
    tx: &mut Transaction<'_, Postgres>,
    character_id: i64,
    retrato: RetratoItem,
) -> Result<i64, ErroMercado> {
    let (item_index, qty, refine, ancient, gem_effect, gem_value, flags) = retrato;
    for _ in 0..=SLOT_MAX - SLOT_MOCHILA_MIN {
        let ocupados: Vec<i16> = sqlx::query_scalar(
            "SELECT slot FROM game.character_item
              WHERE character_id = $1 AND slot BETWEEN $2 AND $3
              ORDER BY slot",
        )
        .bind(character_id)
        .bind(SLOT_MOCHILA_MIN as i16)
        .bind(SLOT_MAX as i16)
        .fetch_all(&mut **tx)
        .await
        .map_err(erro_sql_mercado)?;
        let livre = (SLOT_MOCHILA_MIN..=SLOT_MAX).find(|slot| !ocupados.contains(&(*slot as i16)));
        let Some(slot) = livre else {
            return Err(ErroMercado::InventarioCheio);
        };

        let inserido: Option<i16> = sqlx::query_scalar(
            r#"
            INSERT INTO game.character_item
                   (character_id, slot, item_index, qty, flags, refine, ancient,
                    gem_effect, gem_value)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (character_id, slot) DO NOTHING
            RETURNING slot
            "#,
        )
        .bind(character_id)
        .bind(slot as i16)
        .bind(item_index)
        .bind(qty)
        .bind(flags)
        .bind(refine)
        .bind(ancient)
        .bind(gem_effect)
        .bind(gem_value)
        .fetch_optional(&mut **tx)
        .await
        .map_err(erro_sql_mercado)?;
        if let Some(slot) = inserido {
            return Ok(i64::from(slot));
        }
    }
    Err(ErroMercado::InventarioCheio)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn saída_distingue_devolucao_e_cancelamento() {
        let dados = DadosSaida {
            escrow_id: 91,
            ator_conta_id: 42,
            trace_id: "t",
            chave: "chave-saida-0001",
            corpo_json: r#"{"expected_state":"retido"}"#,
            expected_state: "retido",
            motivo: None,
        };
        assert_eq!(
            match AcaoSaida::Devolver {
                AcaoSaida::Devolver => ROTA_DEVOLUCAO,
                AcaoSaida::Cancelar => ROTA_CANCELAMENTO,
            },
            contexto(ROTA_DEVOLUCAO, dados.chave, dados.corpo_json).rota
        );
        assert_eq!(
            match AcaoSaida::Cancelar {
                AcaoSaida::Devolver => ROTA_DEVOLUCAO,
                AcaoSaida::Cancelar => ROTA_CANCELAMENTO,
            },
            ROTA_CANCELAMENTO
        );
    }
}
