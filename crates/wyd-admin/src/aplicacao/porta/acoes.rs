//! Porta de escrita e consulta das ações: o que a aplicação precisa do banco.
//!
//! Quem implementa é o adaptador de banco (`crate::bootstrap::banco`); a aplicação nunca vê SQL.

use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::bootstrap::banco::{
    ErroBanco, EstadoAcao, PedidoAjuste, PedidoBroadcast, PedidoCanal, PedidoConta, PedidoCustodia,
    PedidoImposto, PedidoKick, PedidoModeracao, PedidoMovimento, PedidoPreco, ResultadoAjuste,
    ResultadoBroadcast, ResultadoCanal, ResultadoConta, ResultadoCustodia, ResultadoImposto,
    ResultadoKick, ResultadoModeracao, ResultadoMovimento, ResultadoPreco, SessaoLida,
    SessaoListada,
};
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

/// Ações que a aplicação executa sobre o banco.
#[async_trait]
pub trait Acoes: Send + Sync {
    /// Provisiona a conta de jogo.
    async fn criar_conta(&self, pedido: &PedidoConta) -> Result<ResultadoConta, ErroConta>;
    /// Modera a conta.
    async fn moderar(&self, pedido: &PedidoModeracao) -> Result<ResultadoModeracao, ErroModeracao>;
    /// Ajusta a carteira.
    async fn ajustar_carteira(
        &self,
        pedido: &PedidoAjuste,
    ) -> Result<ResultadoAjuste, ErroCarteira>;
    /// Altera a configuração de canal.
    async fn alterar_canal(&self, pedido: &PedidoCanal) -> Result<ResultadoCanal, ErroCanal>;
    /// Altera o imposto da cidade.
    async fn alterar_imposto(
        &self,
        pedido: &PedidoImposto,
    ) -> Result<ResultadoImposto, ErroEconomia>;
    /// Altera o preço do item.
    async fn alterar_preco(&self, pedido: &PedidoPreco) -> Result<ResultadoPreco, ErroEconomia>;
    /// Expulsa a sessão pelo canal de controle.
    async fn expulsar_sessao(
        &self,
        controle: &dyn ControleRemoto,
        pedido: &PedidoKick,
    ) -> Result<ResultadoKick, ErroControle>;
    /// Publica o broadcast pelo canal de controle.
    async fn publicar_broadcast(
        &self,
        controle: &dyn ControleRemoto,
        pedido: &PedidoBroadcast,
    ) -> Result<ResultadoBroadcast, ErroControle>;
    /// Retém o item em custódia.
    async fn custodiar(&self, pedido: &PedidoCustodia) -> Result<ResultadoCustodia, ErroMercado>;
    /// Entrega a custódia.
    async fn entregar(
        &self,
        pedido: &PedidoMovimento<CorpoEntrega>,
    ) -> Result<ResultadoMovimento, ErroMercado>;
    /// Devolve a custódia.
    async fn devolver(
        &self,
        pedido: &PedidoMovimento<CorpoDevolucao>,
    ) -> Result<ResultadoMovimento, ErroMercado>;
    /// Cancela a custódia.
    async fn cancelar(
        &self,
        pedido: &PedidoMovimento<CorpoCancelamento>,
    ) -> Result<ResultadoMovimento, ErroMercado>;
    /// Lê a ação gravada pela chave.
    async fn consultar_acao(&self, chave: &str) -> Result<Option<EstadoAcao>, ErroBanco>;
    /// Cria a sessão revogável do portal (`G3`).
    async fn criar_sessao(&self, corpo: &CorpoSessao) -> Result<i64, ErroPessoa>;
    /// Lê a sessão viva pelo hash do token.
    async fn ler_sessao(&self, token_hash: &str) -> Result<Option<SessaoLida>, ErroPessoa>;
    /// Revoga a sessão pelo hash do token.
    async fn revogar_sessao(&self, token_hash: &str) -> Result<bool, ErroPessoa>;
    /// Lista as sessões vivas da pessoa.
    async fn listar_sessoes(&self, person_id: i64) -> Result<Vec<SessaoListada>, ErroPessoa>;
    /// Revoga uma sessão da pessoa.
    async fn revogar_sessao_da_pessoa(
        &self,
        person_id: i64,
        sessao_id: i64,
    ) -> Result<bool, ErroPessoa>;
    /// Revoga todas as sessões vivas da pessoa.
    async fn revogar_todas_as_sessoes(&self, person_id: i64) -> Result<u64, ErroPessoa>;
}
