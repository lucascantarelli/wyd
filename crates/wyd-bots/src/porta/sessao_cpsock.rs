//! Porta de sessão CPSock e tipos puros (`B7.1`).
//!
//! A sessão completa mantém a conexão viva, serializa ações e entrega eventos
//! tipados. Esta fatia só define o contrato e os tipos puros: não abre socket,
//! não cria thread e não altera o contrato atual de `login`/`mover`.

use std::fmt;
use std::time::{Duration, Instant};

use crate::porta::relogio::PortaDeRelogio;

/// Credencial de uma sessão CPSock; `Debug` nunca mostra senha nem PIN.
#[derive(Clone, PartialEq, Eq)]
pub struct CredencialCpsock {
    conta: String,
    senha: String,
    pin: Option<String>,
}

impl CredencialCpsock {
    /// Cria a credencial com login, senha e PIN opcional.
    pub fn nova(conta: impl Into<String>, senha: impl Into<String>, pin: Option<String>) -> Self {
        Self {
            conta: conta.into(),
            senha: senha.into(),
            pin,
        }
    }

    /// Login da conta.
    #[must_use]
    pub fn conta(&self) -> &str {
        &self.conta
    }

    /// Senha da conta; nunca deve entrar em relatório ou log.
    #[must_use]
    pub fn senha(&self) -> &str {
        &self.senha
    }

    /// PIN opcional; nunca deve entrar em relatório ou log.
    #[must_use]
    pub fn pin(&self) -> Option<&str> {
        self.pin.as_deref()
    }
}

impl fmt::Debug for CredencialCpsock {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CredencialCpsock")
            .field("conta", &self.conta)
            .field("senha", &"<oculta>")
            .field(
                "pin",
                &self.pin.as_ref().map(|_| "<oculto>").unwrap_or("<ausente>"),
            )
            .finish()
    }
}

/// Motivo tipado de recusa; não carrega texto livre de socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDeRecusa {
    /// Login ou senha inválidos.
    CredenciaisInvalidas,
    /// A conta já tem uma sessão viva.
    JaJogando,
    /// A conta exige PIN e ele não foi informado.
    PinExigido,
    /// O PIN informado não confere.
    PinIncorreto,
    /// O servidor recusou a seleção de personagem.
    SelecaoRecusada,
    /// A ação não é válida no estado atual da sessão.
    AcaoInvalida,
    /// Outra recusa sem detalhe de fio.
    Outra,
}

/// Motivo tipado de fechamento da sessão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDeFechamento {
    /// Logout pedido pelo cliente.
    Logout,
    /// Fim normal do fluxo.
    FimDoFluxo,
    /// Erro de rede ou de enquadramento.
    ErroDeRede,
    /// O prazo da operação terminou.
    PrazoEsgotado,
}

/// Evento tipado entregue pela sessão; nunca carrega credencial ou payload cru.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDaSessao {
    /// O servidor aceitou o login.
    LoginAceito,
    /// O servidor aceitou o PIN.
    PinAceito,
    /// O servidor aceitou a seleção do personagem.
    SelecaoAceita,
    /// O personagem entrou em cena na vaga informada.
    PersonagemEntrou {
        /// Vaga selecionada.
        slot: i16,
    },
    /// O servidor aceitou o passo `Action`.
    AcaoAceita {
        /// `ClientTick` ecoado pelo servidor.
        client_tick: u32,
        /// Posição resultante em X.
        pos_x: i16,
        /// Posição resultante em Y.
        pos_y: i16,
    },
    /// O servidor recusou uma operação da sessão.
    Recusa {
        /// Motivo tipado da recusa.
        motivo: MotivoDeRecusa,
    },
    /// O servidor enviou uma mensagem de painel.
    Painel {
        /// Texto da mensagem.
        texto: String,
    },
    /// A sessão terminou.
    Fechado {
        /// Motivo tipado do fechamento.
        motivo: MotivoDeFechamento,
    },
}

/// Erro tipado da porta de sessão, sem texto livre de socket ou segredo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroDeSessao {
    /// O prazo terminou antes da operação ou do evento.
    TempoEsgotado,
    /// A sessão não está aberta.
    Fechada,
    /// O fluxo recusou a operação por uma regra tipada.
    Recusa {
        /// Motivo tipado da recusa.
        motivo: MotivoDeRecusa,
    },
    /// O quadro recebido não respeita o protocolo.
    Protocolo,
    /// Falha de rede sem detalhe de socket.
    Rede,
}

/// Passo `Action` enviado na sessão persistente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassoDeSessao {
    /// `ClientTick` monotônico da ação.
    pub client_tick: u32,
    /// Destino em X.
    pub destino_x: i16,
    /// Destino em Y.
    pub destino_y: i16,
}

/// Prazo total da sessão calculado pelo relógio local, sem `sleep`.
#[derive(Debug, Clone, Copy)]
pub struct PrazoDaSessao {
    inicio: Instant,
    limite: Duration,
}

impl PrazoDaSessao {
    /// Registra o início e o limite total no relógio informado.
    #[must_use]
    pub fn novo(limite: Duration, relogio: &dyn PortaDeRelogio) -> Self {
        Self {
            inicio: relogio.agora(),
            limite,
        }
    }

    /// Tempo restante; zero ou relógio adiantado devolve `TempoEsgotado`.
    pub fn restante(&self, relogio: &dyn PortaDeRelogio) -> Result<Duration, ErroDeSessao> {
        let decorrido = relogio.agora().saturating_duration_since(self.inicio);
        let restante = self.limite.checked_sub(decorrido).unwrap_or_default();
        if restante.is_zero() {
            return Err(ErroDeSessao::TempoEsgotado);
        }
        Ok(restante)
    }
}

/// Porta de uma sessão CPSock persistente usada pelos cenários de jogo.
pub trait PortaDeSessaoCpsock: Send + Sync {
    /// Abre a sessão, autentica a credencial e seleciona a vaga no prazo.
    fn abrir(
        &self,
        credencial: &CredencialCpsock,
        slot: i16,
        timeout: Duration,
    ) -> Result<(), ErroDeSessao>;

    /// Envia um passo `Action` na sessão aberta dentro do prazo.
    fn enviar_action(&self, passo: PassoDeSessao, timeout: Duration) -> Result<(), ErroDeSessao>;

    /// Recebe o próximo evento da fila dentro do prazo.
    fn receber_evento(&self, timeout: Duration) -> Result<EventoDaSessao, ErroDeSessao>;

    /// Encerra a sessão com logout explícito dentro do prazo.
    fn logout(&self, timeout: Duration) -> Result<(), ErroDeSessao>;

    /// Fecha a sessão localmente; deve ser idempotente.
    fn fechar(&self) -> Result<(), ErroDeSessao>;
}

#[cfg(test)]
mod testes;
