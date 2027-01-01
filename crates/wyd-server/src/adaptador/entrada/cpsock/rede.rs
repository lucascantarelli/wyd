//! Perfil medido aplicado ao listener CPSock (`N3`/`N4`).
//!
//! O perfil vem de [`PerfilDeRede::medido`] (`LNET-01`, 2026-12-17, §4.6.2 de
//! `medicoes-lnet-01-lbot-03.md`). A admissão usa `aplicacao::aceitar_conexao` do
//! `wyd-net`; a sessão, a taxa e os prazos usam `adaptador::tokio` e a `aplicacao` de
//! `N3`, sem duplicar regra neste crate. Nenhum IP de jogador entra em log.

use std::net::IpAddr;
use std::sync::Arc;

use wyd_net::adaptador::tokio::{ConexaoDeRede, ConexaoTokio, RelogioTokio, RuntimeTokio};
use wyd_net::aplicacao::aceitar_conexao::{ControleDeConexoes, PermissaoDeConexao};
use wyd_net::error::Erro as ErroNet;
use wyd_net::modelo::perfil::PerfilDeRede;
use wyd_net::observability::Metricas as MetricasNet;
use wyd_net::porta::metricas::Metricas as PortaMetricas;
use wyd_net::porta::relogio::Relogio;

use crate::infra::metricas_operacoes::MetricasDeOperacoes;

/// Estado de rede compartilhado pelo listener CPSock e suas conexões.
#[derive(Debug, Clone)]
pub(crate) struct RedeCpsock {
    perfil: PerfilDeRede,
    controle: Arc<ControleDeConexoes>,
    metricas: Arc<dyn PortaMetricas>,
    relogio: Arc<dyn Relogio>,
    operacoes: Arc<MetricasDeOperacoes>,
}

impl RedeCpsock {
    /// Perfil padrão derivado da medição de `LNET-01`.
    pub(crate) fn medido(metricas: Arc<MetricasNet>) -> Result<Self, ErroNet> {
        Self::com_perfil(PerfilDeRede::medido(), metricas)
    }

    /// Perfil padrão com os contadores de operação compartilhados com `/metrics`.
    pub(crate) fn medido_com_operacoes(
        metricas: Arc<MetricasNet>,
        operacoes: Arc<MetricasDeOperacoes>,
    ) -> Result<Self, ErroNet> {
        Self::com_perfil_e_operacoes(PerfilDeRede::medido(), metricas, operacoes)
    }

    /// Perfil injetado (configuração do chamador ou teste).
    pub(crate) fn com_perfil(
        perfil: PerfilDeRede,
        metricas: Arc<MetricasNet>,
    ) -> Result<Self, ErroNet> {
        Self::com_perfil_e_operacoes(perfil, metricas, Arc::new(MetricasDeOperacoes::default()))
    }

    pub(crate) fn com_perfil_e_operacoes(
        perfil: PerfilDeRede,
        metricas: Arc<MetricasNet>,
        operacoes: Arc<MetricasDeOperacoes>,
    ) -> Result<Self, ErroNet> {
        Self::com_perfil_relogio_e_operacoes(
            perfil,
            metricas,
            Arc::new(RelogioTokio::novo()),
            operacoes,
        )
    }

    /// Perfil e relógio injetados (teste determinístico de ociosidade).
    #[cfg(test)]
    pub(crate) fn com_perfil_e_relogio(
        perfil: PerfilDeRede,
        metricas: Arc<MetricasNet>,
        relogio: Arc<dyn Relogio>,
    ) -> Result<Self, ErroNet> {
        Self::com_perfil_relogio_e_operacoes(
            perfil,
            metricas,
            relogio,
            Arc::new(MetricasDeOperacoes::default()),
        )
    }

    fn com_perfil_relogio_e_operacoes(
        perfil: PerfilDeRede,
        metricas: Arc<MetricasNet>,
        relogio: Arc<dyn Relogio>,
        operacoes: Arc<MetricasDeOperacoes>,
    ) -> Result<Self, ErroNet> {
        let metricas: Arc<dyn PortaMetricas> = metricas;
        let controle = ControleDeConexoes::novo(&perfil, Arc::clone(&metricas))?;
        Ok(Self {
            perfil,
            controle,
            metricas,
            relogio,
            operacoes,
        })
    }

    /// Contadores de conflito, resync e retentativa por operação.
    pub(crate) fn operacoes(&self) -> Arc<MetricasDeOperacoes> {
        Arc::clone(&self.operacoes)
    }

    /// Admite uma conexão do IP ou devolve a recusa tipada.
    pub(crate) fn abrir(&self, ip: IpAddr) -> Result<PermissaoDeConexao, ErroNet> {
        self.controle.abrir(ip)
    }

    /// Cria a sessão de rede sobre uma conexão já aceita pelo adaptador Tokio.
    pub(crate) fn conexao(
        &self,
        conexao: ConexaoTokio,
        runtime: RuntimeTokio,
    ) -> Result<ConexaoDeRede, ErroNet> {
        ConexaoDeRede::nova(
            conexao,
            &self.perfil,
            Arc::clone(&self.relogio),
            Arc::clone(&self.metricas),
            runtime,
        )
    }

    /// Cria a sessão de rede sobre um socket padrão já aberto (entrada `atender`).
    pub(crate) fn conexao_de_std(
        &self,
        stream: std::net::TcpStream,
        runtime: &RuntimeTokio,
    ) -> Result<ConexaoDeRede, ErroNet> {
        runtime.conexao_de_std(
            stream,
            &self.perfil,
            Arc::clone(&self.relogio),
            Arc::clone(&self.metricas),
        )
    }
}
