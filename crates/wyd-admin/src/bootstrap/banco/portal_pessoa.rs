//! Conta e credencial do portal (`G2`/`G5`) sobre o `wyd-db`.
//!
//! O portal confere a senha e o TOTP (Argon2 e TOTP ficam em Node); o gateway guarda a linha, o
//! estado do login, o token e o passo do autenticador.

use super::portal_comum::com_prazo;
use super::Banco;
use crate::dominio::portal::erro::ErroPortal;
use serde_json::Value;
use wyd_db::porta::portal::{auth, conta, login};

impl Banco {
    /// Cria pessoa, perfil, consentimentos e token de verificação.
    pub(crate) async fn portal_registrar(
        &self,
        email: &str,
        password_hash: &str,
        display_name: &str,
        terms_version: &str,
        token_hash: &str,
        expires_at: &str,
    ) -> Result<i64, ErroPortal> {
        com_prazo(auth::registrar(
            self.pool().inner(),
            email,
            password_hash,
            display_name,
            terms_version,
            token_hash,
            expires_at,
        ))
        .await
    }

    /// Pessoa pelo e-mail, com o hash que o portal confere.
    pub(crate) async fn portal_pessoa_por_email(
        &self,
        email: &str,
    ) -> Result<Option<Value>, ErroPortal> {
        com_prazo(login::pessoa_por_email(self.pool().inner(), email)).await
    }

    /// Soma a falha de senha e aplica o bloqueio no limite.
    pub(crate) async fn portal_login_falhou(
        &self,
        person_id: i64,
        limite: i32,
        minutos: i32,
    ) -> Result<(), ErroPortal> {
        com_prazo(login::falhar_login(
            self.pool().inner(),
            person_id,
            limite,
            minutos,
        ))
        .await
    }

    /// Marca o login aceito: último acesso agora, falhas e bloqueio zerados.
    pub(crate) async fn portal_login_aceito(&self, person_id: i64) -> Result<(), ErroPortal> {
        com_prazo(login::aceitar_login(self.pool().inner(), person_id)).await
    }

    /// Registra a tentativa de login; falha aqui não derruba o login.
    pub(crate) async fn portal_tentativa(
        &self,
        identifier_hash: &str,
        ip: Option<&str>,
        resultado: &str,
    ) -> Result<(), ErroPortal> {
        com_prazo(login::registrar_tentativa(
            self.pool().inner(),
            identifier_hash,
            ip,
            resultado,
        ))
        .await
    }

    /// Consome o token de verificação e ativa a pessoa.
    pub(crate) async fn portal_verificar_email(
        &self,
        token_hash: &str,
    ) -> Result<bool, ErroPortal> {
        com_prazo(auth::confirmar_email(self.pool().inner(), token_hash)).await
    }

    /// Emite o token de redefinição; `false` quando o e-mail não é de pessoa ativa.
    pub(crate) async fn portal_pedir_reset(
        &self,
        email: &str,
        token_hash: &str,
        expires_at: &str,
    ) -> Result<bool, ErroPortal> {
        com_prazo(auth::pedir_reset(
            self.pool().inner(),
            email,
            token_hash,
            expires_at,
        ))
        .await
    }

    /// Consome o token, troca a senha e revoga as sessões vivas.
    pub(crate) async fn portal_consumir_reset(
        &self,
        token_hash: &str,
        password_hash: &str,
    ) -> Result<bool, ErroPortal> {
        com_prazo(auth::consumir_reset(
            self.pool().inner(),
            token_hash,
            password_hash,
        ))
        .await
    }

    /// Conta de jogo pedida ou, sem `requested`, a de menor slot.
    pub(crate) async fn portal_conta_da_pessoa(
        &self,
        person_id: i64,
        requested: Option<i64>,
    ) -> Result<Option<i64>, ErroPortal> {
        com_prazo(conta::conta_da_pessoa(
            self.pool().inner(),
            person_id,
            requested,
        ))
        .await
    }

    /// Contas de jogo com os personagens de cada uma.
    pub(crate) async fn portal_contas_da_pessoa(
        &self,
        person_id: i64,
    ) -> Result<Value, ErroPortal> {
        com_prazo(conta::contas_de_jogo(self.pool().inner(), person_id)).await
    }

    /// Histórico de consentimento.
    pub(crate) async fn portal_consentimentos(&self, person_id: i64) -> Result<Value, ErroPortal> {
        com_prazo(conta::consentimentos(self.pool().inner(), person_id)).await
    }

    /// Aceita um consentimento; `false` quando a versão já estava viva.
    pub(crate) async fn portal_aceitar_consentimento(
        &self,
        person_id: i64,
        kind: &str,
        version: &str,
    ) -> Result<bool, ErroPortal> {
        com_prazo(conta::aceitar_consentimento(
            self.pool().inner(),
            person_id,
            kind,
            version,
        ))
        .await
    }

    /// Autenticador TOTP vivo da pessoa.
    pub(crate) async fn portal_autenticador(
        &self,
        person_id: i64,
    ) -> Result<Option<Value>, ErroPortal> {
        com_prazo(conta::autenticador(self.pool().inner(), person_id)).await
    }

    /// Grava o passo aceito, para o mesmo código não valer duas vezes.
    pub(crate) async fn portal_marcar_passo(
        &self,
        authenticator_id: i64,
        step: i64,
    ) -> Result<(), ErroPortal> {
        com_prazo(conta::marcar_passo(
            self.pool().inner(),
            authenticator_id,
            step,
        ))
        .await
    }
}
