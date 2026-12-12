//! Kick e broadcast — `POST /sessions/{id}/kick` e `POST /broadcasts`
//! (RF-ADM-004/005, C4 §4.4/§4.5).
//!
//! A forma pura das duas ações vive aqui: leitura e validação do corpo, o
//! escopo do broadcast e o estado devolvido no `200`. A chamada ao
//! `wyd-server` fica em `crate::server`; a escrita de `game.session` e de
//! `ops.audit_log` fica em [`crate::bootstrap::banco`].
//!
//! O kick nunca grava antes do ack do processo do canal. O broadcast não toca
//! tabela de jogo: o resultado é a contagem de destinos entregues e a linha de
//! auditoria.
use crate::dominio::erro::ErroDominio;

pub mod expulsao;
pub mod transmissao;

/// Falha do transporte até o `wyd-server`, antes de qualquer escrita local.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroTransporteControle {
    /// O processo do canal não respondeu, recusou a conexão ou não devolveu
    /// um ack válido (`503 ADM_SERVER_UNAVAILABLE`).
    Indisponivel,
    /// O processo do canal não respondeu dentro de 1,5 s
    /// (`504 ADM_UPSTREAM_TIMEOUT`).
    Timeout,
    /// A resposta `200` não trouxe `delivered_to` utilizável.
    RespostaInvalida,
}

/// Erro de kick/broadcast, mapeado para o envelope do contrato C4 (§3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroControle {
    /// A sessão do caminho não existe (`404`).
    SessaoNaoEncontrada,
    /// A sessão já foi liberada (`409 ADM_SESSION_NOT_ALIVE`).
    SessaoNaoViva,
    /// Mensagem, nota ou escopo fora da regra (`422`).
    RegraViolacao,
    /// JSON inválido, campo ausente ou de tipo errado (`400`).
    CorpoInvalido,
    /// `X-Staff-Person-Id` ausente ou inválido (`400`).
    StaffInvalido,
    /// Falha de banco ou de privilégio (`503`).
    BancoIndisponivel,
    /// O processo do canal está indisponível; nada foi gravado (`503`).
    ServidorIndisponivel,
    /// O processo do canal não respondeu no prazo; estado incerto (`504`).
    ServidorTimeout,
    /// Mesma chave com corpo diferente (`409`).
    IdempotenciaReusada,
    /// Mesma chave ainda em execução (`409`).
    IdempotenciaEmExecucao,
    /// Falha inesperada, inclusive deadline da transação (`500`).
    ErroInterno,
}

impl ErroControle {
    /// Status HTTP do erro.
    pub fn status(self) -> u16 {
        match self {
            ErroControle::SessaoNaoEncontrada => 404,
            ErroControle::SessaoNaoViva
            | ErroControle::IdempotenciaReusada
            | ErroControle::IdempotenciaEmExecucao => 409,
            ErroControle::RegraViolacao => 422,
            ErroControle::CorpoInvalido | ErroControle::StaffInvalido => 400,
            ErroControle::BancoIndisponivel | ErroControle::ServidorIndisponivel => 503,
            ErroControle::ServidorTimeout => 504,
            ErroControle::ErroInterno => 500,
        }
    }

    /// Código estável do envelope de erro.
    pub fn codigo(self) -> &'static str {
        match self {
            ErroControle::SessaoNaoEncontrada => "ADM_NOT_FOUND",
            ErroControle::SessaoNaoViva => "ADM_SESSION_NOT_ALIVE",
            ErroControle::RegraViolacao => "ADM_RULE_VIOLATION",
            ErroControle::CorpoInvalido => "ADM_INVALID_BODY",
            ErroControle::StaffInvalido => "ADM_INVALID_HEADER",
            ErroControle::BancoIndisponivel => "ADM_DB_UNAVAILABLE",
            ErroControle::ServidorIndisponivel => "ADM_SERVER_UNAVAILABLE",
            ErroControle::ServidorTimeout => "ADM_UPSTREAM_TIMEOUT",
            ErroControle::IdempotenciaReusada => "ADM_IDEMPOTENCY_KEY_REUSED",
            ErroControle::IdempotenciaEmExecucao => "ADM_IDEMPOTENCY_IN_PROGRESS",
            ErroControle::ErroInterno => "ADM_INTERNAL",
        }
    }
}

impl From<ErroTransporteControle> for ErroControle {
    fn from(erro: ErroTransporteControle) -> Self {
        match erro {
            ErroTransporteControle::Timeout => ErroControle::ServidorTimeout,
            ErroTransporteControle::Indisponivel | ErroTransporteControle::RespostaInvalida => {
                ErroControle::ServidorIndisponivel
            }
        }
    }
}

impl ErroDominio for ErroControle {
    fn status(&self) -> u16 {
        ErroControle::status(*self)
    }

    fn codigo(&self) -> &'static str {
        ErroControle::codigo(*self)
    }
}

#[cfg(test)]
mod testes {
    use super::expulsao::*;
    use super::transmissao::*;
    use super::*;
    use serde_json::Value;

    #[test]
    fn kick_aceita_corpo_vazio_e_nota() {
        assert_eq!(CorpoKick::de_json("{}").unwrap(), CorpoKick { note: None });
        let corpo = CorpoKick::de_json(r#"{"note":"manutenção"}"#).unwrap();
        assert_eq!(corpo.note.as_deref(), Some("manutenção"));
        assert_eq!(corpo.validar(), Ok(()));
    }

    #[test]
    fn kick_recusa_nota_longa_ou_tipo_errado() {
        let longo = CorpoKick {
            note: Some("a".repeat(NOTA_MAX + 1)),
        };
        assert_eq!(longo.validar(), Err(ErroControle::RegraViolacao));
        assert_eq!(
            CorpoKick::de_json(r#"{"note":42}"#),
            Err(ErroControle::CorpoInvalido)
        );
        assert_eq!(
            CorpoKick::de_json("não é json"),
            Err(ErroControle::CorpoInvalido)
        );
    }

    #[test]
    fn broadcast_aceita_canal_e_todos() {
        let canal =
            CorpoBroadcast::de_json(r#"{"message":"reinício","scope":{"group_id":1,"channel":2}}"#)
                .unwrap();
        assert_eq!(
            canal.scope,
            EscopoBroadcast::Canal {
                group_id: 1,
                channel: 2
            }
        );
        assert_eq!(canal.scope.alvo(), "channel:1:2");
        assert_eq!(canal.validar(), Ok(()));

        let todos =
            CorpoBroadcast::de_json(r#"{"message":"reinício","scope":{"all":true}}"#).unwrap();
        assert_eq!(todos.scope, EscopoBroadcast::Todos);
        assert_eq!(todos.scope.alvo(), "all");
        assert_eq!(todos.validar(), Ok(()));
    }

    #[test]
    fn broadcast_recusa_escopo_ambiguo_ou_fora_da_faixa() {
        for corpo in [
            r#"{"message":"x","scope":{}}"#,
            r#"{"message":"x","scope":{"all":false}}"#,
            r#"{"message":"x","scope":{"all":true,"group_id":1,"channel":2}}"#,
            r#"{"message":"x","scope":{"group_id":1}}"#,
            r#"{"message":"x","scope":{"group_id":10,"channel":1}}"#,
            r#"{"message":"x","scope":{"group_id":1,"channel":0}}"#,
        ] {
            match CorpoBroadcast::de_json(corpo) {
                Ok(corpo) => assert_eq!(corpo.validar(), Err(ErroControle::RegraViolacao)),
                Err(erro) => assert_eq!(erro, ErroControle::RegraViolacao),
            }
        }
    }

    #[test]
    fn broadcast_recusa_mensagem_vazia_ou_longa() {
        let vazia = CorpoBroadcast {
            message: "   ".into(),
            scope: EscopoBroadcast::Todos,
        };
        assert_eq!(vazia.validar(), Err(ErroControle::RegraViolacao));
        let longa = CorpoBroadcast {
            message: "a".repeat(MENSAGEM_MAX + 1),
            scope: EscopoBroadcast::Todos,
        };
        assert_eq!(longa.validar(), Err(ErroControle::RegraViolacao));
    }

    #[test]
    fn erros_mapeiam_status_e_codigo() {
        assert_eq!(
            (
                ErroControle::SessaoNaoViva.status(),
                ErroControle::SessaoNaoViva.codigo()
            ),
            (409, "ADM_SESSION_NOT_ALIVE")
        );
        assert_eq!(
            (
                ErroControle::ServidorIndisponivel.status(),
                ErroControle::ServidorIndisponivel.codigo()
            ),
            (503, "ADM_SERVER_UNAVAILABLE")
        );
        assert_eq!(
            (
                ErroControle::ServidorTimeout.status(),
                ErroControle::ServidorTimeout.codigo()
            ),
            (504, "ADM_UPSTREAM_TIMEOUT")
        );
    }

    #[test]
    fn respostas_tem_a_forma_do_contrato() {
        let kick = RespostaKick {
            session_id: 88,
            released_at: "2026-12-01T12:00:00Z".into(),
            audit_id: 9003,
        };
        let valor: Value = serde_json::from_str(&kick.para_json()).unwrap();
        assert_eq!(valor["session_id"], 88);
        assert_eq!(valor["released_at"], "2026-12-01T12:00:00Z");
        assert_eq!(valor["audit_id"], 9003);

        let broadcast = RespostaBroadcast {
            delivered_to: 1,
            audit_id: 9004,
        };
        let valor: Value = serde_json::from_str(&broadcast.para_json()).unwrap();
        assert_eq!(valor["delivered_to"], 1);
        assert_eq!(valor["audit_id"], 9004);
    }
}
