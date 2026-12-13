//! Leitura do painel administrativo do portal (`G2`) sobre o `wyd-db`.
//!
//! Só `SELECT`: canal, auditoria, revisão de configuração, conta, personagem, carteira e contadores.

use super::portal_comum::com_prazo;
use super::Banco;
use crate::dominio::portal::erro::ErroPortal;
use serde_json::Value;
use wyd_db::porta::portal::leitura;

impl Banco {
    /// Canais de servidor, na ordem de grupo e canal.
    pub(crate) async fn portal_canais(&self) -> Result<Value, ErroPortal> {
        com_prazo(leitura::canais(self.pool().inner())).await
    }

    /// Um canal pelo par grupo/canal.
    pub(crate) async fn portal_canal(
        &self,
        grupo: i16,
        canal: i16,
    ) -> Result<Option<Value>, ErroPortal> {
        com_prazo(leitura::canal(self.pool().inner(), grupo, canal)).await
    }

    /// Trilha de auditoria.
    pub(crate) async fn portal_auditoria(&self, limite: i64) -> Result<Value, ErroPortal> {
        com_prazo(leitura::auditoria(self.pool().inner(), limite)).await
    }

    /// Revisões de configuração com as mudanças de cada uma.
    pub(crate) async fn portal_revisoes(&self, limite: i64) -> Result<Value, ErroPortal> {
        com_prazo(leitura::revisoes(self.pool().inner(), limite)).await
    }

    /// Contas de jogo com o e-mail da pessoa.
    pub(crate) async fn portal_contas_jogo(&self) -> Result<Value, ErroPortal> {
        com_prazo(leitura::contas(self.pool().inner())).await
    }

    /// Personagens de todas as contas.
    pub(crate) async fn portal_personagens(&self) -> Result<Value, ErroPortal> {
        com_prazo(leitura::personagens(self.pool().inner())).await
    }

    /// Ficha administrativa da conta.
    pub(crate) async fn portal_conta_jogo(&self, id: i64) -> Result<Option<Value>, ErroPortal> {
        com_prazo(leitura::conta_detalhe(self.pool().inner(), id)).await
    }

    /// Carteira de cada conta, da maior para a menor.
    pub(crate) async fn portal_economia(&self) -> Result<Value, ErroPortal> {
        com_prazo(leitura::economia(self.pool().inner())).await
    }

    /// Contadores do painel.
    pub(crate) async fn portal_painel(&self) -> Result<Value, ErroPortal> {
        com_prazo(leitura::painel(self.pool().inner())).await
    }
}
