//! Caso de uso do consumo de controle: aplica kick e broadcast às sessões do canal.
//!
//! O HTTP aceita e enfileira; este caso de uso consome a fila quando o CPSock o aciona e
//! decide o alvo usando o escopo puro do domínio. O adaptador das sessões entrega o painel
//! e encerra a conexão, sem conhecer HTTP nem segredo.

use std::time::Duration;

use crate::dominio::controle::Comando;
use crate::porta::controle::{FilaControle, SessoesDeControle};

/// Prazo de espera da fila por ciclo de consumo (acorda antes quando chega comando).
pub const ESPERA_CONTROLE: Duration = Duration::from_millis(100);

/// Resumo de um lote de comandos aplicado às sessões.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResumoControle {
    /// Comandos retirados da fila.
    pub comandos: usize,
    /// Sessões efetivamente encerradas por kick.
    pub expulsas: usize,
    /// Sessões que receberam o painel de broadcast.
    pub entregues: usize,
}

/// Consome a fila e aplica comandos às sessões do processo do canal.
pub struct ConsumirControle<'a> {
    fila: &'a dyn FilaControle,
    sessoes: &'a dyn SessoesDeControle,
    grupo: i16,
    canal: i16,
}

impl<'a> ConsumirControle<'a> {
    /// Cria o caso de uso com a fila, as sessões e a identidade do processo.
    #[must_use]
    pub fn nova(
        fila: &'a dyn FilaControle,
        sessoes: &'a dyn SessoesDeControle,
        grupo: i16,
        canal: i16,
    ) -> Self {
        Self {
            fila,
            sessoes,
            grupo,
            canal,
        }
    }

    /// Aguarda comandos até `prazo` e aplica o lote recebido.
    #[must_use]
    pub fn aguardar(&self, prazo: Duration) -> ResumoControle {
        let comandos = self.fila.aguardar(prazo);
        self.aplicar(&comandos)
    }

    /// Aplica um lote já retirado da fila.
    #[must_use]
    pub fn aplicar(&self, comandos: &[Comando]) -> ResumoControle {
        let mut resumo = ResumoControle::default();
        for comando in comandos {
            resumo.comandos += 1;
            match comando {
                Comando::Kick { session_id } => {
                    if self.sessoes.expulsar(*session_id) {
                        resumo.expulsas += 1;
                    }
                }
                Comando::Broadcast { message, escopo } => {
                    if escopo.alcanca(self.grupo, self.canal) {
                        resumo.entregues += self.sessoes.transmitir(*escopo, message);
                    }
                }
            }
        }
        resumo
    }
}

#[cfg(test)]
mod testes {
    use std::collections::VecDeque;
    use std::sync::Mutex;

    use super::*;
    use crate::dominio::controle::EscopoBroadcast;
    use crate::porta::controle::{ErroFilaControle, SessoesDeControle};

    #[derive(Default)]
    struct FilaFalsa {
        comandos: Mutex<VecDeque<Comando>>,
    }

    impl FilaControle for FilaFalsa {
        fn enfileirar(&self, comando: Comando) -> Result<(), ErroFilaControle> {
            self.comandos
                .lock()
                .map_err(|_| ErroFilaControle::Indisponivel)?
                .push_back(comando);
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

        fn aguardar(&self, _prazo: Duration) -> Vec<Comando> {
            self.drenar()
        }
    }

    #[derive(Default)]
    struct SessoesFalsas {
        expulsas: Mutex<Vec<u64>>,
        mensagens: Mutex<Vec<(EscopoBroadcast, String)>>,
    }

    impl SessoesDeControle for SessoesFalsas {
        fn expulsar(&self, session_id: u64) -> bool {
            self.expulsas
                .lock()
                .map(|mut ids| ids.push(session_id))
                .unwrap_or(());
            true
        }

        fn transmitir(&self, escopo: EscopoBroadcast, mensagem: &str) -> usize {
            self.mensagens
                .lock()
                .map(|mut lista| lista.push((escopo, mensagem.to_string())))
                .unwrap_or(());
            2
        }
    }

    #[test]
    fn aplica_kick_e_broadcast_somente_no_escopo_do_processo() {
        let fila = FilaFalsa::default();
        for comando in [
            Comando::Kick { session_id: 88 },
            Comando::Broadcast {
                message: String::from("todos"),
                escopo: EscopoBroadcast::Todos,
            },
            Comando::Broadcast {
                message: String::from("outro canal"),
                escopo: EscopoBroadcast::Canal { grupo: 1, canal: 2 },
            },
        ] {
            fila.enfileirar(comando).expect("enfileira");
        }
        let sessoes = SessoesFalsas::default();
        let resumo = ConsumirControle::nova(&fila, &sessoes, 1, 1).aguardar(ESPERA_CONTROLE);
        assert_eq!(
            resumo,
            ResumoControle {
                comandos: 3,
                expulsas: 1,
                entregues: 2,
            }
        );
        assert_eq!(*sessoes.expulsas.lock().expect("expulsas"), vec![88]);
        let mensagens = sessoes.mensagens.lock().expect("mensagens");
        assert_eq!(mensagens.len(), 1);
        assert_eq!(
            mensagens[0],
            (EscopoBroadcast::Todos, String::from("todos"))
        );
    }

    #[test]
    fn fila_vazia_nao_toca_sessoes_e_broadcast_de_outro_grupo_nao_entrega() {
        let fila = FilaFalsa::default();
        let sessoes = SessoesFalsas::default();
        let caso = ConsumirControle::nova(&fila, &sessoes, 1, 1);
        assert_eq!(caso.aguardar(ESPERA_CONTROLE), ResumoControle::default());

        fila.enfileirar(Comando::Broadcast {
            message: String::from("outro grupo"),
            escopo: EscopoBroadcast::Canal { grupo: 2, canal: 1 },
        })
        .expect("enfileira");
        let resumo = caso.aplicar(&fila.drenar());
        assert_eq!(
            resumo,
            ResumoControle {
                comandos: 1,
                expulsas: 0,
                entregues: 0,
            }
        );
        assert!(sessoes.mensagens.lock().expect("mensagens").is_empty());
    }
}
