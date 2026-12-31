//! Fonte de contas do login CPSock persistida no PostgreSQL (`game.account`).
//!
//! Login, senha e PIN vêm do banco: `password_hash` e `pin_hash` são Argon2id, e o contador de
//! falhas e o bloqueio do PIN ficam em `game.account`, com auditoria em `ops.audit_log` na mesma
//! transação. Conta ausente ou inativa é `ContaDesconhecida`; falha de leitura fecha a entrada.
//!
//! Falha de leitura ou conta ausente no banco fecham a entrada: `pin_configurado` devolve `true`
//! e `conferir_pin` recusa, em vez de liberar o login sem o segundo fator.

use std::sync::Arc;

use argon2::password_hash::{phc::PasswordHash, PasswordVerifier};
use argon2::Argon2;

use crate::adaptador::saida::arquivo::hash_de_pin;
use crate::adaptador::saida::postgres::sessao::SessaoPostgres;
use crate::dominio::login::{normalizar_login, Recusa};
use crate::dominio::pin::{self, ErroPin, ResultadoPin};
use crate::porta::contas::{ContaAutenticada, FonteContas};
use wyd_db::adaptador::postgres::ResultadoPinBanco;

/// Adaptador que lê senha e PIN do PostgreSQL.
pub struct ContasPostgres {
    banco: Arc<SessaoPostgres>,
}

impl ContasPostgres {
    /// Monta a fonte sobre a sessão PostgreSQL do processo.
    #[must_use]
    pub fn nova(banco: Arc<SessaoPostgres>) -> Self {
        Self { banco }
    }
}

fn traduzir(resultado: ResultadoPinBanco) -> Result<ResultadoPin, ErroPin> {
    match resultado {
        ResultadoPinBanco::Conferido => Ok(ResultadoPin::Conferido),
        ResultadoPinBanco::Cadastrado => Ok(ResultadoPin::Cadastrado),
        ResultadoPinBanco::Alterado => Ok(ResultadoPin::Alterado),
        ResultadoPinBanco::Incorreto => Err(ErroPin::Incorreto),
        ResultadoPinBanco::Bloqueado => Err(ErroPin::Bloqueado),
    }
}

impl FonteContas for ContasPostgres {
    fn conferir(&self, login: &str, senha: &[u8]) -> Result<ContaAutenticada, Recusa> {
        let procurado = normalizar_login(login);
        if procurado.is_empty() {
            return Err(Recusa::ContaDesconhecida);
        }
        let credencial = self
            .banco
            .em_contexto(|| self.banco.core().credencial_ativa(&procurado))
            .map_err(|_| Recusa::SenhaIncorreta)?;
        let Some((login_canonico, hash)) = credencial else {
            return Err(Recusa::ContaDesconhecida);
        };
        let senha = String::from_utf8_lossy(wyd_protocol::nul_trimmed(senha)).to_string();
        if senha.is_empty() {
            return Err(Recusa::SenhaIncorreta);
        }
        let hash = PasswordHash::new(&hash).map_err(|_| Recusa::SenhaIncorreta)?;
        Argon2::default()
            .verify_password(senha.as_bytes(), &hash)
            .map_err(|_| Recusa::SenhaIncorreta)?;
        Ok(ContaAutenticada::nova(login_canonico))
    }

    fn pin_configurado(&self, login: &str) -> bool {
        match self
            .banco
            .em_contexto(|| self.banco.core().pin_configurado(login))
        {
            Ok(Some(configurado)) => configurado,
            Ok(None) | Err(_) => true,
        }
    }

    fn conferir_pin(&self, login: &str, digitos: &[u8]) -> Result<ResultadoPin, ErroPin> {
        let candidatos = pin::candidatos(digitos)?;
        let max_falhas = i16::from(pin::MAX_FALHAS);
        let bloqueio_segundos = i64::try_from(pin::BLOQUEIO_SEGUNDOS).unwrap_or(i64::MAX);
        let resultado = self
            .banco
            .em_contexto(|| {
                self.banco
                    .core()
                    .conferir_pin(login, &candidatos, max_falhas, bloqueio_segundos)
            })
            .map_err(|_| ErroPin::Incorreto)?;
        traduzir(resultado)
    }

    fn alterar_pin(&self, login: &str, novo: &[u8]) -> Result<ResultadoPin, ErroPin> {
        let digitos = pin::normalizar(novo)?;
        let novo_hash = hash_de_pin(&digitos).map_err(|_| ErroPin::Incorreto)?;
        let resultado = self
            .banco
            .em_contexto(|| self.banco.core().alterar_pin(login, &novo_hash))
            .map_err(|_| ErroPin::Incorreto)?;
        traduzir(resultado)
    }

    fn total(&self) -> usize {
        self.banco
            .em_contexto(|| self.banco.core().total_contas_ativas())
            .ok()
            .and_then(|total| usize::try_from(total).ok())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn traduz_resultado_do_banco_para_a_porta() {
        assert_eq!(
            traduzir(ResultadoPinBanco::Conferido),
            Ok(ResultadoPin::Conferido)
        );
        assert_eq!(
            traduzir(ResultadoPinBanco::Cadastrado),
            Ok(ResultadoPin::Cadastrado)
        );
        assert_eq!(
            traduzir(ResultadoPinBanco::Alterado),
            Ok(ResultadoPin::Alterado)
        );
        assert_eq!(
            traduzir(ResultadoPinBanco::Incorreto),
            Err(ErroPin::Incorreto)
        );
        assert_eq!(
            traduzir(ResultadoPinBanco::Bloqueado),
            Err(ErroPin::Bloqueado)
        );
    }
}
