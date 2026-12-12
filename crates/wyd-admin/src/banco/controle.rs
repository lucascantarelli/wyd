//! Kick e broadcast (`ADM-08`, C4 §4.4/§4.5).
//!
//! A chave de idempotência é reservada antes da chamada ao `wyd-server`; a
//! transação permanece aberta durante o ack e só publica escrita local depois
//! dele. A partir da W4 o SQL mora em `wyd_db::porta::controle`; o ack do canal
//! entra pela porta [`ControleRemoto`], que este módulo cumpre sobre
//! [`ControleRemoto`].

use super::{Banco, PRAZO_TRANSACAO};
use crate::adaptadores::saida::wyd_server::configuracao::PRAZO_CONTROLE;
use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::dominio::controle::expulsao::CorpoKick;
use crate::dominio::controle::expulsao::RespostaKick;
use crate::dominio::controle::transmissao::CorpoBroadcast;
use crate::dominio::controle::transmissao::EscopoBroadcast;
use crate::dominio::controle::transmissao::RespostaBroadcast;
use crate::dominio::controle::{ErroControle, ErroTransporteControle};
use std::future::Future;
use std::pin::Pin;
use tokio::time::timeout;
use wyd_db::porta::controle::{
    ControleRemoto as ControleRemotoDb, ErroControleDb, ErroControleRemoto, EscopoBroadcastDb,
};

/// Pedido de kick já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoKick {
    /// Sessão alvo do caminho.
    pub session_id: i64,
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado (a nota não vai para o banco).
    pub corpo: CorpoKick,
}

/// Pedido de broadcast já validado na forma.
#[derive(Debug, Clone)]
pub struct PedidoBroadcast {
    /// Staff autenticado pelo BFF (`X-Staff-Person-Id`).
    pub staff_person_id: i64,
    /// `trace_id` da requisição.
    pub trace_id: String,
    /// `Idempotency-Key` já validada.
    pub chave: String,
    /// Corpo bruto, base do hash canônico.
    pub corpo_json: String,
    /// Corpo interpretado.
    pub corpo: CorpoBroadcast,
}

/// Resultado do kick.
pub type ResultadoKick = super::ResultadoAcao<RespostaKick>;
/// Resultado do broadcast.
pub type ResultadoBroadcast = super::ResultadoAcao<RespostaBroadcast>;

/// Adapta o cliente de controle do admin à porta do `wyd-db`.
struct AdaptadorControle<'a>(&'a dyn ControleRemoto);

impl ControleRemotoDb for AdaptadorControle<'_> {
    fn kick<'a>(
        &'a self,
        group_id: i16,
        channel: i16,
        session_id: i64,
    ) -> Pin<Box<dyn Future<Output = Result<(), ErroControleRemoto>> + Send + 'a>> {
        Box::pin(async move {
            self.0
                .kick(group_id, channel, session_id)
                .await
                .map(|_| ())
                .map_err(de_transporte)
        })
    }

    fn broadcast<'a>(
        &'a self,
        escopo: EscopoBroadcastDb,
        mensagem: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<u32, ErroControleRemoto>> + Send + 'a>> {
        Box::pin(async move {
            let escopo = match escopo {
                EscopoBroadcastDb::Canal { group_id, channel } => {
                    EscopoBroadcast::Canal { group_id, channel }
                }
                EscopoBroadcastDb::Todos => EscopoBroadcast::Todos,
            };
            self.0
                .broadcast(escopo, mensagem)
                .await
                .map_err(de_transporte)
        })
    }
}

fn de_transporte(erro: ErroTransporteControle) -> ErroControleRemoto {
    match erro {
        ErroTransporteControle::Timeout => ErroControleRemoto::Timeout,
        ErroTransporteControle::Indisponivel | ErroTransporteControle::RespostaInvalida => {
            ErroControleRemoto::Indisponivel
        }
    }
}

fn map_erro_controle(e: ErroControleDb) -> ErroControle {
    match e {
        ErroControleDb::SessaoNaoEncontrada => ErroControle::SessaoNaoEncontrada,
        ErroControleDb::SessaoNaoViva => ErroControle::SessaoNaoViva,
        ErroControleDb::BancoIndisponivel => ErroControle::BancoIndisponivel,
        ErroControleDb::ServidorIndisponivel => ErroControle::ServidorIndisponivel,
        ErroControleDb::ServidorTimeout => ErroControle::ServidorTimeout,
        ErroControleDb::IdempotenciaReusada => ErroControle::IdempotenciaReusada,
        ErroControleDb::IdempotenciaEmExecucao => ErroControle::IdempotenciaEmExecucao,
        ErroControleDb::ErroInterno => ErroControle::ErroInterno,
    }
}

impl Banco {
    /// Executa o kick com idempotência, chamada de controle e auditoria.
    ///
    /// Sessão ausente é `404`; já liberada é `409`; processo do canal
    /// indisponível é `503`; timeout é `504`. Os três últimos não gravam
    /// `released_at` nem auditoria.
    pub async fn expulsar_sessao(
        &self,
        controle: &dyn ControleRemoto,
        pedido: &PedidoKick,
    ) -> Result<ResultadoKick, ErroControle> {
        pedido.corpo.validar()?;
        let porta = AdaptadorControle(controle);
        let prazo = PRAZO_TRANSACAO + PRAZO_CONTROLE;
        match timeout(
            prazo,
            wyd_db::porta::controle::expulsar_sessao(
                self.pool().inner(),
                &porta,
                pedido.session_id,
                pedido.staff_person_id,
                &pedido.trace_id,
                &pedido.chave,
                &pedido.corpo_json,
            ),
        )
        .await
        {
            Ok(Ok(wyd_db::porta::controle::ResultadoControleDb::Executada(c))) => {
                Ok(super::ResultadoAcao::Executada(RespostaKick {
                    session_id: c.session_id,
                    released_at: c.released_at,
                    audit_id: c.audit_id,
                }))
            }
            Ok(Ok(wyd_db::porta::controle::ResultadoControleDb::Replay { status, corpo })) => {
                Ok(super::ResultadoAcao::Replay { status, corpo })
            }
            Ok(Err(e)) => Err(map_erro_controle(e)),
            Err(_) => Err(ErroControle::ErroInterno),
        }
    }

    /// Executa o broadcast com idempotência, chamada de controle e auditoria.
    ///
    /// Não existe `INSERT` em tabela de jogo. O `delivered_to` do ack entra na
    /// resposta e na auditoria; a mensagem em si não é persistida.
    pub async fn publicar_broadcast(
        &self,
        controle: &dyn ControleRemoto,
        pedido: &PedidoBroadcast,
    ) -> Result<ResultadoBroadcast, ErroControle> {
        pedido.corpo.validar()?;
        let porta = AdaptadorControle(controle);
        let escopo = match pedido.corpo.scope {
            EscopoBroadcast::Canal { group_id, channel } => {
                EscopoBroadcastDb::Canal { group_id, channel }
            }
            EscopoBroadcast::Todos => EscopoBroadcastDb::Todos,
        };
        let prazo = PRAZO_TRANSACAO + PRAZO_CONTROLE;
        match timeout(
            prazo,
            wyd_db::porta::controle::publicar_broadcast(
                self.pool().inner(),
                &porta,
                pedido.staff_person_id,
                &pedido.trace_id,
                &pedido.chave,
                &pedido.corpo_json,
                escopo,
                &pedido.corpo.message,
            ),
        )
        .await
        {
            Ok(Ok(wyd_db::porta::controle::ResultadoControleDb::Executada(c))) => {
                Ok(super::ResultadoAcao::Executada(RespostaBroadcast {
                    delivered_to: c.delivered_to,
                    audit_id: c.audit_id,
                }))
            }
            Ok(Ok(wyd_db::porta::controle::ResultadoControleDb::Replay { status, corpo })) => {
                Ok(super::ResultadoAcao::Replay { status, corpo })
            }
            Ok(Err(e)) => Err(map_erro_controle(e)),
            Err(_) => Err(ErroControle::ErroInterno),
        }
    }
}
