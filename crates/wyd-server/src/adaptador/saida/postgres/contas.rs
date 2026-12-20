//! Fonte de contas com PIN persistido no PostgreSQL (`game.account`).
//!
//! O login e a senha continuam vindo da fonte em arquivo (`contas.dev`), mas, quando há DSN
//! `WYD_DB_URL_GAME`, o PIN passa a ser lido e gravado no banco: hash Argon2id, contador de falhas
//! e bloqueio ficam em `game.account`, com auditoria em `ops.audit_log` na mesma transação. Sem
//! banco, o bootstrap usa direto o adaptador em arquivo e mantém as tentativas em memória.
//!
//! Falha de leitura ou conta ausente no banco fecham a entrada: `pin_configurado` devolve `true`
//! e `conferir_pin` recusa, em vez de liberar o login sem o segundo fator.

use std::sync::Arc;

use crate::adaptador::saida::arquivo::hash_de_pin;
use crate::adaptador::saida::postgres::sessao::SessaoPostgres;
use crate::dominio::login::Recusa;
use crate::dominio::pin::{self, ErroPin, ResultadoPin};
use crate::porta::contas::{ContaAutenticada, FonteContas};
use wyd_db::adaptador::postgres::ResultadoPinBanco;

/// Adaptador que delega senha/contagem ao arquivo e o PIN ao PostgreSQL.
pub struct ContasComPin {
    arquivo: Arc<dyn FonteContas>,
    banco: Arc<SessaoPostgres>,
}

impl ContasComPin {
    /// Monta a fonte com PIN no banco sobre a fonte de credenciais já carregada.
    #[must_use]
    pub fn nova(arquivo: Arc<dyn FonteContas>, banco: Arc<SessaoPostgres>) -> Self {
        Self { arquivo, banco }
    }

    /// Usa o PostgreSQL quando há banco; sem banco devolve a própria fonte em arquivo.
    #[must_use]
    pub fn envolver(
        arquivo: Arc<dyn FonteContas>,
        banco: Option<Arc<SessaoPostgres>>,
    ) -> Arc<dyn FonteContas> {
        match banco {
            Some(banco) => Arc::new(Self::nova(arquivo, banco)),
            None => arquivo,
        }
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

impl FonteContas for ContasComPin {
    fn conferir(&self, login: &str, senha: &[u8]) -> Result<ContaAutenticada, Recusa> {
        self.arquivo.conferir(login, senha)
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
        self.arquivo.total()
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
