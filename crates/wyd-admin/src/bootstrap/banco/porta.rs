//! Adaptador da porta de ações sobre o SQL que já mora neste módulo.

use super::{
    Banco, ErroBanco, EstadoAcao, PedidoAjuste, PedidoBroadcast, PedidoCanal, PedidoConta,
    PedidoCustodia, PedidoImposto, PedidoKick, PedidoModeracao, PedidoMovimento, PedidoPreco,
    ResultadoAjuste, ResultadoBroadcast, ResultadoCanal, ResultadoConta, ResultadoCustodia,
    ResultadoImposto, ResultadoKick, ResultadoModeracao, ResultadoMovimento, ResultadoPreco,
    SessaoLida, SessaoListada,
};
use crate::aplicacao::porta::acoes::Acoes;
use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::dominio::canal::configuracao::ErroCanal;
use crate::dominio::carteira::ErroCarteira;
use crate::dominio::conta::ErroConta;
use crate::dominio::controle::ErroControle;
use crate::dominio::economia::ErroEconomia;
use crate::dominio::mercado::entrega::CorpoEntrega;
use crate::dominio::mercado::entrega::{CorpoCancelamento, CorpoDevolucao};
use crate::dominio::mercado::ErroMercado;
use crate::dominio::moderacao::ErroModeracao;
use crate::dominio::pessoa::sessao::{CorpoSessao, ErroPessoa};
use async_trait::async_trait;

#[async_trait]
impl Acoes for Banco {
    async fn criar_conta(&self, pedido: &PedidoConta) -> Result<ResultadoConta, ErroConta> {
        Banco::criar_conta(self, pedido).await
    }

    async fn moderar(&self, pedido: &PedidoModeracao) -> Result<ResultadoModeracao, ErroModeracao> {
        Banco::moderar(self, pedido).await
    }

    async fn ajustar_carteira(
        &self,
        pedido: &PedidoAjuste,
    ) -> Result<ResultadoAjuste, ErroCarteira> {
        Banco::ajustar_carteira(self, pedido).await
    }

    async fn alterar_canal(&self, pedido: &PedidoCanal) -> Result<ResultadoCanal, ErroCanal> {
        Banco::alterar_canal(self, pedido).await
    }

    async fn alterar_imposto(
        &self,
        pedido: &PedidoImposto,
    ) -> Result<ResultadoImposto, ErroEconomia> {
        Banco::alterar_imposto(self, pedido).await
    }

    async fn alterar_preco(&self, pedido: &PedidoPreco) -> Result<ResultadoPreco, ErroEconomia> {
        Banco::alterar_preco(self, pedido).await
    }

    async fn expulsar_sessao(
        &self,
        controle: &dyn ControleRemoto,
        pedido: &PedidoKick,
    ) -> Result<ResultadoKick, ErroControle> {
        Banco::expulsar_sessao(self, controle, pedido).await
    }

    async fn publicar_broadcast(
        &self,
        controle: &dyn ControleRemoto,
        pedido: &PedidoBroadcast,
    ) -> Result<ResultadoBroadcast, ErroControle> {
        Banco::publicar_broadcast(self, controle, pedido).await
    }

    async fn custodiar(&self, pedido: &PedidoCustodia) -> Result<ResultadoCustodia, ErroMercado> {
        Banco::custodiar(self, pedido).await
    }

    async fn entregar(
        &self,
        pedido: &PedidoMovimento<CorpoEntrega>,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        Banco::entregar(self, pedido).await
    }

    async fn devolver(
        &self,
        pedido: &PedidoMovimento<CorpoDevolucao>,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        Banco::devolver(self, pedido).await
    }

    async fn cancelar(
        &self,
        pedido: &PedidoMovimento<CorpoCancelamento>,
    ) -> Result<ResultadoMovimento, ErroMercado> {
        Banco::cancelar(self, pedido).await
    }

    async fn consultar_acao(&self, chave: &str) -> Result<Option<EstadoAcao>, ErroBanco> {
        Banco::consultar_acao(self, chave).await
    }

    async fn criar_sessao(&self, corpo: &CorpoSessao) -> Result<i64, ErroPessoa> {
        Banco::criar_sessao(self, corpo).await
    }

    async fn ler_sessao(&self, token_hash: &str) -> Result<Option<SessaoLida>, ErroPessoa> {
        Banco::ler_sessao(self, token_hash).await
    }

    async fn revogar_sessao(&self, token_hash: &str) -> Result<bool, ErroPessoa> {
        Banco::revogar_sessao(self, token_hash).await
    }

    async fn listar_sessoes(&self, person_id: i64) -> Result<Vec<SessaoListada>, ErroPessoa> {
        Banco::listar_sessoes(self, person_id).await
    }

    async fn revogar_sessao_da_pessoa(
        &self,
        person_id: i64,
        sessao_id: i64,
    ) -> Result<bool, ErroPessoa> {
        Banco::revogar_sessao_da_pessoa(self, person_id, sessao_id).await
    }

    async fn revogar_todas_as_sessoes(&self, person_id: i64) -> Result<u64, ErroPessoa> {
        Banco::revogar_todas_as_sessoes(self, person_id).await
    }
}
