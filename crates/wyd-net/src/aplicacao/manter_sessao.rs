//! Manutenção de uma sessão de transporte (`N3`).
//!
//! A sessão coordena a porta [`Transporte`], o relógio injetado, o balde de taxa e as
//! métricas. Os prazos vêm do perfil medido em `LNET-01`; o estouro vira recusa tipada
//! (`TimeoutHandshake` ou `TimeoutIdle`) e não um erro de I/O genérico.

use std::sync::Arc;
use std::time::Duration;

use crate::dominio::taxa::LimiteTaxa;
use crate::error::{Erro, MotivoDeRecusa};
use crate::modelo::perfil::PerfilDeRede;
use crate::porta::metricas::Metricas;
use crate::porta::relogio::Relogio;
use crate::porta::transporte::Transporte;

/// Fase observável da sessão para escolher o prazo de leitura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaseSessao {
    /// Handshake ainda não concluído.
    Handshake,
    /// Sessão autenticada; vale o prazo ocioso.
    Autenticada,
}

impl FaseSessao {
    /// Motivo de recusa quando o prazo desta fase estoura.
    #[must_use]
    pub const fn motivo_timeout(self) -> MotivoDeRecusa {
        match self {
            Self::Handshake => MotivoDeRecusa::TimeoutHandshake,
            Self::Autenticada => MotivoDeRecusa::TimeoutIdle,
        }
    }
}

/// Sessão de rede sobre um transporte substituível.
#[derive(Debug)]
pub struct SessaoDeRede<T: Transporte> {
    transporte: T,
    fase: FaseSessao,
    taxa: LimiteTaxa,
    prazo_handshake_ms: u64,
    prazo_ocioso_ms: u64,
    relogio: Arc<dyn Relogio>,
    metricas: Arc<dyn Metricas>,
    ultima_atividade_ms: u64,
}

impl<T: Transporte> SessaoDeRede<T> {
    /// Cria a sessão em `Handshake` com o perfil e as portas injetadas.
    pub fn nova(
        transporte: T,
        perfil: &PerfilDeRede,
        relogio: Arc<dyn Relogio>,
        metricas: Arc<dyn Metricas>,
    ) -> Result<Self, Erro> {
        perfil.validar()?;
        let taxa = LimiteTaxa::novo(perfil.taxa_por_segundo, perfil.rajada)?;
        let agora = relogio.agora_ms();
        Ok(Self {
            transporte,
            fase: FaseSessao::Handshake,
            taxa,
            prazo_handshake_ms: perfil.timeout_handshake_ms,
            prazo_ocioso_ms: perfil.timeout_ocioso_ms,
            relogio,
            metricas,
            ultima_atividade_ms: agora,
        })
    }

    /// Fase corrente.
    #[must_use]
    pub fn fase(&self) -> FaseSessao {
        self.fase
    }

    /// Prazo aplicável à fase, em milissegundos.
    #[must_use]
    pub fn prazo_ms(&self) -> u64 {
        match self.fase {
            FaseSessao::Handshake => self.prazo_handshake_ms,
            FaseSessao::Autenticada => self.prazo_ocioso_ms,
        }
    }

    /// Consome uma ficha do balde ou recusa com `RateLimited`.
    pub fn consumir_taxa(&mut self) -> Result<(), Erro> {
        let agora = self.relogio.agora_ms();
        self.taxa.consumir(agora).inspect_err(|erro| {
            if let Some(motivo) = erro.motivo() {
                self.metricas.recusa(motivo);
            }
        })
    }

    /// Lê até o tamanho do destino; prazo estourado vira recusa da fase.
    pub async fn ler(&mut self, destino: &mut [u8]) -> Result<usize, Erro> {
        let restante = self.restante()?;
        match self.transporte.ler_com_timeout(destino, restante).await {
            Ok(0) => Ok(0),
            Ok(lidos) => {
                self.registrar_leitura(lidos);
                Ok(lidos)
            }
            Err(Erro::Timeout { .. }) => Err(self.recusar_timeout()),
            Err(erro) => Err(erro),
        }
    }

    /// Lê com prazo explícito do chamador, sem classificar estouro como recusa de perfil.
    pub async fn ler_com_prazo(
        &mut self,
        destino: &mut [u8],
        prazo: Duration,
    ) -> Result<usize, Erro> {
        match self.transporte.ler_com_timeout(destino, prazo).await {
            Ok(0) => Ok(0),
            Ok(lidos) => {
                self.registrar_leitura(lidos);
                Ok(lidos)
            }
            Err(erro) => Err(erro),
        }
    }

    /// Marca o handshake como concluído e renova o prazo ocioso.
    pub fn autenticar(&mut self) -> Result<(), Erro> {
        if self.fase != FaseSessao::Handshake {
            return Err(Erro::Transicao(String::from("sessão já autenticada")));
        }
        self.fase = FaseSessao::Autenticada;
        self.ultima_atividade_ms = self.relogio.agora_ms();
        Ok(())
    }

    /// Reinicia a contagem da ociosidade da sessão autenticada sem alterar o perfil.
    ///
    /// O chamador usa isso para manter viva uma sessão cujo corpo aguarda o respawn
    /// automático; sessões vivas continuam com o prazo normal.
    pub fn renovar_ociosidade(&mut self) {
        if self.fase == FaseSessao::Autenticada {
            self.ultima_atividade_ms = self.relogio.agora_ms();
        }
    }

    /// Escreve todos os bytes com o prazo restante da fase e contabiliza a saída.
    ///
    /// O prazo vem de `timeout_handshake_ms` no handshake ou `timeout_ocioso_ms` na
    /// sessão autenticada; estouro vira recusa da fase e a escrita bem-sucedida renova
    /// a última atividade na sessão autenticada.
    pub async fn escrever(&mut self, dados: &[u8]) -> Result<(), Erro> {
        let restante = self.restante()?;
        match self.transporte.escrever_com_timeout(dados, restante).await {
            Ok(()) => {
                self.registrar_escrita(dados.len());
                Ok(())
            }
            Err(Erro::Timeout { .. }) => Err(self.recusar_timeout()),
            Err(erro) => Err(erro),
        }
    }

    /// Encerra o sentido de escrita do transporte.
    pub async fn encerrar(&mut self) -> Result<(), Erro> {
        self.transporte.encerrar().await
    }

    fn registrar_leitura(&mut self, lidos: usize) {
        self.metricas.bytes_entrada(lidos as u64);
        if self.fase == FaseSessao::Autenticada {
            self.ultima_atividade_ms = self.relogio.agora_ms();
        }
    }

    fn registrar_escrita(&mut self, escritos: usize) {
        self.metricas.bytes_saida(escritos as u64);
        if self.fase == FaseSessao::Autenticada {
            self.ultima_atividade_ms = self.relogio.agora_ms();
        }
    }

    fn restante(&mut self) -> Result<Duration, Erro> {
        let agora = self.relogio.agora_ms();
        let prazo = self.prazo_ms();
        let decorrido = agora.saturating_sub(self.ultima_atividade_ms);
        if decorrido >= prazo {
            return Err(self.recusar_timeout());
        }
        Ok(Duration::from_millis(prazo - decorrido))
    }

    fn recusar_timeout(&mut self) -> Erro {
        let motivo = self.fase.motivo_timeout();
        let maximo = u32::try_from(self.prazo_ms()).unwrap_or(u32::MAX);
        self.metricas.timeout();
        self.metricas.erro();
        self.metricas.recusa(motivo);
        Erro::Recusa { motivo, maximo }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::observability::Metricas;

    #[test]
    fn fase_escolhe_o_motivo_de_timeout() {
        assert_eq!(
            FaseSessao::Handshake.motivo_timeout(),
            MotivoDeRecusa::TimeoutHandshake
        );
        assert_eq!(
            FaseSessao::Autenticada.motivo_timeout(),
            MotivoDeRecusa::TimeoutIdle
        );
    }

    #[test]
    fn sessao_recusa_perfil_invalido_antes_de_usar_o_transporte() {
        #[derive(Debug)]
        struct Nada;
        impl Transporte for Nada {
            fn ler<'a>(
                &'a mut self,
                _destino: &'a mut [u8],
            ) -> impl std::future::Future<Output = Result<usize, Erro>> + Send + 'a {
                std::future::ready(Ok(0))
            }
            fn escrever_com_timeout<'a>(
                &'a mut self,
                _dados: &'a [u8],
                _prazo: Duration,
            ) -> impl std::future::Future<Output = Result<(), Erro>> + Send + 'a {
                std::future::ready(Ok(()))
            }
            fn encerrar(
                &mut self,
            ) -> impl std::future::Future<Output = Result<(), Erro>> + Send + '_ {
                std::future::ready(Ok(()))
            }
            fn ler_com_timeout<'a>(
                &'a mut self,
                _destino: &'a mut [u8],
                _prazo: Duration,
            ) -> impl std::future::Future<Output = Result<usize, Erro>> + Send + 'a {
                std::future::ready(Ok(0))
            }
        }
        #[derive(Debug)]
        struct RelogioZerado;
        impl Relogio for RelogioZerado {
            fn agora_ms(&self) -> u64 {
                0
            }
        }
        let invalido = PerfilDeRede {
            taxa_por_segundo: 0,
            ..PerfilDeRede::medido()
        };
        let erro = SessaoDeRede::nova(
            Nada,
            &invalido,
            Arc::new(RelogioZerado),
            Arc::new(Metricas::novas()),
        )
        .expect_err("perfil inválido");
        assert_eq!(erro.to_string(), "E_CONFIG: taxa_por_segundo inválido");
    }
}
