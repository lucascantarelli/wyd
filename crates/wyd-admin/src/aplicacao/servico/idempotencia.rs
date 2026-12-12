//! Serviço de idempotência em memória — implementação de referência para teste.
//!
//! A persistência real é `ops.idempotency_record` (`0033`). Este tipo não é
//! durável e existe para provar o comportamento do contrato sem banco.

use std::collections::HashMap;

use crate::dominio::idempotencia::chave::chave_valida;
use crate::dominio::idempotencia::{
    ContextoIdempotencia, ErroIdempotencia, Inicio, RespostaGravada,
};

/// Estado de um registro de idempotência.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Estado {
    EmProgresso,
    Concluida { status: u16, corpo: String },
    Falha,
}

#[derive(Debug, Clone)]
struct Registro {
    body_sha256: String,
    estado: Estado,
}

/// Chave de escopo do contrato: `(chamador, método, rota-modelo, chave)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Escopo {
    chamador: String,
    metodo: String,
    rota: String,
    chave: String,
}

impl From<&ContextoIdempotencia> for Escopo {
    fn from(ctx: &ContextoIdempotencia) -> Self {
        Self {
            chamador: ctx.chamador.clone(),
            metodo: ctx.metodo.clone(),
            rota: ctx.rota.clone(),
            chave: ctx.chave.clone(),
        }
    }
}

/// Registro de idempotência em memória — **referência para teste**.
#[derive(Debug, Default)]
pub struct RegistroIdempotencia {
    registros: HashMap<Escopo, Registro>,
}

impl RegistroIdempotencia {
    /// Cria um registro vazio.
    pub fn novo() -> Self {
        Self::default()
    }

    /// Reserva a chave e decide entre executar ou devolver o replay.
    pub fn begin(&mut self, ctx: &ContextoIdempotencia) -> Result<Inicio, ErroIdempotencia> {
        if ctx.chave.is_empty() {
            return Err(ErroIdempotencia::ChaveAusente);
        }
        if !chave_valida(&ctx.chave) {
            return Err(ErroIdempotencia::ChaveInvalida);
        }
        let escopo = Escopo::from(ctx);
        match self.registros.get(&escopo) {
            None => {
                self.registros.insert(
                    escopo.clone(),
                    Registro {
                        body_sha256: ctx.body_sha256.clone(),
                        estado: Estado::EmProgresso,
                    },
                );
                Ok(Inicio::Executar)
            }
            Some(registro) if registro.body_sha256 != ctx.body_sha256 => {
                Err(ErroIdempotencia::CorpoDivergente)
            }
            Some(registro) => match &registro.estado {
                Estado::EmProgresso => Err(ErroIdempotencia::EmExecucao),
                Estado::Concluida { status, corpo } => Ok(Inicio::Replay {
                    status: *status,
                    corpo: corpo.clone(),
                }),
                Estado::Falha => {
                    if let Some(r) = self.registros.get_mut(&escopo) {
                        r.estado = Estado::EmProgresso;
                    }
                    Ok(Inicio::Executar)
                }
            },
        }
    }

    /// Fecha a chave como concluída, guardando status e corpo originais.
    pub fn complete(
        &mut self,
        ctx: &ContextoIdempotencia,
        status: u16,
        corpo: impl Into<String>,
    ) -> Result<(), ErroIdempotencia> {
        let escopo = Escopo::from(ctx);
        let registro = self
            .registros
            .get_mut(&escopo)
            .ok_or(ErroIdempotencia::ChaveAusente)?;
        registro.estado = Estado::Concluida {
            status,
            corpo: corpo.into(),
        };
        Ok(())
    }

    /// Fecha a chave como falha; a mesma chave pode ser repetida depois.
    pub fn fail(&mut self, ctx: &ContextoIdempotencia) -> Result<(), ErroIdempotencia> {
        let escopo = Escopo::from(ctx);
        let registro = self
            .registros
            .get_mut(&escopo)
            .ok_or(ErroIdempotencia::ChaveAusente)?;
        registro.estado = Estado::Falha;
        Ok(())
    }

    /// Consulta o corpo gravado pela chave, sem exigir o restante do escopo.
    pub fn consultar_por_chave(&self, chave: &str) -> Option<RespostaGravada> {
        self.registros.iter().find_map(|(ctx, registro)| {
            if ctx.chave != chave {
                return None;
            }
            match &registro.estado {
                Estado::Concluida { status, corpo } => Some(RespostaGravada {
                    status: *status,
                    corpo: corpo.clone(),
                }),
                _ => None,
            }
        })
    }

    /// Consulta o corpo gravado de uma ação concluída.
    pub fn consultar(&self, ctx: &ContextoIdempotencia) -> Option<RespostaGravada> {
        match &self.registros.get(&Escopo::from(ctx))?.estado {
            Estado::Concluida { status, corpo } => Some(RespostaGravada {
                status: *status,
                corpo: corpo.clone(),
            }),
            _ => None,
        }
    }
}

/// Alias em inglês para `RegistroIdempotencia`.
pub type IdempotencyStore = RegistroIdempotencia;

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dominio::idempotencia::ContextoIdempotencia;

    fn ctx(chave: &str, corpo: &str) -> ContextoIdempotencia {
        ContextoIdempotencia::novo(
            "portal",
            "POST",
            "/accounts/{id}/wallet-adjustments",
            chave,
            corpo,
        )
    }

    #[test]
    fn replay_devolve_corpo_gravado() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-teste-0001", r#"{"a":1}"#);
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
        registro.complete(&c, 200, r#"{"ok":true}"#).unwrap();
        assert_eq!(
            registro.begin(&c),
            Ok(Inicio::Replay {
                status: 200,
                corpo: r#"{"ok":true}"#.to_string()
            })
        );
        assert_eq!(
            registro.consultar(&c),
            Some(RespostaGravada {
                status: 200,
                corpo: r#"{"ok":true}"#.to_string()
            })
        );
    }

    #[test]
    fn corpo_diferente_e_conflito() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-teste-0002", r#"{"a":1}"#);
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
        let outro = ctx("chave-de-teste-0002", r#"{"a":2}"#);
        assert_eq!(
            registro.begin(&outro),
            Err(ErroIdempotencia::CorpoDivergente)
        );
    }

    #[test]
    fn em_execucao_e_conflito() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-teste-0003", r#"{"a":1}"#);
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
        assert_eq!(registro.begin(&c), Err(ErroIdempotencia::EmExecucao));
    }

    #[test]
    fn falha_permite_repetir() {
        let mut registro = RegistroIdempotencia::novo();
        let c = ctx("chave-de-teste-0004", r#"{"a":1}"#);
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
        registro.fail(&c).unwrap();
        assert_eq!(registro.begin(&c), Ok(Inicio::Executar));
    }

    #[test]
    fn chave_ausente_e_invalida() {
        let mut registro = RegistroIdempotencia::novo();
        let vazio = ctx("", "{}");
        assert_eq!(registro.begin(&vazio), Err(ErroIdempotencia::ChaveAusente));
        let curta = ctx("curta", "{}");
        assert_eq!(registro.begin(&curta), Err(ErroIdempotencia::ChaveInvalida));
    }
}
