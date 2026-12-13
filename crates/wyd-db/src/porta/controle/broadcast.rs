use super::helpers;
use super::*;
use crate::adaptador::postgres::idempotencia as idem;
use serde_json::json;
use sqlx::PgPool;

#[allow(clippy::too_many_arguments)]
/// Publica a mensagem no `wyd-server`, grava a auditoria e fecha a chave.
pub async fn publicar_broadcast(
    pool: &PgPool,
    controle: &dyn ControleRemoto,
    staff_person_id: i64,
    trace_id: &str,
    chave: &str,
    corpo_json: &str,
    escopo: EscopoBroadcastDb,
    mensagem: &str,
) -> Result<ResultadoControleDb<BroadcastDb>, ErroControleDb> {
    let mut tx = crate::porta::controle::helpers::abrir(pool).await?;
    let body_sha = helpers::hash_canonico(corpo_json);
    match idem::iniciar_idempotencia(
        &mut tx,
        super::CHAMADOR,
        METODO,
        super::ROTA_BROADCAST,
        chave,
        &body_sha,
    )
    .await
    {
        Ok(idem::InicioSql::Replay { status, corpo }) => {
            let _ = tx.rollback().await;
            return Ok(ResultadoControleDb::Replay {
                status: status as u16,
                corpo,
            });
        }
        Ok(idem::InicioSql::Executar) => {}
        Err(erro) => {
            let _ = tx.rollback().await;
            return Err(helpers::reserva(erro));
        }
    }

    let delivered_to = match controle.broadcast(escopo, mensagem).await {
        Ok(entregues) => entregues,
        Err(erro) => {
            let _ = tx.rollback().await;
            return Err(match erro {
                ErroControleRemoto::Indisponivel => ErroControleDb::ServidorIndisponivel,
                ErroControleRemoto::Timeout => ErroControleDb::ServidorTimeout,
            });
        }
    };

    let detalhe = json!({
        "scope": escopo.para_json(),
        "delivered_to": delivered_to,
        "message_length": mensagem.chars().count(),
        "trace_id": trace_id,
    })
    .to_string();
    let audit_id = sqlx::query_scalar::<_, i64>(
        r#"
            INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail)
            VALUES ('person', $1, $2, $3, $4)
            RETURNING id
            "#,
    )
    .bind(staff_person_id)
    .bind(super::ACAO_BROADCAST)
    .bind(escopo.alvo())
    .bind(detalhe)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| helpers::map_sql(&e))?;

    let resposta = BroadcastDb {
        delivered_to,
        audit_id,
    };
    let corpo = json!({
        "delivered_to": resposta.delivered_to,
        "audit_id": resposta.audit_id,
    })
    .to_string();
    if let Err(erro) = idem::concluir_idempotencia(
        &mut tx,
        super::CHAMADOR,
        METODO,
        super::ROTA_BROADCAST,
        chave,
        200,
        &corpo,
        Some(audit_id),
    )
    .await
    {
        let _ = tx.rollback().await;
        return Err(helpers::reserva(erro));
    }
    tx.commit().await.map_err(|_| ErroControleDb::ErroInterno)?;
    Ok(ResultadoControleDb::Executada(resposta))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn escopo_usa_alvo_e_corpo_do_wyd_server() {
        assert_eq!(super::CHAMADOR, "portal");
        assert_eq!(METODO, "POST");
        assert_eq!(ROTA_KICK, "/sessions/{id}/kick");
        assert_eq!(super::ROTA_BROADCAST, "/broadcasts");
        assert_eq!(EscopoBroadcastDb::Todos.alvo(), "all");
        assert_eq!(
            EscopoBroadcastDb::Canal {
                group_id: 1,
                channel: 2
            }
            .alvo(),
            "channel:1:2"
        );
        assert_eq!(EscopoBroadcastDb::Todos.para_json(), json!({ "all": true }));
        assert_eq!(
            EscopoBroadcastDb::Canal {
                group_id: 1,
                channel: 2
            }
            .para_json(),
            json!({ "group_id": 1, "channel": 2 })
        );
    }
}
