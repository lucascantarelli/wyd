//! Persistência da configuração de canal (ADM-06, C4 §4.3, `acoes.md` §3).
//!
//! A operação roda em uma transação `READ COMMITTED` de 2 s: reserva a chave de
//! idempotência, trava a linha de `game.server_channel`, atualiza capacidade,
//! manutenção, papel e `enabled`, grava `ops.audit_log` com `before`/`after` e
//! fecha a chave no mesmo `COMMIT`. Não existe `INSERT`: canal é dado de
//! instalação, e a rota só altera a linha que já existe.
//!
//! A partir da W4 o SQL mora em `wyd_db::porta::canal`; este módulo só valida a
//! forma, monta o pedido e traduz o resultado.

use super::{Banco, ResultadoAcao, PRAZO_TRANSACAO};
use crate::dominio::canal::configuracao::{coordenadas_validas, CorpoCanal, ErroCanal};
use crate::dominio::canal::resposta::RespostaCanal;
use tokio::time::timeout;

/// Pedido de configuração de canal já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoCanal {
    /// Grupo da instalação, do caminho.
    pub group_id: i16,
    /// Canal jogável, do caminho.
    pub channel: i16,
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoCanal,
}

/// Resultado da configuração de canal.
pub type ResultadoCanal = ResultadoAcao<RespostaCanal>;

impl Banco {
    /// Executa a configuração com idempotência, auditoria e rollback.
    ///
    /// Canal `0`, grupo/canal fora da faixa, capacidade negativa e papel
    /// inválido são recusados antes de abrir a transação. Linha ausente é
    /// `404`; erro de infraestrutura desfaz a transação inteira.
    pub async fn alterar_canal(&self, pedido: &PedidoCanal) -> Result<ResultadoCanal, ErroCanal> {
        if !coordenadas_validas(pedido.group_id as i64, pedido.channel as i64) {
            return Err(ErroCanal::RegraViolacao);
        }
        pedido.corpo.validar()?;
        match timeout(
            PRAZO_TRANSACAO,
            wyd_db::porta::canal::alterar_canal(
                self.pool().inner(),
                pedido.group_id,
                pedido.channel,
                pedido.staff_person_id,
                &pedido.trace_id,
                &pedido.chave,
                &pedido.corpo_json,
                pedido.corpo.max_players as i32,
                pedido.corpo.maintenance,
                &pedido.corpo.role,
                pedido.corpo.enabled,
                pedido.corpo.note.clone(),
            ),
        )
        .await
        {
            Ok(Ok(wyd_db::porta::canal::ResultadoCanalDb::Executada(c))) => {
                Ok(ResultadoAcao::Executada(RespostaCanal {
                    group_id: c.group_id,
                    channel: c.channel,
                    host: c.host,
                    status_url: c.status_url,
                    enabled: c.enabled,
                    max_players: c.max_players,
                    maintenance: c.maintenance,
                    role: c.role,
                    note: c.note,
                    updated_at: c.updated_at,
                    audit_id: c.audit_id,
                }))
            }
            Ok(Ok(wyd_db::porta::canal::ResultadoCanalDb::Replay { status, corpo })) => {
                Ok(ResultadoAcao::Replay { status, corpo })
            }
            Ok(Err(e)) => Err(map_erro_canal(e)),
            Err(_) => Err(ErroCanal::ErroInterno),
        }
    }
}

fn map_erro_canal(e: wyd_db::porta::canal::ErroCanalDb) -> ErroCanal {
    match e {
        wyd_db::porta::canal::ErroCanalDb::BancoIndisponivel => ErroCanal::BancoIndisponivel,
        wyd_db::porta::canal::ErroCanalDb::CanalNaoEncontrado => ErroCanal::CanalNaoEncontrado,
        wyd_db::porta::canal::ErroCanalDb::RegraViolacao => ErroCanal::RegraViolacao,
        wyd_db::porta::canal::ErroCanalDb::IdempotenciaReusada => ErroCanal::IdempotenciaReusada,
        wyd_db::porta::canal::ErroCanalDb::IdempotenciaEmExecucao => {
            ErroCanal::IdempotenciaEmExecucao
        }
        wyd_db::porta::canal::ErroCanalDb::ErroInterno => ErroCanal::ErroInterno,
    }
}
