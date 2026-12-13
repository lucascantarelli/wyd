//! Mercado do portal (`G4`) sobre o `wyd-db`.
//!
//! Anúncio, lance, compra, fechamento, avaliação, disputa, carteira e notificação: o gateway é o
//! dono da transação; o portal só pede a operação.

use super::portal_comum::com_prazo;
use super::Banco;
use crate::dominio::portal::erro::ErroPortal;
use serde_json::Value;
use wyd_db::porta::portal::mercado::{
    anuncio, avaliacao, compra, disputa, fechamento, lance, leitura,
};

impl Banco {
    /// Anúncios ativos com filtro e ordenação.
    pub(crate) async fn portal_anuncios(
        &self,
        kind: Option<&str>,
        q: Option<&str>,
        sort: Option<&str>,
    ) -> Result<Value, ErroPortal> {
        com_prazo(leitura::listar(self.pool().inner(), kind, q, sort)).await
    }

    /// Ficha de um anúncio.
    pub(crate) async fn portal_anuncio(&self, id: i64) -> Result<Option<Value>, ErroPortal> {
        com_prazo(leitura::carregar(self.pool().inner(), id)).await
    }

    /// Cria o anúncio com a custódia do item.
    pub(crate) async fn portal_anunciar(
        &self,
        pedido: &anuncio::PedidoAnuncio<'_>,
        trace: &str,
    ) -> Result<Value, ErroPortal> {
        com_prazo(anuncio::criar(self.pool().inner(), pedido, trace)).await
    }

    /// Dá o lance e retém o valor.
    pub(crate) async fn portal_lance(
        &self,
        account_id: i64,
        listing_id: i64,
        amount: i64,
        chave: &str,
    ) -> Result<Value, ErroPortal> {
        com_prazo(lance::dar_lance(
            self.pool().inner(),
            account_id,
            listing_id,
            amount,
            chave,
        ))
        .await
    }

    /// Compra o anúncio e entrega o item.
    pub(crate) async fn portal_comprar(
        &self,
        account_id: i64,
        listing_id: i64,
        character_id: i64,
        chave: &str,
        trace: &str,
    ) -> Result<Value, ErroPortal> {
        com_prazo(compra::comprar(
            self.pool().inner(),
            account_id,
            listing_id,
            character_id,
            chave,
            trace,
        ))
        .await
    }

    /// Fecha um leilão vencido.
    pub(crate) async fn portal_fechar(&self, id: i64, trace: &str) -> Result<Value, ErroPortal> {
        com_prazo(fechamento::fechar(self.pool().inner(), id, trace)).await
    }

    /// Fecha todos os leilões vencidos.
    pub(crate) async fn portal_fechar_vencidos(&self, limite: i64) -> Result<Value, ErroPortal> {
        com_prazo(fechamento::fechar_vencidos(self.pool().inner(), limite)).await
    }

    /// Anúncios da conta vendedora.
    pub(crate) async fn portal_meus_anuncios(&self, account_id: i64) -> Result<Value, ErroPortal> {
        com_prazo(leitura::meus(self.pool().inner(), account_id)).await
    }

    /// Saldo, moeda e soma do ledger.
    pub(crate) async fn portal_carteira(&self, account_id: i64) -> Result<Value, ErroPortal> {
        com_prazo(leitura::carteira(self.pool().inner(), account_id)).await
    }

    /// Últimos lançamentos da conta.
    pub(crate) async fn portal_extrato(
        &self,
        account_id: i64,
        limite: i64,
    ) -> Result<Value, ErroPortal> {
        com_prazo(leitura::extrato(self.pool().inner(), account_id, limite)).await
    }

    /// Placar de reputação da conta.
    pub(crate) async fn portal_reputacao(&self, account_id: i64) -> Result<Value, ErroPortal> {
        com_prazo(leitura::reputacao(self.pool().inner(), account_id)).await
    }

    /// Notificações da conta e quantas estão sem leitura.
    pub(crate) async fn portal_notificacoes(
        &self,
        account_id: i64,
    ) -> Result<(Value, i64), ErroPortal> {
        com_prazo(leitura::notificacoes(self.pool().inner(), account_id)).await
    }

    /// Marca as notificações da conta como lidas.
    pub(crate) async fn portal_marcar_lidas(&self, account_id: i64) -> Result<i64, ErroPortal> {
        com_prazo(avaliacao::marcar_lidas(self.pool().inner(), account_id)).await
    }

    /// Disputas da conta ou, sem conta, todas.
    pub(crate) async fn portal_disputas(
        &self,
        account_id: Option<i64>,
    ) -> Result<Value, ErroPortal> {
        com_prazo(leitura::disputas(self.pool().inner(), account_id)).await
    }

    /// Abre a disputa.
    pub(crate) async fn portal_abrir_disputa(
        &self,
        account_id: i64,
        transaction_id: i64,
        reason_code: &str,
        description: &str,
    ) -> Result<Value, ErroPortal> {
        com_prazo(disputa::abrir(
            self.pool().inner(),
            account_id,
            transaction_id,
            reason_code,
            description,
        ))
        .await
    }

    /// Decide a disputa.
    pub(crate) async fn portal_decidir_disputa(
        &self,
        person_id: i64,
        dispute_id: i64,
        resolution: &str,
    ) -> Result<Value, ErroPortal> {
        com_prazo(disputa::decidir(
            self.pool().inner(),
            person_id,
            dispute_id,
            resolution,
        ))
        .await
    }

    /// Avalia a transação.
    pub(crate) async fn portal_avaliar(
        &self,
        account_id: i64,
        transaction_id: i64,
        rating: i16,
        comment: Option<&str>,
    ) -> Result<Value, ErroPortal> {
        com_prazo(avaliacao::avaliar(
            self.pool().inner(),
            account_id,
            transaction_id,
            rating,
            comment,
        ))
        .await
    }

    /// Oculta ou reexibe a avaliação.
    pub(crate) async fn portal_ocultar_avaliacao(
        &self,
        review_id: i64,
        hidden: bool,
    ) -> Result<Value, ErroPortal> {
        com_prazo(avaliacao::ocultar(self.pool().inner(), review_id, hidden)).await
    }
}
