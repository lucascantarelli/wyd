//! Caso de uso do controle administrativo: autorizar, validar, enfileirar e auditar.
//!
//! A borda HTTP entrega método/caminho/headers/corpo; aqui ficam as decisões de corpo, segredo,
//! papel, comando e fila, sem conhecer a rota nem o formato de resposta.

use crate::dominio::controle::{autorizar_token, papel_permitido, Auditoria, Comando};
use crate::porta::controle::{AuditoriaControle, FilaControle};

/// Pedido de controle já separado da linha HTTP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PedidoControle<'a> {
    /// Cabeçalho `Authorization` cru, quando presente.
    pub autorizacao: Option<&'a str>,
    /// Cabeçalho `X-WYD-Role`, quando presente.
    pub papel: Option<&'a str>,
    /// Cabeçalho `X-Trace-Id`, quando presente.
    pub trace: Option<&'a str>,
    /// Corpo JSON recebido.
    pub corpo: &'a str,
}

/// Resultado de uma tentativa de controle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoControle {
    /// Comando enfileirado e auditado.
    Aceito {
        /// Quantos destinos receberam o comando neste processo.
        delivered_to: u32,
    },
    /// Corpo excede o teto configurado.
    CorpoGrande,
    /// Cabeçalho ausente, fora de `Bearer` ou com segredo inválido.
    Token,
    /// Papel sem permissão para o controle.
    Permissao,
    /// Ação ou campos do corpo inválidos.
    Corpo,
    /// A fila não aceitou o comando.
    Fila,
}

/// Executa uma tentativa de controle com a fila e a auditoria injetadas.
pub struct ExecutarControle<'a> {
    token: &'a str,
    max_corpo: usize,
    fila: &'a dyn FilaControle,
    auditoria: &'a dyn AuditoriaControle,
}

impl<'a> ExecutarControle<'a> {
    /// Cria o caso de uso com o segredo esperado, o teto do corpo e as portas.
    #[must_use]
    pub fn nova(
        token: &'a str,
        max_corpo: usize,
        fila: &'a dyn FilaControle,
        auditoria: &'a dyn AuditoriaControle,
    ) -> Self {
        Self {
            token,
            max_corpo,
            fila,
            auditoria,
        }
    }

    /// Autoriza, valida o corpo, enfileira e registra a auditoria em caso de aceite.
    pub fn executar(&self, pedido: PedidoControle<'_>) -> ResultadoControle {
        if pedido.corpo.len() > self.max_corpo {
            return ResultadoControle::CorpoGrande;
        }
        let Some(autorizacao) = pedido.autorizacao else {
            return ResultadoControle::Token;
        };
        let Some(token) = autorizacao.strip_prefix("Bearer ") else {
            return ResultadoControle::Token;
        };
        if !autorizar_token(token, self.token) {
            return ResultadoControle::Token;
        }
        if !papel_permitido(pedido.papel) {
            return ResultadoControle::Permissao;
        }
        let Ok(comando) = Comando::de_json(pedido.corpo) else {
            return ResultadoControle::Corpo;
        };
        let acao = comando.acao();
        if self.fila.enfileirar(comando).is_err() {
            return ResultadoControle::Fila;
        }
        self.auditoria.registrar(Auditoria {
            acao: acao.to_string(),
            trace: pedido.trace.map(str::to_string),
            delivered_to: 1,
        });
        ResultadoControle::Aceito { delivered_to: 1 }
    }
}

#[cfg(test)]
mod testes {
    use std::sync::Mutex;

    use super::*;
    use crate::dominio::controle::MAX_CORPO;
    use crate::porta::controle::ErroFilaControle;

    #[derive(Default)]
    struct FilaFalsa {
        comandos: Mutex<Vec<Comando>>,
        falhar: bool,
    }

    impl FilaFalsa {
        fn falha() -> Self {
            Self {
                comandos: Mutex::new(Vec::new()),
                falhar: true,
            }
        }
    }

    impl FilaControle for FilaFalsa {
        fn enfileirar(&self, comando: Comando) -> Result<(), ErroFilaControle> {
            if self.falhar {
                return Err(ErroFilaControle::Indisponivel);
            }
            self.comandos
                .lock()
                .map_err(|_| ErroFilaControle::Indisponivel)?
                .push(comando);
            Ok(())
        }

        fn pendentes(&self) -> usize {
            self.comandos.lock().map(|fila| fila.len()).unwrap_or(0)
        }

        fn drenar(&self) -> Vec<Comando> {
            self.comandos
                .lock()
                .map(|mut fila| fila.drain(..).collect())
                .unwrap_or_default()
        }

        fn aguardar(&self, _prazo: std::time::Duration) -> Vec<Comando> {
            self.drenar()
        }
    }

    #[derive(Default)]
    struct AuditoriaFalsa {
        entradas: Mutex<Vec<Auditoria>>,
    }

    impl AuditoriaControle for AuditoriaFalsa {
        fn registrar(&self, auditoria: Auditoria) {
            if let Ok(mut entradas) = self.entradas.lock() {
                entradas.push(auditoria);
            }
        }

        fn listar(&self) -> Vec<Auditoria> {
            self.entradas
                .lock()
                .map(|guardadas| guardadas.clone())
                .unwrap_or_default()
        }
    }

    fn pedido<'a>(
        corpo: &'a str,
        autorizacao: Option<&'a str>,
        papel: Option<&'a str>,
    ) -> PedidoControle<'a> {
        PedidoControle {
            autorizacao,
            papel,
            trace: Some("t1"),
            corpo,
        }
    }

    #[test]
    fn aceita_kick_enfileira_e_audita() {
        let fila = FilaFalsa::default();
        let auditoria = AuditoriaFalsa::default();
        let resultado =
            ExecutarControle::nova("segredo", MAX_CORPO, &fila, &auditoria).executar(pedido(
                "{\"action\":\"kick\",\"session_id\":88}",
                Some("Bearer segredo"),
                None,
            ));
        assert_eq!(resultado, ResultadoControle::Aceito { delivered_to: 1 });
        assert_eq!(fila.drenar(), vec![Comando::Kick { session_id: 88 }]);
        assert_eq!(
            auditoria.listar(),
            vec![Auditoria {
                acao: String::from("kick"),
                trace: Some(String::from("t1")),
                delivered_to: 1,
            }]
        );
    }

    #[test]
    fn recusa_corpo_grande_sem_enfileirar_nem_auditar() {
        let fila = FilaFalsa::default();
        let auditoria = AuditoriaFalsa::default();
        let resultado = ExecutarControle::nova("segredo", 4, &fila, &auditoria).executar(pedido(
            "{\"action\":\"kick\",\"session_id\":1}",
            Some("Bearer segredo"),
            None,
        ));
        assert_eq!(resultado, ResultadoControle::CorpoGrande);
        assert_eq!(fila.pendentes(), 0);
        assert!(auditoria.listar().is_empty());
    }

    #[test]
    fn recusa_token_ausente_malformado_ou_errado() {
        let fila = FilaFalsa::default();
        let auditoria = AuditoriaFalsa::default();
        let caso = ExecutarControle::nova("segredo", MAX_CORPO, &fila, &auditoria);
        let corpo = "{\"action\":\"kick\",\"session_id\":1}";
        assert_eq!(
            caso.executar(pedido(corpo, None, None)),
            ResultadoControle::Token
        );
        assert_eq!(
            caso.executar(pedido(corpo, Some("Basic segredo"), None)),
            ResultadoControle::Token
        );
        assert_eq!(
            caso.executar(pedido(corpo, Some("Bearer outro"), None)),
            ResultadoControle::Token
        );
        assert_eq!(fila.pendentes(), 0);
        assert!(auditoria.listar().is_empty());
    }

    #[test]
    fn recusa_papel_member_sem_enfileirar() {
        let fila = FilaFalsa::default();
        let auditoria = AuditoriaFalsa::default();
        let resultado =
            ExecutarControle::nova("segredo", MAX_CORPO, &fila, &auditoria).executar(pedido(
                "{\"action\":\"kick\",\"session_id\":1}",
                Some("Bearer segredo"),
                Some("member"),
            ));
        assert_eq!(resultado, ResultadoControle::Permissao);
        assert_eq!(fila.pendentes(), 0);
        assert!(auditoria.listar().is_empty());
    }

    #[test]
    fn recusa_corpo_invalido() {
        let fila = FilaFalsa::default();
        let auditoria = AuditoriaFalsa::default();
        let caso = ExecutarControle::nova("segredo", MAX_CORPO, &fila, &auditoria);
        assert_eq!(
            caso.executar(pedido(
                "{\"action\":\"nada\"}",
                Some("Bearer segredo"),
                None
            )),
            ResultadoControle::Corpo
        );
        assert_eq!(
            caso.executar(pedido(
                "{\"action\":\"kick\",\"session_id\":0}",
                Some("Bearer segredo"),
                None
            )),
            ResultadoControle::Corpo
        );
        assert_eq!(fila.pendentes(), 0);
    }

    #[test]
    fn fila_indisponivel_nao_audita() {
        let fila = FilaFalsa::falha();
        let auditoria = AuditoriaFalsa::default();
        let resultado =
            ExecutarControle::nova("segredo", MAX_CORPO, &fila, &auditoria).executar(pedido(
                "{\"action\":\"kick\",\"session_id\":1}",
                Some("Bearer segredo"),
                None,
            ));
        assert_eq!(resultado, ResultadoControle::Fila);
        assert!(auditoria.listar().is_empty());
    }
}
