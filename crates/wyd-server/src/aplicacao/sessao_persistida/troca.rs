//! Operações de canal e troca de canal (`/srv`) sobre a sessão persistida.

use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use wyd_core::modelo::id::AccountId;
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

use super::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use crate::dominio::canal::MAX_CHANNEL;
use crate::dominio::canal_regras::{
    EstadoDoCanal, OrigemDoPapel, PapelDoCanal, RecusaDeEntrada, RegrasDoCanal,
};
use crate::dominio::troca_canal;
use crate::porta::relogio::RelogioDeParede;

/// Troca de canal emitida para o cliente relogar no processo destino.
#[derive(Clone, PartialEq, Eq)]
pub struct TrocaEmitida {
    /// Canal de destino validado nas regras do banco.
    pub destino: i16,
    /// Conta dona do token (login normalizado).
    pub conta: String,
    /// Token opaco de uso único; nunca é impresso em log.
    pub token: String,
}

impl fmt::Debug for TrocaEmitida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TrocaEmitida")
            .field("destino", &self.destino)
            .field("conta", &self.conta)
            .field("token", &"<redigido>")
            .finish()
    }
}

impl SessoesDoCanal {
    /// Define a chave HMAC compartilhada entre os processos do grupo.
    #[must_use]
    pub fn com_chave_de_troca(mut self, chave: Option<String>) -> Self {
        self.chave_troca = chave
            .map(|valor| valor.trim().to_owned())
            .filter(|valor| !valor.is_empty())
            .map(Arc::<str>::from);
        self
    }

    /// Define o papel sobrescrito por `WYD_SERVER_CHANNEL_ROLE`.
    #[must_use]
    pub fn com_papel_sobrescrito(mut self, papel: Option<PapelDoCanal>) -> Self {
        self.papel_sobrescrito = papel;
        self
    }

    /// Injeta o relógio de parede usado na validade dos tokens.
    #[must_use]
    pub fn com_relogio(mut self, relogio: Arc<dyn RelogioDeParede>) -> Self {
        self.relogio = Some(relogio);
        self
    }

    /// Abre a sessão de login a partir de um token de troca de canal.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida`] quando a troca está desativada, o token é inválido
    /// ou já foi usado, a conta/canal recusam a entrada ou a persistência falha.
    /// O consumo do handoff e a abertura da sessão acontecem na mesma transação;
    /// falha antes do commit não deixa consumo nem sessão, e incerteza de commit
    /// não reenvia a operação nem permite replay.
    pub fn abrir_para_login_com_token(
        &self,
        login: &str,
        versao_cliente: i32,
        token: &str,
    ) -> Result<SessaoAberta, ErroSessaoPersistida> {
        let chave = self
            .chave_troca
            .as_deref()
            .ok_or(ErroSessaoPersistida::TrocaDesativada)?;
        let agora = self.agora();
        let claims = troca_canal::verificar(
            chave,
            login,
            self.canal.group_id(),
            self.canal.channel(),
            token,
            agora,
        )?;
        let login = login.trim().to_ascii_lowercase();
        let (conta, regras, origem) = self.resolver_conta_e_canal(&login)?;
        let digest = troca_canal::digest(token);
        let sessao = match self.repositorio.abrir_sessao_com_troca(
            conta,
            self.canal.group_id(),
            self.canal.channel(),
            versao_cliente,
            digest,
            claims.expira_em,
        ) {
            Ok(sessao) => sessao,
            Err(StoreError::InvariantViolation(InvariantViolation::HandoffAlreadyConsumed)) => {
                return Err(ErroSessaoPersistida::TrocaJaUsada)
            }
            Err(erro) => return Err(erro_de_abertura(erro)),
        };
        Ok(SessaoAberta {
            session_id: sessao.session_id,
            account_id: sessao.account_id,
            login,
            slot_permitido: Some(claims.slot),
            papel: regras.papel,
            origem_papel: origem,
        })
    }

    /// Valida as regras do canal destino e emite o token para o cliente relogar.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida`] quando a troca está desativada, o destino/slot é
    /// inválido, o canal destino recusa a entrada ou a persistência falha.
    pub fn solicitar_troca(
        &self,
        aberta: &SessaoAberta,
        slot: i16,
        destino: i16,
    ) -> Result<TrocaEmitida, ErroSessaoPersistida> {
        if !(1..=MAX_CHANNEL).contains(&destino)
            || destino == self.canal.channel()
            || !(0..=3).contains(&slot)
        {
            return Err(ErroSessaoPersistida::TrocaAlvoInvalido);
        }
        let chave = self
            .chave_troca
            .as_deref()
            .ok_or(ErroSessaoPersistida::TrocaDesativada)?;
        let _ = self.avaliar_canal(
            self.repositorio
                .estado_do_canal(self.canal.group_id(), destino)?,
        )?;
        let token = troca_canal::montar(
            chave,
            &aberta.login,
            self.canal.group_id(),
            slot,
            destino,
            self.agora(),
        )?;
        Ok(TrocaEmitida {
            destino,
            conta: aberta.login.clone(),
            token,
        })
    }

    pub(super) fn resolver_conta_e_canal(
        &self,
        login: &str,
    ) -> Result<(AccountId, RegrasDoCanal, OrigemDoPapel), ErroSessaoPersistida> {
        let conta = self
            .repositorio
            .conta_por_login(login)?
            .ok_or(ErroSessaoPersistida::ContaAusente)?;
        let estado = self
            .repositorio
            .estado_do_canal(self.canal.group_id(), self.canal.channel())?;
        let (regras, origem) = self.avaliar_canal(estado)?;
        Ok((conta, regras, origem))
    }

    pub(super) fn avaliar_canal(
        &self,
        estado: Option<EstadoDoCanal>,
    ) -> Result<(RegrasDoCanal, OrigemDoPapel), ErroSessaoPersistida> {
        let estado = estado.ok_or(ErroSessaoPersistida::CanalRecusado(
            RecusaDeEntrada::Inexistente,
        ))?;
        let (papel, origem) = match self.papel_sobrescrito {
            Some(papel) => (papel, OrigemDoPapel::Ambiente),
            None => (estado.configuracao.papel, OrigemDoPapel::Banco),
        };
        let regras = estado
            .configuracao
            .com_papel(papel)
            .admitir(estado.sessoes_vivas)
            .map_err(ErroSessaoPersistida::CanalRecusado)?;
        Ok((regras, origem))
    }

    pub(super) fn agora(&self) -> i64 {
        self.relogio
            .as_ref()
            .map(|relogio| relogio.agora_segundos())
            .unwrap_or_else(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duracao| i64::try_from(duracao.as_secs()).unwrap_or(i64::MAX))
                    .unwrap_or(0)
            })
    }
}

pub(super) fn erro_de_abertura(erro: StoreError) -> ErroSessaoPersistida {
    let canal = match &erro {
        StoreError::InvariantViolation(InvariantViolation::ChannelNotFound) => {
            Some(RecusaDeEntrada::Inexistente)
        }
        StoreError::InvariantViolation(InvariantViolation::ChannelDisabled) => {
            Some(RecusaDeEntrada::Desabilitado)
        }
        StoreError::InvariantViolation(InvariantViolation::ChannelMaintenance) => {
            Some(RecusaDeEntrada::Manutencao)
        }
        StoreError::InvariantViolation(InvariantViolation::ChannelFull) => {
            Some(RecusaDeEntrada::Lotado)
        }
        _ => None,
    };
    match canal {
        Some(recusa) => ErroSessaoPersistida::CanalRecusado(recusa),
        None => ErroSessaoPersistida::Persistencia(erro),
    }
}
